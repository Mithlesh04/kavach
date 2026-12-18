// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Sends of a durable agent's handler to another agent, in native code
//! (spec 8.5, decision 0314), as the interpreter makes them: each is noted
//! in the sender's journal, and after a restart the same send finds its
//! event in the receiver's again. `AgentSend` notes the send with its
//! arguments; `AgentRun` (`rt_events.rs`), which follows at once, asks
//! here how its event begins and says how it ended.

use crate::rt::panic_with;
use crate::rt_errors::{kv_take_error, set_error};
use crate::rt_journal::{journal, stopped};
use crate::rt_replays::{asking, equal_to, of_event, starting};
use crate::rt_tasks::CANCELLING;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_core::journal::{Send, Sent, Start};
use kavach_runtime_core::json::Tree;
use std::cell::RefCell;

/// A send between `AgentSend` and `AgentRun`: to which handler of which
/// agent, its arguments, and the durable agent that makes it.
struct Pending {
    agent: i64,
    handler: String,
    args: Vec<Tree>,
    from: Option<(i64, Send)>,
}

/// A send of a durable agent whose event runs, and whether the event had
/// ended before the stop.
pub(crate) struct Sending {
    from: i64,
    send: Send,
    had_ended: bool,
}

/// What a send does: runs its event, or gives this value (or the error
/// left for `kv_take_error`).
pub(crate) enum Begins {
    Event(Option<Box<Sending>>),
    Outcome(i64),
}

thread_local! {
    static PENDING: RefCell<Option<Pending>> = const { RefCell::new(None) };
    /// How the event that a send runs starts, for its `JournalBegin`.
    static START: RefCell<Option<Start>> = const { RefCell::new(None) };
}

/// `AgentSend`: handler `name` of agent `agent` gets the arguments in tuple
/// `args` (both owned).
pub(crate) fn note(agent: i64, name: i64, args: i64, line: i32) {
    let handler = crate::shapes::with_str(name, str::to_string);
    crate::heap::release(name);
    let args = crate::rt_journal::items(args);
    if starting(agent) {
        return;
    }
    let call = format!("{}.{handler}", crate::rt_agents::name_of(agent));
    let request = Tree::Array(args);
    let from = crate::rt_journal::sending(&call, &request).transpose();
    let from = from.unwrap_or_else(|why| panic_with(&why, line));
    let Tree::Array(args) = request else { return };
    PENDING.set(Some(Pending {
        agent,
        handler,
        args,
        from,
    }));
}

/// How the event starts that a send runs now, if it isn't a plain one.
pub(crate) fn start() -> Option<Start> {
    START.take()
}

/// What the send that `note` noted does, if it did.
pub(crate) fn begin(line: i32) -> Begins {
    let Some(p) = PENDING.take() else {
        return Begins::Event(None);
    };
    let Some((from, send)) = p.from else {
        // The same event, run again after a restart, waits for a person:
        // this send waits for it, and no second request is made.
        return match equal_to(p.agent, &p.handler, &p.args) {
            Some(task) => Begins::Outcome(wait(task, line)),
            None => Begins::Event(None),
        };
    };
    if let Some(why) = send.failed() {
        let text = crate::heap::first_of(&Shape::Str);
        set_error(crate::shapes::new_text(why, text));
        return Begins::Outcome(0);
    }
    loop {
        let sent = match journal(p.agent, |j| j.sent(&send, &p.handler, &p.args)) {
            Some(sent) => sent,
            None => match send.without_journal() {
                Ok(()) => {
                    let had_ended = false;
                    return Begins::Event(Some(Box::new(Sending {
                        from,
                        send,
                        had_ended,
                    })));
                }
                Err(why) => Err(why),
            },
        };
        let running = match sent {
            Ok(Sent::Starts(start)) => {
                let had_ended = matches!(&start, Start::Again(u) if u.has_ended());
                START.set(Some(start));
                return Begins::Event(Some(Box::new(Sending {
                    from,
                    send,
                    had_ended,
                })));
            }
            Ok(Sent::Running(event)) => event,
            Err(why) => {
                let event = send.event();
                let why = journal(from, |j| j.stop(event, why.clone())).unwrap_or(why);
                panic_with(&why, line)
            }
        };
        let Some(task) = of_event(p.agent, running) else {
            // It is about to end, or to wait for a person.
            let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
            crate::rt_waits::sleep_until(soon, line);
            if CANCELLING.get() {
                return Begins::Outcome(0);
            }
            continue;
        };
        // It may wait for a person, and then this task does too.
        asking(true);
        let value = wait(task, line);
        asking(false);
        if !CANCELLING.get() {
            let error = kv_take_error();
            let ended = journal(p.agent, |j| j.has_ended(running));
            let why =
                (error != 0 && ended == Some(false)).then(|| crate::display::show_error(error));
            set_error(error);
            let sending = Sending {
                from,
                send,
                had_ended: false,
            };
            sending.ended(why.as_deref(), line);
        }
        return Begins::Outcome(value);
    }
}

/// Waits for task `task` (owned): its value, or 0 with its error left.
fn wait(task: i64, line: i32) -> i64 {
    crate::rt_tasks::task_op(RtOp::TaskWait, task, 0, 0, line)
}

impl Sending {
    /// The handler returned, with a value or an error, or panicked with
    /// `why`: the sender's journal notes it.
    pub(crate) fn ended(&self, panicked: Option<&str>, line: i32) {
        if let (true, Some(why)) = (self.had_ended, panicked) {
            let why = journal(self.from, |j| j.send_stopped(&self.send, why));
            panic_with(&why.unwrap_or_default(), line);
        }
        if let Some(written) = journal(self.from, |j| j.send_ended(&self.send, panicked)) {
            stopped(written, line);
        }
    }
}
