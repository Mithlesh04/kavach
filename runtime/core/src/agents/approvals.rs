// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Approvals that wait (spec 8.3, decision 0072): a request a person
//! answers later, maybe after the program has restarted. Each request is
//! a file in the agent's folder, `approvals/<id>.json`; an answer is
//! `answers/<id>.json`, written by `kavach approve` or `kavach deny`.
//! The runtimes call `step` until it has decided, sleeping in between
//! the way their tasks sleep, so other tasks run while one waits.

use super::{Check, Guard, Mode, ask_person, unix_ms, utc_now, utc_of};
use crate::json::{self, Tree};
use std::path::{Path, PathBuf};

/// How long a request waits without `within`: 7 days.
pub const DEFAULT_WAIT_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// What step 4 of the checks (spec 8.3) came to: decided (`true` when
/// the call is refused), or waiting for a person's answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Done(bool),
    Wait,
}

/// How `kavach test` answers an approval request while it explores an
/// agent (spec 11.6), instead of a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answered {
    Approved,
    Rejected,
    TimedOut,
}

/// An answer written by `kavach approve` or `kavach deny`.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub approved: bool,
    pub by: String,
    pub reason: Option<String>,
}

impl Guard {
    /// Step 4: asks who must approve, if anyone, each role in turn (spec
    /// 8.3). `key` is the call's key in a durable handler (`call_key`),
    /// the same after a restart; without one, the request has a number of
    /// this run's own.
    pub fn step(&self, c: &mut Check, key: Option<&str>) -> Step {
        // A pause, a stop or a cancel comes first (spec 8.11).
        if let Some(step) = self.controlled(c, key) {
            return step;
        }
        loop {
            let step = self.ask_one(c, key);
            if step != Step::Done(false) || c.later.is_empty() {
                return step;
            }
            // Approved: the next role is asked.
            let (label, role, within_ms) = c.later.remove(0);
            c.needed = Some(label);
            c.role = role;
            c.within_ms = within_ms;
            c.request = None;
            c.given += 1;
        }
    }

    /// Step 4 with each role's request answered by `answer` (spec 11.6):
    /// whether the call is refused, and how long the requests waited in
    /// milliseconds (one that timed out waits until its deadline).
    pub fn step_answered(
        &self,
        c: &mut Check,
        mut answer: impl FnMut(&str) -> Answered,
    ) -> (bool, i64) {
        let mut waited = 0;
        loop {
            if c.refused.is_some() {
                return (true, waited);
            }
            let Some(label) = c.needed.take() else {
                return (false, waited);
            };
            let observe = self.settings.mode == Mode::Observe;
            let given = if observe { None } else { Some(answer(&label)) };
            let refused = match given {
                None => {
                    c.notes.push(format!("would need approval by {label}"));
                    false
                }
                Some(Answered::Approved) => self.answered(c, true, &label, None, None),
                Some(Answered::Rejected) => self.answered(c, false, &label, None, None),
                Some(Answered::TimedOut) => {
                    waited += c.within_ms;
                    let why = format!("not approved by {label} within {}", shown_wait(c.within_ms));
                    c.notes.push(why.clone());
                    c.refused = Some(why);
                    true
                }
            };
            if refused || c.later.is_empty() {
                return (refused, waited);
            }
            let (label, role, within_ms) = c.later.remove(0);
            c.needed = Some(label);
            c.role = role;
            c.within_ms = within_ms;
            c.given += 1;
        }
    }

    /// Step 4 for the role asked now.
    fn ask_one(&self, c: &mut Check, key: Option<&str>) -> Step {
        if c.refused.is_some() {
            return Step::Done(true);
        }
        let Some(label) = c.needed.clone() else {
            return Step::Done(false);
        };
        if self.settings.mode == Mode::Observe {
            c.notes.push(format!("would need approval by {label}"));
            c.needed = None;
            return Step::Done(false);
        }
        let folder = self.folder();
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) || folder.is_none() {
            // At the terminal, or with nowhere to keep a request: asked
            // now, and not approved when no one can answer.
            c.needed = None;
            return Step::Done(self.answered(c, ask_person(&label, &c.shown), &label, None, None));
        }
        let folder = folder.expect("an agent folder");
        if c.request.is_none() {
            // The second role's request is `RefundBot-17-2.2`.
            c.request = match key {
                Some(k) if c.given > 0 => own_id(&folder, &format!("{k}.{}", c.given + 1), c),
                Some(k) => own_id(&folder, k, c),
                None => Some(self.run_key()),
            };
        }
        let Some(id) = c.request.clone() else {
            c.needed = None;
            let why = format!("not approved by {label}: too many calls like it wait");
            c.notes.push(why.clone());
            c.refused = Some(why);
            return Step::Done(true);
        };
        let deadline = self.request(&folder, &id, c, &label);
        if let Some(a) = read_answer(&folder, &id) {
            forget(&folder, &id, key.is_none());
            c.needed = None;
            let refused = self.answered(c, a.approved, &label, Some(&a.by), a.reason.as_deref());
            return Step::Done(refused);
        }
        if unix_ms() >= deadline {
            let within = shown_wait(deadline - asked_at(&folder, &id).unwrap_or(deadline));
            forget(&folder, &id, true);
            c.needed = None;
            let why = format!("not approved by {label} within {within}");
            c.notes.push(why.clone());
            c.refused = Some(why);
            return Step::Done(true);
        }
        Step::Wait
    }

    /// Notes an answer on `c` for `label` (`finance (amount > 5_000)`),
    /// from `who` when a person named themselves; gives whether the call
    /// is refused.
    fn answered(
        &self,
        c: &mut Check,
        approved: bool,
        label: &str,
        who: Option<&str>,
        reason: Option<&str>,
    ) -> bool {
        let by = who.map_or_else(|| label.to_string(), |w| format!("{w} for {label}"));
        let reason = reason.map(|r| format!(": {r}")).unwrap_or_default();
        if approved {
            c.notes.push(format!("approved by {by}"));
            return false;
        }
        c.notes.push(format!("not approved by {by}{reason}"));
        c.refused = Some(format!("not approved by {label}{reason}"));
        true
    }

    /// The agent's folder, where its state file is: requests and answers
    /// go there. `None` for an agent without one.
    pub(super) fn folder(&self) -> Option<PathBuf> {
        self.settings
            .state
            .as_ref()?
            .parent()
            .map(Path::to_path_buf)
    }

    /// A number for a request outside a durable handler: the agent, this
    /// run's start and a count, so an answer from an earlier run never
    /// answers it.
    fn run_key(&self) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static RUN: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let run = RUN.get_or_init(unix_ms);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        format!("{}-r{run}-{n}", self.settings.name)
    }

    /// Writes request `id` if it isn't there yet, and says so on standard
    /// error; gives its deadline, which a restart keeps.
    fn request(&self, folder: &Path, id: &str, c: &Check, label: &str) -> i64 {
        if let Some(deadline) = field_int(&request_path(folder, id), "deadline") {
            return deadline;
        }
        let now = unix_ms();
        let deadline = now + c.within_ms;
        let text = |s: &str| Tree::Text(s.to_string());
        // The rule alone, `amount > 5_000`, from `finance (amount > 5_000)`.
        let why = (label.strip_prefix(&format!("{} (", c.role)))
            .and_then(|r| r.strip_suffix(')'))
            .unwrap_or(label);
        let tree = Tree::Object(vec![
            ("id".into(), text(id)),
            ("agent".into(), text(&self.settings.name)),
            ("call".into(), text(&c.shown)),
            ("by".into(), text(&c.role)),
            ("why".into(), text(why)),
            ("asked".into(), text(&utc_now())),
            ("asked_ms".into(), Tree::Int(now)),
            ("deadline".into(), Tree::Int(deadline)),
            ("until".into(), text(&utc_of(deadline))),
        ]);
        let path = request_path(folder, id);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Some(p) = path.to_str() {
            let _ = crate::files::write_durably(p, json::write(&tree, 0).as_bytes());
        }
        eprintln!(
            "approval needed by {}: {} (request {id}): kavach approve {id} --as <name>, or kavach deny",
            c.role, c.shown
        );
        deadline
    }
}

/// How many calls may have requests with one key, before they are refused.
const MOST_ALIKE: usize = 1000;

/// A request's number for call `c` alone, so that an answer lets only the
/// call through that the person saw (spec 8.3): `key`, or `key-2` and on
/// when that stands for another call. Calls made at the same time in tasks
/// have one key, and so has a call made inside another one. A number is
/// another call's when a call of this run has it, or when its request or
/// its answer, left by an earlier run, names another call or role. `None`
/// when no number is free.
fn own_id(folder: &Path, key: &str, c: &Check) -> Option<String> {
    use std::collections::HashSet;
    use std::sync::{Mutex, PoisonError};
    static USED: Mutex<Option<HashSet<PathBuf>>> = Mutex::new(None);
    let mut used = USED.lock().unwrap_or_else(PoisonError::into_inner);
    let used = used.get_or_insert_with(HashSet::new);
    (1..=MOST_ALIKE).find_map(|n| {
        let id = match n {
            1 => key.to_string(),
            n => format!("{key}-{n}"),
        };
        let (request, answer) = (request_path(folder, &id), answer_path(folder, &id));
        let free = match (request.exists(), answer.exists()) {
            (true, _) => names(&request, "by", c),
            (false, true) => names(&answer, "role", c),
            (false, false) => true,
        };
        (free && used.insert(request)).then_some(id)
    })
}

/// Whether the request or answer in file `path`, with its role under
/// `role`, is for call `c`.
fn names(path: &Path, role: &str, c: &Check) -> bool {
    let fields = read_tree(path).unwrap_or_default();
    let is = |name: &str, want: &str| {
        (fields.iter()).any(|(k, v)| k == name && matches!(v, Tree::Text(t) if t == want))
    };
    is("call", &c.shown) && is(role, &c.role)
}

fn request_path(folder: &Path, id: &str) -> PathBuf {
    folder.join("approvals").join(format!("{id}.json"))
}

fn answer_path(folder: &Path, id: &str) -> PathBuf {
    folder.join("answers").join(format!("{id}.json"))
}

fn read_tree(path: &Path) -> Option<Vec<(String, Tree)>> {
    let text = std::fs::read_to_string(path).ok()?;
    match json::parse(&text, &json::Limits::default()).ok()? {
        Tree::Object(fields) => Some(fields),
        _ => None,
    }
}

fn field_int(path: &Path, name: &str) -> Option<i64> {
    read_tree(path)?
        .into_iter()
        .find_map(|(k, v)| match (k == name, v) {
            (true, Tree::Int(n)) => Some(n),
            _ => None,
        })
}

fn asked_at(folder: &Path, id: &str) -> Option<i64> {
    field_int(&request_path(folder, id), "asked_ms")
}

/// The answer to request `id`, once one is written.
pub fn read_answer(folder: &Path, id: &str) -> Option<Answer> {
    let fields = read_tree(&answer_path(folder, id))?;
    let get = |name: &str| fields.iter().find(|(k, _)| k == name).map(|(_, v)| v);
    let text = |name: &str| match get(name) {
        Some(Tree::Text(s)) => Some(s.clone()),
        _ => None,
    };
    Some(Answer {
        approved: matches!(get("approved"), Some(Tree::Bool(true))),
        by: text("by").unwrap_or_default(),
        reason: text("reason"),
    })
}

/// Why an answer wasn't written: `ApprovalError` (spec 14.16).
#[derive(Debug, PartialEq, Eq)]
pub enum AnswerError {
    /// No request with that number waits: never made, already answered
    /// or out of time.
    NotWaiting,
    Failed(String),
}

/// Answers request `id` of an agent under `agents`, the project's agents
/// folder: `kavach approve` and `kavach deny`, and `agents.answer` in
/// code. A program waiting on it sees it within a second.
pub fn answer_request(agents: &Path, id: &str, a: &Answer) -> Result<(), AnswerError> {
    // A request's number starts with its agent's name: `RefundBot-17-2`.
    let Some((agent, _)) = id.split_once('-') else {
        return Err(AnswerError::NotWaiting);
    };
    let folder = agents.join(agent);
    if !request_path(&folder, id).exists() || answer_path(&folder, id).exists() {
        return Err(AnswerError::NotWaiting);
    }
    write_answer(&folder, id, a).map_err(AnswerError::Failed)
}

fn write_answer(folder: &Path, id: &str, a: &Answer) -> Result<(), String> {
    let mut fields = vec![
        ("approved".into(), Tree::Bool(a.approved)),
        ("by".into(), Tree::Text(a.by.clone())),
        ("at".into(), Tree::Text(utc_now())),
    ];
    if let Some(r) = &a.reason {
        fields.push(("reason".into(), Tree::Text(r.clone())));
    }
    // What was answered: the answer outlives its request (`own_id`).
    let request = read_tree(&request_path(folder, id)).unwrap_or_default();
    let asked = |name: &str| request.iter().find(|(k, _)| k == name).cloned();
    fields.extend(asked("call"));
    fields.extend(asked("by").map(|(_, role)| ("role".to_string(), role)));
    let path = answer_path(folder, id);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let p = path.to_str().ok_or("the folder's name isn't text")?;
    crate::files::write_durably(p, json::write(&Tree::Object(fields), 0).as_bytes())
        .map_err(|e| format!("can't write the answer: {e}"))
}

/// The requests waiting in the agents' folders under `agents`: each
/// request's agent folder and its fields (`kavach approvals`). Only the
/// `.json` files: a request still being written is a temporary file
/// beside them (`write_durably`), not yet one `kavach approve` answers.
pub fn waiting(agents: &Path) -> Vec<(PathBuf, Vec<(String, Tree)>)> {
    let mut found = Vec::new();
    for agent in std::fs::read_dir(agents).into_iter().flatten().flatten() {
        let folder = agent.path();
        for r in std::fs::read_dir(folder.join("approvals"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|r| r.path().extension().is_some_and(|x| x == "json"))
        {
            let id = r
                .path()
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned());
            let answered = id
                .as_ref()
                .is_some_and(|id| answer_path(&folder, id).exists());
            if let (Some(fields), false) = (read_tree(&r.path()), answered) {
                found.push((folder.clone(), fields));
            }
        }
    }
    found
}

/// What `agents.waiting()` gives (spec 14.16), oldest first: seven texts
/// for each request, its `id`, `agent`, `call`, `by`, `why`, `asked` and
/// `until`.
pub fn request_fields(agents: &Path) -> Vec<String> {
    let mut requests: Vec<_> = waiting(agents).into_iter().map(|(_, f)| f).collect();
    let asked = |f: &[(String, Tree)]| {
        f.iter().find_map(|(k, v)| match (k.as_str(), v) {
            ("asked_ms", Tree::Int(n)) => Some(*n),
            _ => None,
        })
    };
    requests.sort_by_key(|f| asked(f));
    let mut texts = Vec::new();
    for f in &requests {
        for name in ["id", "agent", "call", "by", "why", "asked", "until"] {
            let value = f.iter().find_map(|(k, v)| match (k == name, v) {
                (true, Tree::Text(s)) => Some(s.clone()),
                _ => None,
            });
            texts.push(value.unwrap_or_default());
        }
    }
    texts
}

/// Removes request `id` once it is answered or out of time, and with
/// `answer_too` its answer: a request outside a durable handler is used
/// once. A durable one keeps its answer, so a run after a crash finds it.
fn forget(folder: &Path, id: &str, answer_too: bool) {
    let _ = std::fs::remove_file(request_path(folder, id));
    if answer_too {
        let _ = std::fs::remove_file(answer_path(folder, id));
    }
}

/// `2 days`, `3 hours`, `10 minutes`, `30 seconds`.
fn shown_wait(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (n, unit) = match s {
        s if s >= 86_400 && s % 86_400 == 0 => (s / 86_400, "day"),
        s if s >= 3_600 && s % 3_600 == 0 => (s / 3_600, "hour"),
        s if s >= 60 && s % 60 == 0 => (s / 60, "minute"),
        s => (s, "second"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    /// A request half written, or left by a program ended mid-write, is
    /// a temporary file: not listed, as `kavach approve` couldn't
    /// answer it.
    #[test]
    fn a_request_still_being_written_is_not_listed() {
        let agents = std::env::temp_dir().join(format!("kavach-waiting-{}", std::process::id()));
        let requests = agents.join("Bot").join("approvals");
        std::fs::create_dir_all(&requests).unwrap();
        for name in ["Bot-1-1.json", ".Bot-2-1.json.kavach-77-0.tmp"] {
            let id = name.trim_start_matches('.').split(".json").next().unwrap();
            let text = format!("{{\"id\": \"{id}\"}}");
            std::fs::write(requests.join(name), text).unwrap();
        }
        let ids: Vec<String> = (super::waiting(&agents).into_iter())
            .flat_map(|(_, fields)| fields)
            .filter_map(|(k, v)| match (k.as_str(), v) {
                ("id", super::Tree::Text(id)) => Some(id),
                _ => None,
            })
            .collect();
        let _ = std::fs::remove_dir_all(&agents);
        assert_eq!(ids, ["Bot-1-1"]);
    }
}
