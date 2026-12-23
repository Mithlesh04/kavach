// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The journal of a durable agent (spec 8.5, decision 0025): each event
//! with its arguments, each capability call's outcome, and each event's
//! end, as JSON lines. When the agent starts, the events that never ended
//! run again; calls already in the journal give their recorded outcome
//! without running, so nothing happens twice. The interpreter and native
//! code both keep it here, so either can finish what the other began.

use crate::agents::Program;
use crate::json::{self, Tree};
use calls::{Numbered, Salt};
use file::Lines;
use sends::Senders;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

mod calls;
pub use calls::{Call, Place};
pub mod controls;
mod file;
mod sends;
pub use sends::{Send, Sender, Sent, Start};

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
/// outcomes recorded for it (`calls.rs`).
#[derive(Debug)]
struct Current {
    event: i64,
    salt: Salt,
    /// Those of its handler alone, in order, and how many were made so far.
    recorded: Vec<(String, Outcome)>,
    made: usize,
    /// Those made once the order wasn't certain, by number, and the clock
    /// reads and waits, by name and place.
    numbered: Vec<Numbered>,
    times: Vec<(String, String, Tree)>,
    /// How many equal calls were made so far.
    equal: HashMap<u64, u32>,
    /// The numbers of calls of tasks that aren't run again.
    passed_over: HashSet<String>,
    /// Why it can't go on: each call it still makes is refused.
    stopped: Option<String>,
    /// It runs again; it had ended before, so nothing new is done in it;
    /// and its journal notes the events it sends (`sends.rs`).
    again: bool,
    ended: bool,
    sends: bool,
}

/// An event that never ended: its number, handler, arguments and calls.
#[derive(Debug)]
pub struct Unfinished {
    event: i64,
    pub handler: String,
    pub args: Vec<Tree>,
    calls: Vec<(String, Outcome)>,
    numbered: Vec<Numbered>,
    times: Vec<(String, String, Tree)>,
    salt: Option<Salt>,
    /// Its lines in the journal, to keep when the file is written again.
    lines: Vec<String>,
    /// How many times it started again after its first start.
    again: u32,
    /// A task its handler spawned made a call under Kavach 1.0.0, which
    /// didn't number such calls: it can't be run again, as one call could
    /// get another's outcome.
    unnumbered: bool,
    /// Its journal notes the events it sends: Kavach 1.0.1 didn't.
    sends: bool,
    /// The send of another durable agent that it is the event of, and
    /// whether it ended (decision 0314).
    by: Option<Sender>,
    ended: bool,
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

    /// Whether another durable agent sent it: only that send finds it.
    pub fn is_sent(&self) -> bool {
        self.by.is_some()
    }

    /// Whether it had ended, and runs again for its sender.
    pub fn has_ended(&self) -> bool {
        self.ended
    }

    /// Why it can't be run again, if nothing says which call an outcome in
    /// its journal is for.
    fn unsure(&self) -> Option<&'static str> {
        let salted = self.salt.is_some() || self.numbered.is_empty();
        match (self.unnumbered, salted) {
            (true, _) => Some("made calls in tasks with Kavach 1.0.0, which didn't number them"),
            (false, false) => {
                Some("made calls in tasks, and its line in the journal has lost their `salt`")
            }
            (false, true) => None,
        }
    }

    /// Why it is set aside; a person is told at once about one that can't
    /// go on although it was stopped only once.
    fn set_aside(&self, agent: &str) -> SetAside {
        let (event, handler) = (self.event, self.handler.clone());
        let why = match self.unsure() {
            Some(why) => {
                eprintln!(
                    "event #{event} of {agent} can't go on after the stop, so check what was done: it {why} (spec 8.5)"
                );
                format!("{why}: check what was done")
            }
            None => format!("started {STARTS} times without finishing"),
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

/// What every handle of a journal in the program shares (decision 0313).
/// It is locked while the file is written, or read and written again.
#[derive(Debug, Default)]
pub(crate) struct InUse {
    /// The next event's number.
    next: i64,
    /// The events that run now, or are about to: another start of the
    /// agent leaves them alone.
    running: HashSet<i64>,
}

pub(crate) type Shared = Arc<Mutex<InUse>>;

fn lock(shared: &Shared) -> MutexGuard<'_, InUse> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Debug)]
pub struct Journal {
    agent: String,
    path: PathBuf,
    shared: Shared,
    current: Vec<Current>,
    /// The events set aside when it was opened (decision 0073).
    pub set_aside: Vec<SetAside>,
}

impl Current {
    fn new(event: i64, salt: Salt) -> Current {
        Current {
            event,
            salt,
            recorded: Vec::new(),
            made: 0,
            numbered: Vec::new(),
            times: Vec::new(),
            equal: HashMap::new(),
            passed_over: HashSet::new(),
            stopped: None,
            again: false,
            ended: false,
            sends: true,
        }
    }
}

impl Journal {
    /// The journal of `agent` at `path` (empty if there is none yet), and its events
    /// that never ended, in order. Events that ended are dropped from the
    /// file, which is written again with only the rest, so it never grows
    /// without end; a `next` line keeps the events' numbers going, as
    /// call keys (spec 14.16) must never repeat. Lines a crash cut off
    /// go too. An event that runs now, through another handle of the agent
    /// in `program`, stays as it is.
    pub fn open(agent: &str, path: PathBuf, program: &Program) -> (Journal, Vec<Unfinished>) {
        let shared = program.journal(&path);
        let mut in_use = lock(&shared);
        let mut text = std::fs::read_to_string(&path).unwrap_or_default();
        // Events retried since (spec 8.11) come back, their starts at 0.
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let retried = controls::retried(&dir);
        for line in &retried {
            text.push_str(line);
            text.push('\n');
        }
        let Lines {
            events,
            next,
            mut dropped,
        } = file::read(&text);
        dropped |= !retried.is_empty();
        // A cancelled one that doesn't run now ends without running.
        let (cancelled, events): (Vec<Unfinished>, Vec<Unfinished>) = (events.into_iter())
            .partition(|e| {
                !in_use.running.contains(&e.event) && controls::cancelled(&dir, e.event).is_some()
            });
        for e in &cancelled {
            controls::forget(&dir, e.event);
            dropped = true;
        }
        let next = next.max(in_use.next);
        // An event that started `STARTS` times without finishing would
        // only stop the agent again: its lines move to `set-aside`. So do
        // those of one that could give a call another's outcome.
        let (mut held, events): (Vec<Unfinished>, Vec<Unfinished>) =
            (events.into_iter()).partition(|e| in_use.running.contains(&e.event));
        // One that ended stays while its sender may ask for it again
        // (decision 0314).
        let (ended, events): (Vec<Unfinished>, Vec<Unfinished>) =
            events.into_iter().partition(|e| e.ended);
        let mut senders = Senders::default();
        for e in ended {
            match e.by.as_ref().is_some_and(|by| senders.may_ask(by)) {
                true => held.push(e),
                false => dropped = true,
            }
        }
        let (stuck, rest): (Vec<Unfinished>, Vec<Unfinished>) = events
            .into_iter()
            .partition(|e| e.unsure().is_some() || e.again + 1 >= STARTS);
        let mut events = rest;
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
                        match e.unsure().is_some() {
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
        in_use.next = next;
        in_use.running.extend(events.iter().map(|e| e.event));
        controls::opened(agent, &path, &events, &set_aside);
        drop(in_use);
        let journal = Journal {
            agent: agent.to_string(),
            path,
            shared,
            current: Vec::new(),
            set_aside,
        };
        (journal, events)
    }

    /// Writes line `t` and forces it to the disk before the program goes
    /// on. A journal that can't be written can't keep its promise, so the
    /// caller stops the program, as a database does when its log fails.
    fn append(&self, t: Tree) -> Result<(), String> {
        self.write(&t, true)
    }

    /// Writes line `t`, forced to the disk when `forced`.
    fn write(&self, t: &Tree, forced: bool) -> Result<(), String> {
        let _in_use = lock(&self.shared);
        let new = !self.path.exists();
        if let Some(dir) = self.path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut line = json::write(t, 0);
        line.push('\n');
        let written = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut f| {
                f.write_all(line.as_bytes())?;
                if forced { f.sync_data() } else { Ok(()) }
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
        self.begin_by(handler, args, None)
    }

    /// `begin`, for the event of send `by` of another durable agent.
    pub fn begin_by(
        &mut self,
        handler: &str,
        args: Vec<Tree>,
        by: Option<&Sender>,
    ) -> Result<i64, String> {
        let event = {
            let mut in_use = lock(&self.shared);
            let event = in_use.next;
            in_use.next += 1;
            in_use.running.insert(event);
            event
        };
        under_way::started(&self.agent, &self.path, event);
        let salt = Salt::new();
        self.current.push(Current::new(event, salt));
        let mut line = vec![
            ("event".into(), Tree::Int(event)),
            ("handler".into(), Tree::Text(handler.into())),
            ("args".into(), Tree::Array(args)),
            ("salt".into(), Tree::Text(salt.text())),
            ("sends".into(), Tree::Bool(true)),
        ];
        line.extend(by.map(|by| ("by".into(), by.tree())));
        self.append(Tree::Object(line))?;
        Ok(event)
    }

    /// An event that never ended starts again. The start is written, so
    /// an event that keeps stopping the program is set aside after
    /// `STARTS` starts (decision 0073).
    pub fn again(&mut self, u: Unfinished) -> Result<i64, String> {
        let mut line = vec![("again".into(), Tree::Int(u.event))];
        // One of Kavach 1.0.0 gets its salt now.
        let salt = u.salt.unwrap_or_else(|| {
            let salt = Salt::new();
            line.push(("salt".into(), Tree::Text(salt.text())));
            salt
        });
        self.current.push(Current {
            recorded: u.calls,
            numbered: u.numbered,
            times: u.times,
            again: true,
            ended: u.ended,
            sends: u.sends,
            ..Current::new(u.event, salt)
        });
        if u.ended {
            return Ok(u.event);
        }
        under_way::started(&self.agent, &self.path, u.event);
        self.append(Tree::Object(line))?;
        Ok(u.event)
    }

    /// The handler of `event` returned: the event has ended. `Err` when it
    /// can't: a call was refused as the code did something else than before
    /// the stop, though a task's error was caught, or the journal can't be
    /// written. Gives a text for the audit log when the journal had
    /// outcomes that no call asked for.
    pub fn end(&mut self, event: i64) -> Result<Option<String>, String> {
        let Some(i) = self.current.iter().position(|c| c.event == event) else {
            return Ok(None);
        };
        let c = self.current.remove(i);
        if let Some(why) = c.stopped {
            self.left(event);
            return Err(why);
        }
        if c.ended {
            self.left(event);
            return Ok(None);
        }
        under_way::ended(&self.path, event);
        self.append(Tree::Object(vec![("done".into(), Tree::Int(event))]))?;
        if let Some(dir) = self.path.parent() {
            controls::forget(dir, event);
        }
        self.left(event);
        let Some(calls) = c.unasked() else {
            return Ok(None);
        };
        let text = format!(
            "event #{event} ended without asking for the outcome of: {calls}. These calls were made before the stop, and the event did something else after it: check what was done"
        );
        eprintln!("{}: {text} (spec 8.5)", self.agent);
        Ok(Some(text))
    }

    /// The handler of `event` stopped without returning: a panic, or the
    /// function that started the agent returned. The event is unfinished,
    /// and goes on when the agent starts again, in this program or the
    /// next.
    pub fn left(&mut self, event: i64) {
        self.current.retain(|c| c.event != event);
        lock(&self.shared).running.remove(&event);
    }

    /// The journal's file: two handles of an agent have the same.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn of(&mut self, event: i64) -> Option<&mut Current> {
        self.current.iter_mut().find(|c| c.event == event)
    }
}

#[cfg(test)]
mod tests;
