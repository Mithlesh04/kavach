// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What runs inside an agent (spec 8.3): the running agents of a task,
//! innermost last, each with its event (8.5), the capability calls under
//! way in it, and where in the event the task is (decision 0312). A task
//! starts inside the agent that spawned it.

use crate::heap::{release, retain, slots};
use kavach_runtime_core::journal::{Call, Journal, Outcome, Place};
use std::cell::RefCell;

/// A running agent.
#[derive(Clone)]
pub struct Inside {
    /// Its record (a reference), and its kind.
    pub(crate) agent: i64,
    pub(crate) kind: i64,
    /// The journaled event its handler is in, 0 for none.
    pub(crate) event: i64,
    /// How many capability calls are under way in it. What their
    /// implementations do isn't journaled, clock reads, waits and calls
    /// alike: the outermost call's outcome is.
    calls: usize,
    /// Those of a durable agent's event, and how many of them were under
    /// way where this task was spawned.
    pub(crate) journaled: Vec<Call>,
    pub(crate) spawned_in: usize,
    pub(crate) place: Place,
    /// The checks of the calls under way that this task made itself
    /// (`rt_agents::PENDING`).
    pub(crate) checks: Vec<i64>,
    /// The outcome found for the call starting here, until it is read.
    pub(crate) found: Option<Outcome>,
}

impl Inside {
    /// The task stops: the calls it made itself are over.
    pub(crate) fn leave_calls(&mut self) {
        self.journaled.truncate(self.spawned_in);
        self.calls = self.spawned_in;
    }
}

thread_local! {
    /// The running agents, innermost last.
    pub static RUNNING: RefCell<Vec<Inside>> = const { RefCell::new(Vec::new()) };
}

/// `f` on the innermost running agent, if there is one.
pub(crate) fn top<R>(f: impl FnOnce(&mut Inside) -> R) -> Option<R> {
    RUNNING.with(|r| r.borrow_mut().last_mut().map(f))
}

/// A handler of agent `agent` (owned), of kind `kind`, starts.
pub(crate) fn enter(agent: i64, kind: i64) {
    let inside = Inside {
        agent,
        kind,
        event: 0,
        calls: 0,
        journaled: Vec::new(),
        spawned_in: 0,
        place: Place::handler(),
        checks: Vec::new(),
        found: None,
    };
    RUNNING.with(|r| r.borrow_mut().push(inside));
}

/// The kind and the journal handle of the agent running here.
pub fn running() -> Option<(i64, i64)> {
    top(|t| (t.kind, slots(t.agent)[0] as i64))
}

/// The journal handle of the agent whose handler runs here, when no
/// capability's implementation is running inside it.
pub(crate) fn handler_running() -> Option<i64> {
    top(|t| (t.calls == 0 && t.journaled.is_empty()).then(|| slots(t.agent)[0] as i64)).flatten()
}

/// A capability call of the running agent starts, or has ended.
pub(crate) fn in_call(change: impl FnOnce(usize) -> usize) {
    top(|t| t.calls = change(t.calls));
}

/// The key of the call that the agent named `name` makes here (spec
/// 14.16), which its approval's request has too (8.3): `None` outside a
/// durable agent's event.
pub(crate) fn call_key(name: &str) -> Option<String> {
    top(|t| t.journaled.last().map(|c| Journal::key(c, name))).flatten()
}

/// Puts `agents` in place of this thread's running agents, giving those:
/// tasks switching on one thread keep their own (`rt_coroutines.rs`).
pub(crate) fn swap(agents: Vec<Inside>) -> Vec<Inside> {
    RUNNING.with(|r| std::mem::replace(&mut *r.borrow_mut(), agents))
}

/// What a new task starts inside: the running agent, with a reference for
/// the task; a copy of its record for a task on `another_thread`, as
/// reference counts aren't atomic.
pub(crate) fn inherited(another_thread: bool) -> Option<Inside> {
    let mut given = top(|t| {
        // What a call's implementation spawns isn't the event's.
        let place = match t.journaled.is_empty() {
            true => t.place.spawn(),
            false => t.place.clone(),
        };
        Inside {
            place,
            spawned_in: t.journaled.len(),
            checks: Vec::new(),
            ..t.clone()
        }
    })?;
    if another_thread {
        let ty = crate::heap::obj(given.agent).ty();
        given.agent = crate::send::copy(given.agent as u64, ty) as i64;
    } else {
        retain(given.agent);
    }
    Some(given)
}

/// The task's thread starts inside `agent`.
pub(crate) fn inherit(agent: Option<Inside>) {
    if let Some(a) = agent {
        RUNNING.with(|r| r.borrow_mut().push(a));
    }
}

/// The task has ended: its agents are let go of.
pub(crate) fn leave() {
    while let Some(left) = RUNNING.with(|r| r.borrow_mut().pop()) {
        crate::rt_agents::let_go(&left);
        release(left.agent);
    }
}
