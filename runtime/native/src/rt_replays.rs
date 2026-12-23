// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Events run again after a restart, in native code (spec 8.3, decision
//! 0072), as the interpreter runs them: each in a task, which `start`
//! waits for until it ends or waits for a person. One that waits goes
//! on as a task of `start`'s caller; a send of the same event joins it.
//! Every one's outcome goes to the audit log. The code that calls these
//! ops is made by `compiler/lower/src/lower_replay.rs`.

use crate::heap::{obj, release, retain, slots};
use crate::rt_tasks::{ME, sched};
use kavach_kir::{RtOp, Shape};
use kavach_runtime_core::json::Tree;
use kavach_runtime_core::tasks::TaskId;
use std::sync::Mutex;

/// A replayed event's task: its agent (the guard's handle), the event's
/// number, handler and arguments, and the task object, kept while it
/// waits for a person.
struct Replay {
    agent: i64,
    task: TaskId,
    object: i64,
    event: i64,
    handler: String,
    args: Vec<Tree>,
    /// Whether another durable agent sent it.
    sent: bool,
}

/// Replayed events: the ones being started, then those left waiting.
static REPLAYS: Mutex<Vec<Replay>> = Mutex::new(Vec::new());
/// The tasks waiting for a person's answer now (`rt_agents.rs`).
static ASKING: Mutex<Vec<TaskId>> = Mutex::new(Vec::new());

/// This task starts (`true`) or stops waiting for a person's answer.
pub(crate) fn asking(on: bool) {
    let me = ME.get();
    let mut all = ASKING.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|t| *t != me);
    if on {
        all.push(me);
    }
}

fn replays() -> std::sync::MutexGuard<'static, Vec<Replay>> {
    REPLAYS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A handler panicked in this task. A replayed event has no sender: the
/// panic was printed and written to the audit log, and its error needs
/// printing no second time.
pub(crate) fn handler_panicked() {
    let me = ME.get();
    if replays().iter().any(|r| r.task == me) {
        crate::rt_tasks::with_task(crate::rt_tasks::TASK.get(), |t| t.quiet.set(true));
    }
}

/// Whether this task is the one of an event that agent `agent` starts
/// again now: no send of anything.
pub(crate) fn starting(agent: i64) -> bool {
    let me = ME.get();
    replays().iter().any(|r| r.task == me && r.agent == agent)
        && crate::rt_journal::replaying(agent).is_some()
}

/// The task (a reference) of event `event` of agent `agent`, which runs
/// again and was left waiting for a person.
pub(crate) fn of_event(agent: i64, event: i64) -> Option<i64> {
    waiting(agent, |r| r.event == event)
}

/// The same for handler `handler` with arguments equal to `args`. An event
/// that another durable agent sent is only for that agent.
pub(crate) fn equal_to(agent: i64, handler: &str, args: &[Tree]) -> Option<i64> {
    waiting(agent, |r| !r.sent && r.handler == handler && r.args == args)
}

fn waiting(agent: i64, is: impl Fn(&Replay) -> bool) -> Option<i64> {
    let all = replays();
    let mut found = all.iter().filter(|r| r.object != 0 && is(r)).peekable();
    found.peek()?;
    let journal = crate::rt_journal::file_of(agent);
    let task = found.find(|r| crate::rt_journal::file_of(r.agent) == journal)?;
    retain(task.object);
    Some(task.object)
}

/// The ops (operands owned). `code` is the result type.
pub(crate) fn run(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    match op {
        // The event's task, from closure `a`, of agent `b`.
        RtOp::AgentReplay => {
            let (event, handler, args, sent) = crate::rt_journal::replaying(b).unwrap_or_default();
            // Started in another agent's handler, it is no task of that
            // event: what the handler does next has the same place.
            let place = crate::rt_inside::top(|t| t.place.clone());
            let task = crate::rt_tasks::spawn_task(a, code, line);
            if let Some(place) = place {
                crate::rt_inside::top(|t| t.place = place);
            }
            let named = format!("event #{event} of {handler}");
            crate::rt_tasks::with_task(task, |t| *t.event.borrow_mut() = Some(named));
            replays().push(Replay {
                agent: b,
                task: crate::rt_tasks::task_id(task),
                object: 0,
                event,
                handler,
                args,
                sent,
            });
            task
        }
        // `start` waits for task `b` until it ends or asks a person.
        RtOp::AgentReplayWait => {
            let id = crate::rt_tasks::task_id(b);
            loop {
                if sched().is_done(id) || crate::rt_tasks::CANCELLING.get() {
                    replays().retain(|r| r.task != id);
                    release(b);
                    return 0;
                }
                if ASKING
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .contains(&id)
                    && let Some(r) = replays().iter_mut().find(|r| r.task == id)
                {
                    r.object = b;
                    return 0;
                }
                let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
                crate::rt_waits::sleep_until(soon, line);
            }
        }
        // `bot.wait()`: until no event agent `a`'s `start` went on with is
        // under way. One that ended, a panic too, is done (decision 0318).
        RtOp::AgentWaitAll => {
            let journal = crate::rt_journal::file_of(a);
            loop {
                let left = replays().iter().any(|r| {
                    r.task != ME.get()
                        && !sched().is_done(r.task)
                        && crate::rt_journal::file_of(r.agent) == journal
                });
                if !left || crate::rt_tasks::CANCELLING.get() {
                    return 0;
                }
                let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
                crate::rt_waits::sleep_until(soon, line);
            }
        }
        // The event ended with value (`b` is 1) or error (2) in tuple `c`.
        RtOp::AgentReplayEnd => {
            let me = ME.get();
            let left = {
                let mut all = replays();
                let at = all.iter().position(|r| r.task == me);
                at.map(|i| all.remove(i))
            };
            let shown = left.as_ref().map(|r| {
                if b == 1 && crate::rt_agents::gives_secret(a as usize, &r.handler) {
                    return "<secret>".to_string();
                }
                let ty = match crate::shapes::shape(obj(c).ty()) {
                    Shape::Tuple(ts) => ts.first().copied().unwrap_or(kavach_kir::Type::Unit),
                    _ => kavach_kir::Type::Unit,
                };
                match b {
                    1 => crate::display::display(slots(c)[0] as i64, ty, false),
                    _ => crate::display::show_error(slots(c)[0] as i64),
                }
            });
            release(c);
            if let (Some(r), Some(shown)) = (left, shown) {
                let outcome = if b == 1 { "ok" } else { "error" };
                let text = format!(
                    "finished after a restart: event #{} of {}: {outcome} {shown}",
                    r.event, r.handler
                );
                crate::rt_agents::note(a, &text);
                if r.object != 0 {
                    release(r.object);
                }
            }
            0
        }
        _ => 0,
    }
}
