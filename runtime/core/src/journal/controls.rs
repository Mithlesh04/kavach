// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The controls of a durable agent (spec 8.11, decision 0321), on the
//! files of its folder, so code and `kavach agents` give them whether a
//! program runs the agent or not:
//!
//! - `paused`: the agent is paused, by whom and why;
//! - `cancelled/<n>.json`: event `n` is cancelled, by whom and why;
//! - `retry/<n>`: the lines of set-aside event `n`, back at the next start;
//! - `orders`: each control's line for the audit log, which the program
//!   that runs the agent writes there (`orders.noted` says how far).

use super::file::{self, field};
use super::{STARTS, Unfinished};
use crate::json::{self, Tree};
use std::path::{Path, PathBuf};

/// An event as the controls show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventInfo {
    pub id: String,
    pub handler: String,
    pub state: State,
    pub starts: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Unfinished,
    Waiting(Vec<String>),
    SetAside(String),
}

/// Why a control wasn't given.
#[derive(Debug, PartialEq, Eq)]
pub enum ControlError {
    NotFound,
    Failed(String),
}

/// The folder of the journal at `journal`.
fn folder(journal: &Path) -> PathBuf {
    journal.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// The number in event id `id` of `agent`: `17` in `RefundBot-17`.
pub fn number_of(agent: &str, id: &str) -> Option<i64> {
    let rest = id.strip_prefix(agent)?.strip_prefix('-')?;
    rest.split('-').next()?.parse().ok()
}

fn read_events(path: &Path) -> Vec<Unfinished> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    file::read(&text).events
}

/// The agent's events that haven't ended, then those set aside, oldest
/// first; a cancelled one is left out.
pub fn events(agent: &str, journal: &Path) -> Vec<EventInfo> {
    let dir = folder(journal);
    let mut out = Vec::new();
    for e in read_events(journal) {
        if e.ended || cancelled(&dir, e.event).is_some() {
            continue;
        }
        let id = format!("{agent}-{}", e.event);
        let waiting = waiting_requests(&dir, &id);
        let state = match waiting.is_empty() {
            true => State::Unfinished,
            false => State::Waiting(waiting),
        };
        out.push(EventInfo {
            id,
            handler: e.handler.clone(),
            state,
            starts: e.again + 1,
        });
    }
    for e in read_events(&dir.join("set-aside")) {
        let why = match e.unsure() {
            Some(why) => format!("{why}: check what was done"),
            None => format!("started {STARTS} times without finishing"),
        };
        out.push(EventInfo {
            id: format!("{agent}-{}", e.event),
            handler: e.handler.clone(),
            state: State::SetAside(why),
            starts: e.again + 1,
        });
    }
    out
}

/// The requests of event `id` that wait for a person (8.3).
fn waiting_requests(dir: &Path, id: &str) -> Vec<String> {
    let prefix = format!("{id}-");
    let Ok(entries) = std::fs::read_dir(dir.join("approvals")) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".json")
                .map(String::from)
        })
        .filter(|r| r.starts_with(&prefix))
        .filter(|r| !dir.join("answers").join(format!("{r}.json")).exists())
        .collect();
    out.sort();
    out
}

/// Who paused the agent and why, while it is paused.
pub fn paused(journal: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(folder(journal).join("paused")).ok()?;
    let t = json::parse(&text, &json::Limits::default()).ok()?;
    Some((text_of(&t, "by"), text_of(&t, "reason")))
}

fn text_of(t: &Tree, name: &str) -> String {
    match field(t, name) {
        Some(Tree::Text(s)) => s.clone(),
        _ => String::new(),
    }
}

fn record(by: &str, reason: &str) -> String {
    let t = Tree::Object(vec![
        ("by".into(), Tree::Text(by.to_string())),
        ("reason".into(), Tree::Text(reason.to_string())),
    ]);
    json::write(&t, 0)
}

fn write(path: &Path, text: &str) -> Result<(), ControlError> {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let shown = crate::files::shown_path(path);
    std::fs::write(path, text)
        .map_err(|e| ControlError::Failed(format!("{shown} can't be written: {e}")))
}

/// Why event `n` was cancelled, `cancelled by anna: duplicate`, if it was.
pub fn cancelled(dir: &Path, n: i64) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("cancelled").join(format!("{n}.json"))).ok()?;
    let t = json::parse(&text, &json::Limits::default()).ok()?;
    let (by, reason) = (text_of(&t, "by"), text_of(&t, "reason"));
    Some(match reason.is_empty() {
        true => format!("cancelled by {by}"),
        false => format!("cancelled by {by}: {reason}"),
    })
}

/// Pauses the agent (`true`) or resumes it. A resume is in the orders
/// before the pause is lifted, so the agent notes it in its audit log
/// before the call that goes on.
pub fn pause(journal: &Path, on: bool, by: &str, reason: &str) -> Result<(), ControlError> {
    let path = folder(journal).join("paused");
    let line = match (on, reason.is_empty()) {
        (true, true) => format!("control: paused by {by}"),
        (true, false) => format!("control: paused by {by} ({reason})"),
        (false, _) => format!("control: resumed by {by}"),
    };
    if on {
        write(&path, &record(by, reason))?;
        return order(journal, &line);
    }
    order(journal, &line)?;
    match std::fs::remove_file(&path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            let shown = crate::files::shown_path(&path);
            Err(ControlError::Failed(format!(
                "{shown} can't be deleted: {e}"
            )))
        }
        _ => Ok(()),
    }
}

/// Cancels unfinished event `id` (8.11): its requests are withdrawn.
pub fn cancel(
    agent: &str,
    journal: &Path,
    id: &str,
    by: &str,
    reason: &str,
) -> Result<(), ControlError> {
    let dir = folder(journal);
    let n = number_of(agent, id).ok_or(ControlError::NotFound)?;
    let event = read_events(journal)
        .into_iter()
        .find(|e| e.event == n && !e.ended);
    let Some(event) = event.filter(|_| cancelled(&dir, n).is_none()) else {
        return Err(ControlError::NotFound);
    };
    write(
        &dir.join("cancelled").join(format!("{n}.json")),
        &record(by, reason),
    )?;
    for r in waiting_requests(&dir, id) {
        let _ = std::fs::remove_file(dir.join("approvals").join(format!("{r}.json")));
    }
    let why = if reason.is_empty() {
        String::new()
    } else {
        format!(" ({reason})")
    };
    order(
        journal,
        &format!(
            "control: event #{n} of {} cancelled by {by}{why}",
            event.handler
        ),
    )
}

/// Takes set-aside event `id` out of the set-aside file: back into the
/// journal at the next start (`retry`), or gone.
pub fn retry_or_drop(
    agent: &str,
    journal: &Path,
    id: &str,
    by: &str,
    retry: bool,
) -> Result<(), ControlError> {
    let dir = folder(journal);
    let aside = dir.join("set-aside");
    let n = number_of(agent, id).ok_or(ControlError::NotFound)?;
    let events = read_events(&aside);
    let Some(event) = events.iter().find(|e| e.event == n) else {
        return Err(ControlError::NotFound);
    };
    if retry {
        // Its starts count from 0 again.
        let lines: Vec<&String> = (event.lines.iter())
            .filter(|l| !l.starts_with("{\"again\""))
            .collect();
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        write(&dir.join("retry").join(n.to_string()), &text)?;
    }
    let kept: String = (events.iter().filter(|e| e.event != n))
        .flat_map(|e| &e.lines)
        .map(|l| format!("{l}\n"))
        .collect();
    write(&aside, &kept)?;
    let done = if retry { "retried" } else { "dropped" };
    order(
        journal,
        &format!("control: event #{n} of {} {done} by {by}", event.handler),
    )
}

/// Keeps `line` for the agent's audit log.
fn order(journal: &Path, line: &str) -> Result<(), ControlError> {
    let path = folder(journal).join("orders");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(&json::write(&Tree::Text(line.to_string()), 0));
    text.push('\n');
    write(&path, &text)
}

/// The orders given since the last call, for the audit log; they are
/// noted as taken.
pub fn take_orders(dir: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(dir.join("orders")) else {
        return Vec::new();
    };
    let noted_path = dir.join("orders.noted");
    let noted: usize = (std::fs::read_to_string(&noted_path).ok())
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    let Some(new) = text.get(noted..).filter(|t| !t.is_empty()) else {
        return Vec::new();
    };
    let _ = std::fs::write(&noted_path, text.len().to_string());
    (new.lines())
        .filter_map(|l| match json::parse(l, &json::Limits::default()) {
            Ok(Tree::Text(s)) => Some(s),
            _ => None,
        })
        .collect()
}

/// At a start: the lines of each retried event, which go back into the
/// journal; their files are deleted.
pub(super) fn retried(dir: &Path) -> Vec<String> {
    let mut lines = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir.join("retry")) else {
        return lines;
    };
    for e in entries.flatten() {
        if let Ok(text) = std::fs::read_to_string(e.path()) {
            lines.extend(text.lines().map(String::from));
        }
        let _ = std::fs::remove_file(e.path());
    }
    lines
}

/// Event `n` ended: its mark of a cancel goes.
pub(super) fn forget(dir: &Path, n: i64) {
    let _ = std::fs::remove_file(dir.join("cancelled").join(format!("{n}.json")));
}

/// The fields the standard library makes `AgentEvent`s of (14.16): id,
/// handler, state (`unfinished`, `waiting`, `set aside`), its detail (the
/// requests, one per line, or why it was set aside) and its starts.
pub fn fields(events: &[EventInfo]) -> Vec<String> {
    let mut out = Vec::new();
    for e in events {
        let (state, detail) = match &e.state {
            State::Unfinished => ("unfinished", String::new()),
            State::Waiting(r) => ("waiting", r.join("\n")),
            State::SetAside(why) => ("set aside", why.clone()),
        };
        out.extend([
            e.id.clone(),
            e.handler.clone(),
            state.into(),
            detail,
            e.starts.to_string(),
        ]);
    }
    out
}

/// What each journal's last opening found, for the agent's lifecycle
/// events (8.11): the fields of the events that go on, and of those set
/// aside then.
type Opened = (Vec<String>, Vec<String>);

static OPENED: std::sync::Mutex<Vec<(PathBuf, Opened)>> = std::sync::Mutex::new(Vec::new());

pub(super) fn opened(agent: &str, path: &Path, going_on: &[Unfinished], aside: &[super::SetAside]) {
    let info = |e: &Unfinished| EventInfo {
        id: format!("{agent}-{}", e.event),
        handler: e.handler.clone(),
        state: State::Unfinished,
        starts: e.again + 1,
    };
    let on: Vec<EventInfo> = going_on.iter().filter(|e| !e.ended).map(info).collect();
    let set: Vec<EventInfo> = (aside.iter())
        .map(|s| EventInfo {
            id: format!("{agent}-{}", s.event),
            handler: s.handler.clone(),
            state: State::SetAside(s.why.clone()),
            starts: STARTS,
        })
        .collect();
    let mut all = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|(p, _)| p != path);
    all.push((path.to_path_buf(), (fields(&on), fields(&set))));
}

/// The fields of the events the last opening of the journal at `path`
/// found going on (`restarted`) or set aside; taken once.
pub fn found_at_start(path: &Path, restarted: bool) -> Vec<String> {
    let mut all = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    let Some((_, (on, set))) = all.iter_mut().find(|(p, _)| p == path) else {
        return Vec::new();
    };
    std::mem::take(if restarted { on } else { set })
}

/// `agents.control(fields)` (14.16): `fields` is the agent's name, the
/// control and its arguments; `journal` is the agent's journal, `None`
/// when it keeps nothing (no folder, `kavach test`, a dry run).
pub fn run(journal: Option<&Path>, fields: &[String]) -> Result<Vec<String>, ControlError> {
    let field = |i: usize| fields.get(i).map(String::as_str).unwrap_or_default();
    let agent = field(0);
    let Some(journal) = journal else {
        return match field(1) {
            "cancel" | "retry" | "drop" => Err(ControlError::NotFound),
            _ => Ok(Vec::new()),
        };
    };
    match field(1) {
        "unfinished" => Ok(self::fields(&events(agent, journal))),
        "paused" => Ok(paused(journal)
            .map(|(by, why)| vec![by, why])
            .unwrap_or_default()),
        "cancel" => cancel(agent, journal, field(2), field(3), field(4)).map(|()| Vec::new()),
        "retry" => retry_or_drop(agent, journal, field(2), field(3), true).map(|()| Vec::new()),
        "drop" => retry_or_drop(agent, journal, field(2), field(3), false).map(|()| Vec::new()),
        "restarted" => Ok(found_at_start(journal, true)),
        "set_aside" => Ok(found_at_start(journal, false)),
        other => Err(ControlError::Failed(format!("no control `{other}`"))),
    }
}
