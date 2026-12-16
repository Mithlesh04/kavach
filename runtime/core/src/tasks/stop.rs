// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `task.cancel()` (spec 9.6, decision 0075): a task cancelled this way
//! stops at once, at its next wait, the end of a loop's round or the
//! start of a call, even when it only computes. Code checks `must_stop`
//! there; `any_stop_now` makes the check one read when nothing was ever
//! cancelled this way, so loops pay almost nothing.
//!
//! `spawn … within d` stops a task the same way once its time is up: it
//! checks its own deadline at those points, so it stops even when it
//! holds the turn and nothing else can run to cancel it, and its waits
//! end at the deadline (`wait.rs`).

use super::{SLOT_MASK, Scheduler, TaskId};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// How many tasks were ever cancelled with `cancel()` or given a time
/// limit: until then, the checks ask the scheduler nothing.
static STOP_NOW: AtomicUsize = AtomicUsize::new(0);

/// Whether any task was ever cancelled with `cancel()` or given a time
/// limit.
pub fn any_stop_now() -> bool {
    STOP_NOW.load(Ordering::Relaxed) != 0
}

impl Scheduler {
    /// The program is ending (a task panicked): from now on every task
    /// that waits, or is waiting, stops instead.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        self.wake_everyone();
    }

    /// `task.cancel()`: cancels `task` so that it stops at once. A task
    /// that has ended is left as it is (decision 0075). Whether `task`
    /// had not ended yet, so it now counts as cancelled.
    pub fn cancel_now(&self, task: TaskId) -> bool {
        {
            let mut st = self.lock_of(task);
            if st.task(task).is_none_or(|t| t.done) {
                return false;
            }
            st.tasks[task & super::SLOT_MASK].stop_now = true;
        }
        STOP_NOW.fetch_add(1, Ordering::Relaxed);
        self.cancel(task);
        true
    }

    /// Whether `task` was cancelled, and doesn't run its `drop`s now.
    pub fn is_cancelled(&self, task: TaskId) -> bool {
        (self.lock_of(task).task(task)).is_some_and(|t| t.cancelled && !t.cleaning)
    }

    /// Whether task `me` must stop now: it was cancelled with `cancel()`,
    /// and it holds no `Shared` value's lock (an `update` runs to its end
    /// first, spec 9.6).
    pub fn must_stop(&self, me: TaskId) -> bool {
        any_stop_now() && !super::holding() && (self.stops_now(me) || self.out_of_time(me))
    }

    fn stops_now(&self, me: TaskId) -> bool {
        self.lock_of(me)
            .task(me)
            .is_some_and(|t| t.stop_now && !t.cleaning)
    }

    /// `spawn … within ms`: task `task` stops once `ms` milliseconds have
    /// passed from now, or at the limit of the task that spawned it, if
    /// that is sooner.
    pub fn set_within(&self, task: TaskId, ms: i64) {
        let at = Instant::now() + Duration::from_millis(ms.max(0) as u64);
        self.limit(task, (at, ms));
    }

    /// `task`, which `me` just spawned, has `me`'s time limit, if it has
    /// one: a child that only computes would keep the turn past it, and
    /// `me` could never stop (spec 9.6).
    pub fn share_limit(&self, me: TaskId, task: TaskId) {
        if !any_stop_now() {
            return;
        }
        let limit = (self.lock_of(me).task(me))
            .filter(|t| !t.cleaning)
            .and_then(|t| t.deadline);
        if let Some(limit) = limit {
            self.limit(task, limit);
        }
    }

    /// `task` stops at `limit`, unless it stops sooner already.
    fn limit(&self, task: TaskId, limit: (Instant, i64)) {
        let mut st = self.lock_of(task);
        if st.task(task).is_none_or(|t| t.done) {
            return;
        }
        let own = &mut st.tasks[task & SLOT_MASK].deadline;
        *own = Some(own.map_or(limit, |o| if o.0 <= limit.0 { o } else { limit }));
        STOP_NOW.fetch_add(1, Ordering::Relaxed);
    }

    /// What ends a wait of task `me` before its time: whether a cancel
    /// does, and when its time is up, if it has a limit. Nothing does
    /// while it cleans up.
    pub(super) fn stoppable(&self, me: TaskId) -> (bool, Option<Instant>) {
        let st = self.lock_of(me);
        match st.task(me) {
            Some(t) if t.cleaning => (false, None),
            t => (true, t.and_then(|t| t.deadline).map(|(at, _)| at)),
        }
    }

    /// Whether task `me`'s time is up: then it is cancelled, and stopped
    /// for its time (`timed_out`).
    pub(super) fn out_of_time(&self, me: TaskId) -> bool {
        let mut st = self.lock_of(me);
        let up = st
            .task(me)
            .filter(|t| !t.cleaning)
            .and_then(|t| t.deadline)
            .is_some_and(|(at, _)| Instant::now() >= at);
        if up {
            let t = &mut st.tasks[me & SLOT_MASK];
            (t.cancelled, t.stop_now, t.timed_out) = (true, true, true);
        }
        up
    }

    /// Task `me`, which starts now, had its time `ms` run out before: it is
    /// stopped for it again.
    pub fn out_of_time_at(&self, me: TaskId, ms: i64) {
        let t = &mut self.lock_of(me).tasks[me & SLOT_MASK];
        t.deadline = Some((Instant::now(), ms));
        (t.cancelled, t.stop_now, t.timed_out) = (true, true, true);
    }

    /// The time limit task `task` stopped at, in milliseconds, if its time
    /// ran out: `.wait()` on it fails with `timed out after … ms`.
    pub fn timed_out(&self, task: TaskId) -> Option<i64> {
        let st = self.lock_of(task);
        let t = st.tasks.get(task & SLOT_MASK)?;
        (t.timed_out && t.generation == super::generation(task)).then_some(t.deadline?.1)
    }

    /// Task `me` was stopped and runs some of its `drop`s now (`true`), or
    /// has run them and goes on ending (`false`) (spec 9.6): no cancel or
    /// time limit stops them, and afterwards it counts as stopped again,
    /// so the tasks it spawned are stopped as it was (`cancel_with`).
    pub fn cleaning_up(&self, me: TaskId, now: bool) {
        let mut st = self.lock_of(me);
        if st.task(me).is_some() {
            st.tasks[me & SLOT_MASK].cleaning = now;
        }
    }

    /// Cancels `task`, a task that `me` spawned and that ends with it: as
    /// `me` was (spec 9.6), so `task.cancel()` stops its tasks at once too.
    pub fn cancel_with(&self, me: TaskId, task: TaskId) {
        if self.must_stop(me) {
            self.cancel_now(task);
        } else {
            self.cancel(task);
        }
    }
}
