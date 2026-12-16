// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The journal of a durable agent (spec 8.5, decision 0025): each event
//! with its arguments, each capability call's outcome, and each event's
//! end, as JSON lines. When the agent starts, the events that never ended
//! run again; calls already in the journal give their recorded outcome
//! without running, so nothing happens twice. The interpreter and native
//! code both keep it here, so either can finish what the other began.

use crate::json::{self, Tree};
use std::io::Write;
use std::path::PathBuf;

/// The journal of a whole run (spec 10.18).
pub mod run;
/// The events left unfinished when the program ends.
pub mod under_way;

/// What a call gave: its value, or its error.
#[derive(Clone, Debug)]
pub enum Outcome {
    Ok(Tree),
    Err(Tree),
}

/// An event being handled: its number, and when it is run again, the
/// outcomes recorded for it and how many of its calls were made so far.
#[derive(Debug)]
struct Current {
    event: i64,
    recorded: Vec<(String, Outcome)>,
    made: usize,
}

/// An event that never ended: its number, handler, arguments and calls.
#[derive(Debug)]
pub struct Unfinished {
    event: i64,
    pub handler: String,
    pub args: Vec<Tree>,
    calls: Vec<(String, Outcome)>,
    /// Its lines in the journal, to keep when the file is written again.
    lines: Vec<String>,
    /// How many times it started again after its first start.
    again: u32,
    /// A task its handler spawned made a call: the order of such calls can
    /// be another one in a second run, so it can't be run again.
    in_tasks: bool,
}

/// An event set aside when the journal was opened, for the audit log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetAside {
    pub event: i64,
    pub handler: String,
    pub why: String,
}

impl Unfinished {
    /// The event's number, `17` in `RefundBot-17-2`.
    pub fn number(&self) -> i64 {
        self.event
    }

    /// Why it is set aside; a person is told at once when its tasks made
    /// calls, as it doesn't go on although it was stopped only once.
    fn set_aside(&self, agent: &str) -> SetAside {
        let (event, handler) = (self.event, self.handler.clone());
        let why = match self.in_tasks {
            true => {
                eprintln!(
                    "event #{event} of {agent} made calls in parallel tasks, and the program stopped before it ended: it can't go on by itself, so check what was done (spec 8.5)"
                );
                "made calls in parallel tasks, and the program stopped before it ended: check what was done".to_string()
            }
            false => format!("started {STARTS} times without finishing"),
        };
        SetAside {
            event,
            handler,
            why,
        }
    }
}

/// The starts after which an event that never finished is set aside
/// (decision 0073): its first, and two more.
pub const STARTS: u32 = 3;

#[derive(Debug)]
pub struct Journal {
    agent: String,
    path: PathBuf,
    next: i64,
    current: Vec<Current>,
    /// The events set aside when it was opened (decision 0073).
    pub set_aside: Vec<SetAside>,
}

fn field<'t>(t: &'t Tree, name: &str) -> Option<&'t Tree> {
    match t {
        Tree::Object(fs) => fs.iter().find(|(k, _)| k == name).map(|(_, v)| v),
        _ => None,
    }
}

impl Journal {
    /// The journal of `agent` at `path` (empty if there is none yet), and its events
    /// that never ended, in order. Events that ended are dropped from the
    /// file, which is written again with only the rest, so it never grows
    /// without end; a `next` line keeps the events' numbers going, as
    /// call keys (spec 14.16) must never repeat. Lines a crash cut off
    /// go too.
    pub fn open(agent: &str, path: PathBuf) -> (Journal, Vec<Unfinished>) {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let mut events: Vec<Unfinished> = Vec::new();
        let mut next = 1;
        let mut dropped = false;
        for line in text.lines() {
            let Ok(t) = json::parse(line, &json::Limits::default()) else {
                dropped = true; // a line cut off by a crash
                continue;
            };
            if let (Some(Tree::Int(n)), Some(Tree::Text(h))) =
                (field(&t, "event"), field(&t, "handler"))
            {
                let args = match field(&t, "args") {
                    Some(Tree::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                next = next.max(n + 1);
                events.push(Unfinished {
                    event: *n,
                    handler: h.clone(),
                    args,
                    calls: Vec::new(),
                    lines: vec![line.to_string()],
                    again: 0,
                    in_tasks: false,
                });
            } else if let (Some(Tree::Int(n)), Some(Tree::Text(call))) =
                (field(&t, "of"), field(&t, "call"))
            {
                let outcome = match (field(&t, "ok"), field(&t, "error")) {
                    (_, Some(e)) => Outcome::Err(e.clone()),
                    (Some(v), None) => Outcome::Ok(v.clone()),
                    (None, None) => Outcome::Ok(Tree::Null),
                };
                if let Some(e) = events.iter_mut().find(|e| e.event == *n) {
                    e.calls.push((call.clone(), outcome));
                    e.in_tasks |= matches!(field(&t, "task"), Some(Tree::Bool(true)));
                    e.lines.push(line.to_string());
                }
            } else if let Some(Tree::Int(n)) = field(&t, "again") {
                if let Some(e) = events.iter_mut().find(|e| e.event == *n) {
                    e.again += 1;
                    e.lines.push(line.to_string());
                }
            } else if let Some(Tree::Int(n)) = field(&t, "done") {
                events.retain(|e| e.event != *n);
                dropped = true;
            } else if let Some(Tree::Int(n)) = field(&t, "next") {
                next = next.max(*n);
            }
        }
        // An event that started `STARTS` times without finishing would
        // only stop the agent again: its lines move to `set-aside`. So do
        // those of one whose tasks made calls: run again, it could give one
        // call another's outcome, or make a call twice (spec 8.5).
        let (stuck, rest): (Vec<Unfinished>, Vec<Unfinished>) = events
            .into_iter()
            .partition(|e| e.in_tasks || e.again + 1 >= STARTS);
        let (mut events, mut held) = (rest, Vec::new());
        let mut set_aside: Vec<SetAside> = Vec::new();
        if !stuck.is_empty() {
            let aside = path.with_file_name("set-aside");
            let mut text = std::fs::read_to_string(&aside).unwrap_or_default();
            for line in stuck.iter().flat_map(|e| &e.lines) {
                text.push_str(line);
                text.push('\n');
            }
            match aside.to_str() {
                Some(p) if crate::files::write_durably(p, text.as_bytes()).is_ok() => {
                    set_aside = stuck.iter().map(|e| e.set_aside(agent)).collect();
                    dropped = true;
                }
                // Not written: the events stay in the journal, so none is
                // lost, and one that can't run again still doesn't.
                _ => {
                    for e in stuck {
                        match e.in_tasks {
                            true => {
                                set_aside.push(e.set_aside(agent));
                                held.push(e);
                            }
                            false => events.push(e),
                        }
                    }
                }
            }
            events.sort_by_key(|e| e.event);
        }
        if dropped {
            let mut kept = format!("{{\"next\":{next}}}\n");
            for e in events.iter().chain(&held) {
                for line in &e.lines {
                    kept.push_str(line);
                    kept.push('\n');
                }
            }
            if let Some(p) = path.to_str() {
                let _ = crate::files::write_durably(p, kept.as_bytes());
            }
        }
        let journal = Journal {
            agent: agent.to_string(),
            path,
            next,
            current: Vec::new(),
            set_aside,
        };
        (journal, events)
    }

    /// Writes line `t` and forces it to the disk before the program goes
    /// on. A journal that can't be written can't keep its promise, so the
    /// caller stops the program, as a database does when its log fails.
    fn append(&self, t: Tree) -> Result<(), String> {
        let new = !self.path.exists();
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut line = json::write(&t, 0);
        line.push('\n');
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut f| {
                f.write_all(line.as_bytes())?;
                f.sync_data()
            });
        // A new file's name must survive a power cut too: force its folder.
        #[cfg(unix)]
        if let (true, Ok(()), Some(dir)) = (new, &written, self.path.parent()) {
            let _ = std::fs::File::open(dir).and_then(|d| d.sync_all());
        }
        #[cfg(not(unix))]
        let _ = new;
        let shown = crate::files::shown_path(&self.path);
        written.map_err(|e| format!("the journal {shown} can't be written: {e}"))
    }

    /// A new event of `handler` with `args` starts: gives its number,
    /// which the calls it makes are recorded under. Several events can be
    /// under way at once, in different tasks.
    pub fn begin(&mut self, handler: &str, args: Vec<Tree>) -> Result<i64, String> {
        let event = self.next;
        self.next += 1;
        under_way::started(&self.agent, &self.path, event);
        self.current.push(Current {
            event,
            recorded: Vec::new(),
            made: 0,
        });
        self.append(Tree::Object(vec![
            ("event".into(), Tree::Int(event)),
            ("handler".into(), Tree::Text(handler.into())),
            ("args".into(), Tree::Array(args)),
        ]))?;
        Ok(event)
    }

    /// An event that never ended starts again. The start is written, so
    /// an event that keeps stopping the program is set aside after
    /// `STARTS` starts (decision 0073).
    pub fn again(&mut self, u: Unfinished) -> Result<i64, String> {
        under_way::started(&self.agent, &self.path, u.event);
        self.current.push(Current {
            event: u.event,
            recorded: u.calls,
            made: 0,
        });
        self.append(Tree::Object(vec![("again".into(), Tree::Int(u.event))]))?;
        Ok(u.event)
    }

    /// The handler of `event` returned.
    pub fn end(&mut self, event: i64) -> Result<(), String> {
        let Some(i) = self.current.iter().position(|c| c.event == event) else {
            return Ok(());
        };
        self.current.remove(i);
        under_way::ended(&self.path, event);
        self.append(Tree::Object(vec![("done".into(), Tree::Int(event))]))
    }

    fn of(&mut self, event: i64) -> Option<&mut Current> {
        self.current.iter_mut().find(|c| c.event == event)
    }

    /// The outcome recorded for the next call, which is `call`: `Ok(None)`
    /// when the journal has no more for this event; `Err` when it recorded
    /// another call there.
    pub fn recorded(&mut self, event: i64, call: &str) -> Result<Option<Outcome>, String> {
        let Some(c) = self.of(event) else {
            return Ok(None);
        };
        let Some((was, outcome)) = c.recorded.get(c.made).cloned() else {
            return Ok(None);
        };
        if was != call {
            return Err(format!(
                "the journal of event #{} recorded `{was}` here, but the handler now calls `{call}`",
                c.event
            ));
        }
        c.made += 1;
        Ok(Some(outcome))
    }

    /// The key of the call running now in agent `agent`'s `event`: the
    /// same in the run after a crash, since the calls before it are made
    /// again in order (spec 14.16). `None` for an event not under way.
    pub fn call_key(&self, event: i64, agent: &str) -> Option<String> {
        let c = self.current.iter().find(|c| c.event == event)?;
        Some(format!("{agent}-{}-{}", c.event, c.made + 1))
    }

    /// The outcome of a call that ran, `in_task` when a task the event's
    /// handler spawned made it.
    pub fn record(
        &mut self,
        event: i64,
        call: &str,
        outcome: Outcome,
        in_task: bool,
    ) -> Result<(), String> {
        let Some(c) = self.of(event) else {
            return Ok(());
        };
        c.made += 1;
        let event = c.event;
        let (key, value) = match outcome {
            Outcome::Ok(v) => ("ok", v),
            Outcome::Err(e) => ("error", e),
        };
        let mut line = vec![
            ("of".into(), Tree::Int(event)),
            ("call".into(), Tree::Text(call.into())),
            (key.into(), value),
        ];
        if in_task {
            line.push(("task".into(), Tree::Bool(true)));
        }
        self.append(Tree::Object(line))
    }
}

#[cfg(test)]
mod tests;
