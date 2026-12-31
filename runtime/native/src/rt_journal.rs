// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents in native code (spec 8.5, decision 0025): the journal
//! (`kavach_runtime_core::journal`, the interpreter's too) of each started
//! agent that has one, the events it left unfinished, and values to and
//! from JSON. The code that calls these ops is made by
//! `compiler/lower/src/lower_agents.rs` and `lower_guard.rs`, only for
//! agents with a `journal`, so other programs don't link this.

use crate::heap::{obj, release, slots};
use crate::rt::{panic_with, type_of};
use crate::rt_inside::top;
use crate::rt_json_decode::unmade;
use crate::shapes::{shape, with_str};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::journal::{Journal, Outcome, Place, Send, Start, Unfinished};
use kavach_runtime_core::json::Tree;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Mutex;

/// A started agent's journal; the events left to run again; and the one
/// starting again now.
struct Durable {
    handle: i64,
    journal: Journal,
    unfinished: VecDeque<Unfinished>,
    again: Option<Unfinished>,
}

static DURABLE: Mutex<Vec<Durable>> = Mutex::new(Vec::new());

fn with<R>(handle: i64, f: impl FnOnce(&mut Durable) -> R) -> R {
    let mut all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
    let d = all.iter_mut().find(|d| d.handle == handle);
    f(d.expect("an agent with a journal"))
}

fn text(p: i64) -> String {
    let s = with_str(p, str::to_string);
    release(p);
    s
}

/// `f` on the journal of agent `handle`, if it has one.
pub(crate) fn journal<R>(handle: i64, f: impl FnOnce(&mut Journal) -> R) -> Option<R> {
    let mut all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
    let d = all.iter_mut().find(|d| d.handle == handle)?;
    Some(f(&mut d.journal))
}

/// The items of tuple `t` (owned) as JSON.
pub(crate) fn items(t: i64) -> Vec<Tree> {
    if t == 0 {
        return Vec::new();
    }
    let types = match shape(obj(t).ty()) {
        Shape::Tuple(ts) => ts.clone(),
        _ => Vec::new(),
    };
    let out = types
        .iter()
        .zip(slots(t))
        .map(|(ty, s)| crate::rt_json::encode(*s as i64, *ty))
        .collect();
    release(t);
    out
}

/// The numbers of list `p` (owned).
fn words(p: i64) -> Vec<i64> {
    let words = slots(p).iter().map(|n| *n as i64).collect();
    release(p);
    words
}

/// `t` as a value of type `ty`, with the decoding `templates` (owned)
/// and the `plan` of whole numbers with their own limits in it
/// (`rt_json_wholes.rs`): one past them is of another type.
fn value(t: &Tree, ty: Type, templates: i64, plan: &[i64], line: i32) -> i64 {
    crate::rt_json_wholes::begin(plan);
    let root = crate::rt_json_wholes::root();
    let read = || unmade(|| crate::rt_json_decode::decode_at(t, ty, "", templates, root));
    let decoded = crate::rt_json_fields::as_state(read);
    crate::rt_json_wholes::end();
    unmade(|| release(templates));
    match decoded {
        Ok(v) => v as i64,
        Err(_) => panic_with("the journal holds a value of another type", line),
    }
}

/// The program ends: the events its agents leave for the next start.
fn say_unfinished() {
    eprint!("{}", kavach_runtime_core::journal::under_way::left());
}

/// The journal ops (operands owned). `code` is the result type.
pub fn journal_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    match op {
        // The agent with guard `a` keeps its journal in file `b`.
        RtOp::JournalOpen => {
            let _ = crate::rt_std::JOURNALED.set(crate::rt_std::Journaled {
                time: journaled_time,
                waits,
                waited,
                stopped_at,
                stops_at,
                left,
            });
            let path = text(b);
            if let Err(why) = kavach_runtime_core::agents::lock_folder(path.as_ref()) {
                panic_with(&why, line);
            }
            static AT_END: std::sync::Once = std::sync::Once::new();
            AT_END.call_once(|| crate::rt_end::at_exit(say_unfinished));
            let agent = crate::rt_agents::name_of(a);
            let (journal, unfinished) =
                Journal::open(&agent, path.into(), crate::rt_agents::program());
            crate::rt_agents::note_set_aside(a, &journal.set_aside);
            let mut all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
            all.retain(|d| d.handle != a);
            all.push(Durable {
                handle: a,
                journal,
                unfinished: unfinished.into(),
                again: None,
            });
            0
        }
        // The next unfinished event: its handler's place in the names
        // `b`, or -1 when there are no more.
        RtOp::JournalNext => {
            let names = text(b);
            let Some(u) = with(a, |d| d.unfinished.pop_front()) else {
                return -1;
            };
            let Some(i) = names.split(' ').position(|n| n == u.handler) else {
                let why = format!(
                    "the journal has an event of `{}`, which this agent no longer handles",
                    u.handler
                );
                panic_with(&why, line);
            };
            with(a, |d| d.again = Some(u));
            i as i64
        }
        // An argument of the event starting again: `b` holds its place,
        // then its plan.
        RtOp::JournalArg => {
            let words = words(b);
            let at = words.first().map_or(0, |n| *n as usize);
            let arg = with(a, |d| {
                d.again.as_ref().and_then(|u| u.args.get(at)).cloned()
            });
            let plan = words.get(1..).unwrap_or_default();
            value(&arg.unwrap_or(Tree::Null), type_of(code), c, plan, line)
        }
        // Handler `b` starts with the arguments in tuple `c`: a new event,
        // or the one starting again, here or for a send.
        RtOp::JournalBegin => {
            let (handler, args) = (text(b), items(c));
            let sent = crate::rt_sends::start();
            let begun = with(a, |d| match (sent, d.again.take()) {
                (Some(Start::Again(u)), _) => d.journal.again(*u),
                (None, Some(u)) => d.journal.again(u),
                (Some(Start::New(by)), _) => d.journal.begin_by(&handler, args, by.as_ref()),
                (None, None) => d.journal.begin(&handler, args),
            });
            match begun {
                Ok(event) => {
                    top(|t| t.event = event);
                    // The audit log's request is the event's number (8.6).
                    if let Some((_, handle)) = crate::rt_inside::running() {
                        crate::rt_agents::with_agent(handle as usize, |s| {
                            s.guard.event_request(event)
                        });
                    }
                }
                Err(why) => panic_with(&why, line),
            }
            0
        }
        // A handler whose task is being cancelled (the program ends while
        // it waits) didn't return: its event stays unfinished (spec 8.5).
        RtOp::JournalEnd if crate::rt_tasks::CANCELLING.get() => {
            left();
            0
        }
        // An event of a stopped handle stays unfinished too (spec 8.11).
        RtOp::JournalEnd
            if crate::rt_inside::running().is_some_and(|(_, h)| {
                crate::rt_agents::with_agent(h as usize, |s| s.guard.is_stopped())
            }) =>
        {
            left();
            0
        }
        RtOp::JournalEnd => {
            let event = top(|t| t.event).unwrap_or(0);
            match with(a, |d| d.journal.end(event)) {
                Ok(Some(text)) => crate::rt_agents::note(a, &text),
                Ok(None) => {}
                Err(why) => panic_with(&why, line),
            }
            0
        }
        // Before call `b` with the arguments in tuple `c`: 1 when the
        // journal has its value, 2 its error, 0 when it must run.
        RtOp::JournalRecorded => {
            let (call, request) = (text(b), Tree::Array(items(c)));
            let started = top(|t| {
                let outer = t.journaled.last();
                with(a, |d| {
                    (d.journal).call(t.event, &mut t.place, outer, &call, &request)
                })
            });
            match started {
                Some(Ok((_, Some(outcome)))) => {
                    let n = if matches!(outcome, Outcome::Ok(_)) {
                        1
                    } else {
                        2
                    };
                    top(|t| t.found = Some(outcome));
                    n
                }
                Some(Ok((call, None))) => {
                    top(|t| t.journaled.push(call));
                    0
                }
                Some(Err(why)) => panic_with(&why, line),
                None => 0,
            }
        }
        // The value or error found, with the decoding templates `b` and
        // the plan `c`.
        RtOp::JournalValue => {
            let plan = words(c);
            let found = top(|t| t.found.take()).flatten();
            let tree = match found {
                Some(Outcome::Ok(t) | Outcome::Err(t)) => t,
                None => Tree::Null,
            };
            value(&tree, type_of(code), b, &plan, line)
        }
        // The call ran: its value (`b` is 1) or error (2), in tuple `c`.
        RtOp::JournalRecord => {
            let t = items(c).pop().unwrap_or(Tree::Null);
            let outcome = match b {
                1 => Outcome::Ok(t),
                _ => Outcome::Err(t),
            };
            let Some(call) = top(|t| t.journaled.pop()).flatten() else {
                return 0;
            };
            stopped(with(a, |d| d.journal.record(&call, outcome)), line)
        }
        // `agents.call_key()` (spec 14.16): the running call's key, or
        // `none` outside a durable agent's capability call.
        RtOp::JournalCallKey => {
            let name = top(|t| slots(t.agent)[0] as i64).map(crate::rt_agents::name_of);
            let key = name.and_then(|n| crate::rt_inside::call_key(&n));
            let text_ty = match shape(type_of(code)) {
                Shape::Optional(t) => *t,
                _ => type_of(code),
            };
            crate::rt_data::optional(key.map(|k| crate::shapes::new_text(&k, text_ty)), code)
        }
        _ => 0,
    }
}

/// 0 when the journal was written; a panic when it couldn't be, as a
/// journal that can't be written can't keep its promise (spec 8.5).
pub(crate) fn stopped(written: Result<(), String>, line: i32) -> i64 {
    match written {
        Ok(()) => 0,
        Err(why) => panic_with(&why, line),
    }
}

/// `f` on the journal of the running handler, its event and where in it
/// this is: `None` outside a durable agent's event, and inside a call's
/// implementation, whose outcome is what the journal has (spec 8.5).
fn here<R>(f: impl FnOnce(&mut Journal, i64, &mut Place) -> R) -> Option<R> {
    let handle = crate::rt_inside::handler_running()?;
    top(|t| {
        let mut all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
        let d = all.iter_mut().find(|d| d.handle == handle)?;
        (t.event != 0).then(|| f(&mut d.journal, t.event, &mut t.place))
    })
    .flatten()
}

/// The durable agent whose handler sends `name` here with `args`, and the
/// send, numbered in its journal (decision 0314).
pub(crate) fn sending(name: &str, args: &Tree) -> Option<Result<(i64, Send), String>> {
    top(|t| {
        let (handle, outer) = (slots(t.agent)[0] as i64, t.journaled.last());
        let sent = journal(handle, |j| j.send(t.event, &mut t.place, outer, name, args))?;
        Some(sent.transpose()?.map(|send| (handle, send)))
    })
    .flatten()
}

/// A durable handler's clock read or a wait's end, `call` (spec 8.5,
/// decision 0062): the moment its journal has, or `now`, journaled.
fn journaled_time(call: &str, now: i64, line: i32) -> i64 {
    match here(|j, event, place| j.time(event, place, call, now)) {
        Some(Ok(ms)) => ms,
        Some(Err(why)) => panic_with(&why, line),
        None => now,
    }
}

/// Where a wait with a time limit is, and how it ended before a crash.
fn waits() -> Option<(String, Option<Option<i64>>)> {
    here(|j, event, place| j.waits(event, place)).flatten()
}

/// How the wait at `at` ended: at its limit of `passed` ms, or in time.
fn waited(at: &str, passed: Option<i64>, line: i32) {
    if let Some(written) = here(|j, event, _| j.waited(event, at, passed)) {
        stopped(written, line);
    }
}

/// The handler running here stops without returning: its event is
/// unfinished.
fn left() {
    if let Some((agent, event)) = top(|t| (slots(t.agent)[0] as i64, t.event))
        && event != 0
    {
        with(agent, |d| d.journal.left(event));
    }
}

/// The journal's file of agent `handle`, the same for each of the agent's
/// handles; `None` when it has none.
pub(crate) fn file_of(handle: i64) -> Option<PathBuf> {
    let all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
    let d = all.iter().find(|d| d.handle == handle)?;
    Some(d.journal.path().to_path_buf())
}

/// The time limit at which this task stopped before a crash.
fn stopped_at() -> Option<i64> {
    here(|j, event, place| j.stopped_at(event, place)).flatten()
}

/// This task's time `ms` ran out: it doesn't run again after a crash.
fn stops_at(ms: i64, line: i32) {
    // A call it was in ended with no outcome: it is still under way here,
    // unless the task was spawned inside it.
    top(|t| t.leave_calls());
    if let Some(written) = here(|j, event, place| j.stops_at(event, place, ms)) {
        stopped(written, line);
    }
}

// The group's runtime entry (`RtOp::entry`, decision 0024).
crate::rt_data::entry!(kv_rt_journal, |op, a, b, c, code, line| {
    journal_op(op, a, b, c, code, line)
});

/// The event agent `handle` is about to run again: its number, handler
/// and arguments (`rt_replays.rs`), and whether another durable agent sent it.
pub(crate) fn replaying(handle: i64) -> Option<(i64, String, Vec<Tree>, bool)> {
    let all = DURABLE.lock().unwrap_or_else(|e| e.into_inner());
    let u = all.iter().find(|d| d.handle == handle)?.again.as_ref()?;
    Some((u.number(), u.handler.clone(), u.args.clone(), u.is_sent()))
}
