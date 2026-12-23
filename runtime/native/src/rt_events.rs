// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A send to an agent (`bot.request(order)`, spec 8.8, decision 0076):
//! the handler runs at once, in the sender's own task, and a panic in it
//! stops only the handler. The send fails with `panicked: …`, the panic
//! goes to the agent's audit log, and the agent goes on serving. The code
//! that calls this is made by `compiler/lower/src/lower_events.rs`.
//!
//! The handler runs through a thunk, as a task's body does: it hands its
//! value or error over with `TaskDone` or `TaskFail`, which go to the top
//! of `rt_tasks::EVENTS` while an event runs (and to the task otherwise).

use crate::heap::release;
use crate::rt_tasks::{EVENTS, MARKS};

/// `AgentRun`: runs closure `closure` (owned), the thunk of a send of
/// handler `name` (text, owned) to agent `agent`. Its value, or 0 with
/// its error left for `kv_take_error`.
pub(crate) fn run(closure: i64, agent: i64, name: i64, line: i32) -> i64 {
    let handler = crate::shapes::with_str(name, str::to_string);
    release(name);
    // A send on a stopped handle fails (spec 8.11).
    let stopped = crate::rt_agents::with_agent(agent as usize, |s| {
        s.guard
            .is_stopped()
            .then(|| format!("{} was stopped", s.guard.settings.name))
    });
    if let Some(why) = stopped {
        release(closure);
        let text = crate::heap::first_of(&kavach_kir::Shape::Str);
        crate::rt_errors::set_error(crate::shapes::new_text(&why, text));
        return 0;
    }
    let sending = match crate::rt_sends::begin(line) {
        crate::rt_sends::Begins::Event(sending) => sending,
        crate::rt_sends::Begins::Outcome(value) => {
            release(closure);
            return value;
        }
    };
    let ended = |panicked: Option<&str>| {
        if let Some(s) = &sending {
            s.ended(panicked, line);
        }
    };
    let marks = MARKS.with(|m| m.borrow().len());
    let running = running_depth();
    let queues = crate::rt_task_errors::gpu_queues();
    EVENTS.with(|e| e.borrow_mut().push(None));
    // SAFETY: the code generator compiled an event's thunk as
    // `fn(closure)`, which borrows the closure.
    #[allow(unsafe_code)]
    let thunk: extern "C-unwind" fn(i64) = unsafe { crate::shapes::closure_fn(closure) };
    // A panic lists the handler's calls and the send (spec 5.6).
    let here = 0u8;
    let began = crate::call_places::start_at(&here, true);
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| thunk(closure)));
    crate::call_places::swap_start(began);
    release(closure);
    let given = EVENTS.with(|e| e.borrow_mut().pop()).flatten();
    match (ran, given) {
        (Err(payload), _) => {
            // What the handler's unwound frames left: their marks of spawned
            // tasks, their agents, their `update`s and their GPU sums.
            MARKS.with(|m| m.borrow_mut().truncate(marks));
            let panicked = &crate::rt_task_errors::PANICKED;
            panicked.store(true, std::sync::atomic::Ordering::Relaxed);
            pop_to(running);
            crate::send::let_go_after_panic();
            crate::rt_task_errors::gpu_sums_let_go(queues);
            crate::rt_task_errors::drops_after_panic();
            let why = crate::rt_task_errors::panic_text(payload);
            crate::rt_agents::note(agent, &format!("{handler} {why}"));
            crate::rt_replays::handler_panicked();
            ended(Some(&why));
            let text = crate::heap::first_of(&kavach_kir::Shape::Str);
            crate::rt_errors::set_error(crate::shapes::new_text(&why, text));
            0
        }
        (Ok(()), Some((value, 0))) => {
            ended(None);
            value as i64
        }
        (Ok(()), Some((_, error))) => {
            ended(None);
            crate::rt_errors::set_error(error);
            0
        }
        // The task is cancelled, or its time limit passed: the handler left
        // at a wait, and the sender leaves next (`passes/src/cancel.rs`).
        (Ok(()), None) if crate::rt_tasks::CANCELLING.get() => {
            pop_to(running);
            0
        }
        (Ok(()), None) => crate::rt::panic_with("the event gave no result", line),
    }
}

/// How many agents are running now (pushed by the events under way).
pub(crate) fn running_depth() -> usize {
    crate::rt_inside::RUNNING.with(|r| r.borrow().len())
}

/// Pops the agents past the first `depth`: a panic skipped their pops.
/// Their events are unfinished.
pub(crate) fn pop_to(depth: usize) {
    if let Some(j) = crate::rt_std::JOURNALED.get()
        && running_depth() > depth
    {
        (j.left)();
    }
    while let Some(left) = crate::rt_inside::RUNNING.with(|r| {
        let mut r = r.borrow_mut();
        (r.len() > depth).then(|| r.pop()).flatten()
    }) {
        crate::rt_agents::let_go(&left);
        crate::heap::release(left.agent);
    }
}
