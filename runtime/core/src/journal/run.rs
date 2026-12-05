// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The journal of a whole run (spec 10.18, decision 0173):
//! `kavach run --record` writes what the program got from outside, one
//! answer a line, and `kavach run --replay` gives the same answers back
//! in the same order. Its lines are the agent journal's call lines
//! (`journal.rs`, decision 0025) without an event: a run is one event.
//! Off until [`record`] or [`replay`]: a run without either pays one
//! atomic load per question. A secret (spec 8.7) is never written: its
//! line says only that it was one, and a replay stops there.

use crate::journal::Outcome;
use crate::json::{self, Tree};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The first line of every run journal.
const HEADER: &str = "{\"journal\":\"run\",\"version\":1}";

enum Mode {
    Record(std::fs::File),
    Replay {
        /// `None`: the answer was a secret, left out.
        answers: Vec<(String, Option<Outcome>)>,
        next: usize,
        /// A difference was reported: the run stops, so what is left
        /// isn't reported again.
        differed: bool,
    },
}

struct Run {
    mode: Mode,
    shown: String,
}

static ON: AtomicBool = AtomicBool::new(false);
static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn run() -> std::sync::MutexGuard<'static, Option<Run>> {
    RUN.lock().unwrap_or_else(|e| e.into_inner())
}

/// From now on, each answer is written to a new journal at `path`.
pub fn record(path: &Path) -> Result<(), String> {
    let shown = crate::files::shown_path(path);
    let mut file = std::fs::File::create(path)
        .map_err(|e| format!("the journal {shown} can't be written: {e}"))?;
    writeln!(file, "{HEADER}").map_err(|e| format!("the journal {shown} can't be written: {e}"))?;
    *run() = Some(Run {
        mode: Mode::Record(file),
        shown,
    });
    ON.store(true, Ordering::Release);
    Ok(())
}

/// From now on, each answer comes from the journal at `path`.
pub fn replay(path: &Path) -> Result<(), String> {
    let shown = crate::files::shown_path(path);
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("the journal {shown} can't be read: {e}"))?;
    let answers = parse(&text).map_err(|why| format!("the journal {shown} {why}"))?;
    *run() = Some(Run {
        mode: Mode::Replay {
            answers,
            next: 0,
            differed: false,
        },
        shown,
    });
    ON.store(true, Ordering::Release);
    Ok(())
}

/// The answers of a journal's text, in order.
fn parse(text: &str) -> Result<Vec<(String, Option<Outcome>)>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err("is not the journal of a run: `kavach run --record` writes one".into());
    }
    let mut answers = Vec::new();
    for (n, line) in lines.enumerate() {
        let broken = || format!("has a broken line {}", n + 2);
        let t = json::parse(line, &json::Limits::default()).map_err(|_| broken())?;
        let Tree::Object(fields) = t else {
            return Err(broken());
        };
        let field = |name: &str| fields.iter().find(|(k, _)| k == name).map(|(_, v)| v);
        let (Some(Tree::Text(call)), ok, error) = (field("call"), field("ok"), field("error"))
        else {
            return Err(broken());
        };
        let outcome = match (ok, error, field("secret")) {
            (_, Some(e), _) => Some(Outcome::Err(e.clone())),
            (Some(v), None, _) => Some(Outcome::Ok(v.clone())),
            (None, None, Some(Tree::Bool(true))) => None,
            (None, None, _) => return Err(broken()),
        };
        answers.push((call.clone(), outcome));
    }
    Ok(answers)
}

/// Whether this run is recorded or replayed.
pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// Whether this run is replayed: a wait then ends at once, as the
/// recorded run waited already.
pub fn replaying() -> bool {
    on() && matches!(
        run().as_ref(),
        Some(Run {
            mode: Mode::Replay { .. },
            ..
        })
    )
}

/// The answer to `call`, a question to the outside world written as code
/// (`env("HOME")`): `live()` when recording, written down; the journal's
/// next answer when replaying. `Err` says where a replayed run differs
/// from the recorded one, or that the journal can't be written.
pub fn answer(call: &str, live: impl FnOnce() -> Outcome) -> Result<Outcome, String> {
    ask(call, live, false)
}

/// [`answer`] for a question whose value is a secret (spec 8.7), such as
/// `env("KEY")`: a value it gives is never written, only
/// `{"call":…,"secret":true}`, so the order stays; a replay that reaches
/// that line stops. That it gave nothing (`null`) or failed is written,
/// as neither is the secret.
pub fn answer_secret(call: &str, live: impl FnOnce() -> Outcome) -> Result<Outcome, String> {
    ask(call, live, true)
}

fn ask(call: &str, live: impl FnOnce() -> Outcome, secret: bool) -> Result<Outcome, String> {
    if !replaying() {
        // Asked outside the lock: `live` may wait on the outside world.
        let outcome = live();
        let mut guard = run();
        if let Some(Run {
            mode: Mode::Record(file),
            shown,
        }) = guard.as_mut()
        {
            let (key, value) = match &outcome {
                Outcome::Ok(v) if secret && *v != Tree::Null => ("secret", Tree::Bool(true)),
                Outcome::Ok(v) => ("ok", v.clone()),
                Outcome::Err(e) => ("error", e.clone()),
            };
            let line = Tree::Object(vec![
                ("call".into(), Tree::Text(call.into())),
                (key.into(), value),
            ]);
            writeln!(file, "{}", json::write(&line, 0))
                .map_err(|e| format!("the journal {shown} can't be written: {e}"))?;
        }
        return Ok(outcome);
    }
    let mut guard = run();
    let Some(Run {
        mode: Mode::Replay {
            answers,
            next,
            differed,
        },
        shown,
    }) = guard.as_mut()
    else {
        return Ok(live());
    };
    let n = *next + 1;
    let Some((was, outcome)) = answers.get(*next) else {
        *differed = true;
        return Err(format!(
            "the replay differs from the journal {shown}: the program asks `{call}`, \
             but the journal ended after {} answers",
            answers.len()
        ));
    };
    if was != call {
        *differed = true;
        return Err(format!(
            "the replay differs from the journal {shown} at answer {n}: \
             the journal has `{was}` there, but the program asks `{call}`"
        ));
    }
    let Some(outcome) = outcome else {
        *differed = true;
        return Err(format!(
            "the replay can't go on at answer {n} of the journal {shown}: \
             `{call}` gave a secret, so the journal doesn't hold it. \
             Run the program without `--replay`"
        ));
    };
    *next += 1;
    Ok(outcome.clone())
}

/// When a replayed run ended: what it never asked for, if the journal has
/// more answers and no difference was reported already.
pub fn unasked() -> Option<String> {
    let guard = run();
    let Some(Run {
        mode:
            Mode::Replay {
                answers,
                next,
                differed: false,
            },
        shown,
    }) = guard.as_ref()
    else {
        return None;
    };
    let (call, _) = answers.get(*next)?;
    Some(format!(
        "the replay differs from the journal {shown}: the program ended, but the journal \
         has {} more answers, from answer {} (`{call}`)",
        answers.len() - next,
        next + 1
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recorded run's answers come back in order; a question in another
    /// order, or past the end, says where the runs differ; answers left
    /// over are reported when the run ends. One test: the journal is one
    /// per process.
    #[test]
    fn a_replay_gives_the_recorded_answers_in_order() {
        let dir = std::env::temp_dir().join(format!("kavach-run-journal-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("run.journal");
        record(&path).unwrap();
        let now = answer("time.now_ms()", || Outcome::Ok(Tree::Int(42))).unwrap();
        assert!(matches!(now, Outcome::Ok(Tree::Int(42))));
        let missing = Outcome::Err(Tree::Text("NotFound".into()));
        answer("fs.read_text(\"a\")", || missing).unwrap();
        answer("env(\"HOME\")", || Outcome::Ok(Tree::Null)).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(HEADER), "{text}");
        assert_eq!(text.lines().count(), 4, "{text}");

        replay(&path).unwrap();
        assert!(replaying());
        let never = || panic!("a replay never asks the outside world");
        let now = answer("time.now_ms()", never).unwrap();
        assert!(matches!(now, Outcome::Ok(Tree::Int(42))));
        let read = answer("fs.read_text(\"a\")", never).unwrap();
        assert!(matches!(read, Outcome::Err(Tree::Text(ref t)) if t == "NotFound"));
        let left = unasked().unwrap();
        assert!(
            left.contains("1 more answers, from answer 3 (`env(\"HOME\")`)"),
            "{left}"
        );
        let why = answer("time.now_ms()", never).unwrap_err();
        assert!(
            why.contains("at answer 3: the journal has `env(\"HOME\")` there, but the program asks `time.now_ms()`"),
            "{why}"
        );
        assert!(unasked().is_none(), "a difference is reported once");

        replay(&path).unwrap();
        for call in ["time.now_ms()", "fs.read_text(\"a\")", "env(\"HOME\")"] {
            answer(call, never).unwrap();
        }
        assert!(unasked().is_none());
        let why = answer("random.bits()", never).unwrap_err();
        assert!(why.contains("ended after 3 answers"), "{why}");

        // A secret is never written; a replay stops where it was asked.
        record(&path).unwrap();
        let key = || Outcome::Ok(Tree::Text("sk_live_42".into()));
        answer_secret("env(\"UNSET\")", || Outcome::Ok(Tree::Null)).unwrap();
        let got = answer_secret("env(\"KEY\")", key).unwrap();
        assert!(matches!(got, Outcome::Ok(Tree::Text(ref t)) if t == "sk_live_42"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("sk_live_42"), "{text}");
        assert!(
            text.ends_with("{\"call\":\"env(\\\"KEY\\\")\",\"secret\":true}\n"),
            "{text}"
        );
        replay(&path).unwrap();
        let unset = answer_secret("env(\"UNSET\")", never).unwrap();
        assert!(matches!(unset, Outcome::Ok(Tree::Null)));
        let why = answer_secret("env(\"KEY\")", never).unwrap_err();
        assert!(
            why.contains("at answer 2 of the journal") && why.contains("gave a secret"),
            "{why}"
        );
        assert!(unasked().is_none(), "a stop is reported once");

        std::fs::write(&path, "{\"next\":1}\n").unwrap();
        let why = replay(&path).unwrap_err();
        assert!(why.contains("is not the journal of a run"), "{why}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
