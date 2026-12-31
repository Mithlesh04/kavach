// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Waiting in native code (spec 9): for a time, for something outside the
//! program (a socket), or to be unparked (a channel), while other tasks
//! run; and what a wait that ended early means for the task (`resumed`).
//! Waits inside `Shared.update` are refused (spec 6.2).

use crate::rt::panic_with;
use crate::rt_tasks::{CANCELLING, LIMIT, Limit, ME, SCHED, sched, turn};
use kavach_kir::Shape;
use kavach_runtime_core::tasks::{Stop, TaskId};
use std::sync::Arc;
use std::time::Instant;

/// `time.sleep_ms` and the rounds of `time.every_ms`: other tasks run
/// meanwhile. Without tasks, the thread just sleeps.
pub fn sleep_until(at: Instant, line: i32) {
    sleep_from(None, at, line);
}

/// `sleep_until`, for a sleep of a length: it was asked for at `from`.
pub fn sleep_from(from: Option<Instant>, at: Instant, line: i32) {
    turn();
    match SCHED.get() {
        Some(s) => {
            resumed(s.sleep_from(ME.get(), from, at), None, line);
        }
        None => {
            refuse_if_held(line);
            std::thread::sleep(at.saturating_duration_since(Instant::now()));
        }
    }
}

/// Panics when this task waits inside `Shared.update` (spec 6.2), for
/// waits that don't go through the scheduler, which refuses its own.
pub fn refuse_if_held(line: i32) {
    if kavach_runtime_core::tasks::holding() {
        panic_with(kavach_runtime_core::tasks::HELD, line);
    }
}

/// Waits for something outside the program (a socket, decision 0046)
/// while other tasks run: `register` gets the waker, which whoever sees
/// it happen calls, and gives `false` when there is no need to wait (it
/// happened already). Gives up at `at`, and the caller looks again.
/// `false` without tasks: then the caller waits alone.
pub fn wait_outside(
    at: Option<Instant>,
    line: i32,
    register: impl FnOnce(Box<dyn FnOnce() + Send>) -> bool,
) -> bool {
    turn();
    let Some(s) = SCHED.get() else {
        return false;
    };
    let (me, sched) = (ME.get(), Arc::clone(s));
    let wait = s.next_wait(me);
    if register(Box::new(move || sched.wake_wait(me, wait))) {
        resumed(s.wait_io(me, at), None, line);
    }
    true
}

/// A call that may block, such as a file's (spec 9.7): on the runtime's
/// pool, while the other tasks take their turns. Without tasks, here.
pub fn off_worker<T: Send + 'static>(line: i32, call: impl FnOnce() -> T + Send + 'static) -> T {
    turn();
    let Some(s) = SCHED.get() else {
        return call();
    };
    let mut out = None;
    let waited = s.off_worker(ME.get(), call).map(|v| out = Some(v));
    resumed(waited, None, line);
    match out {
        Some(v) => v,
        None => panic_with("a file call ended without its result", line),
    }
}

/// A cancel that came while this task didn't wait counts now: its next
/// `cancelling()` is true (spec 9.6).
pub fn note_cancel() {
    if let Some(s) = SCHED.get()
        && s.is_cancelled(ME.get())
    {
        CANCELLING.set(true);
    }
}

/// Whether this task is being cancelled (its last wait ended for that).
pub fn cancelling() -> bool {
    CANCELLING.get()
}

/// The running task.
pub fn me() -> TaskId {
    ME.get()
}

/// Waits until another task calls `unpark` for this one (a channel);
/// `false` when this task is cancelled instead.
pub(crate) fn park(limit: Limit, line: i32) -> bool {
    let waited = match limit {
        Some((at, _)) => sched().park_until(ME.get(), at),
        None => sched().park(ME.get()),
    };
    resumed(waited, limit, line)
}

/// Waits (letting other tasks run) until task `id` has ended; `false`
/// when this task is cancelled instead.
pub(crate) fn wait(id: TaskId, limit: Limit, line: i32) -> bool {
    let me = ME.get();
    let waited = match limit {
        Some((at, _)) => sched().wait_for_until(me, id, at),
        None => sched().wait_for(me, id),
    };
    resumed(waited, limit, line)
}

/// The parked task `task` becomes ready.
pub(crate) fn unpark(task: TaskId) {
    sched().unpark(task);
}

thread_local! {
    /// Whether this task's last wait ended at its time limit.
    static TIMED_OUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `wait` for at most `ms` milliseconds (spec 9.6); `None`, with the error
/// set, when the limit passed before a crash (`Journaled`). In a durable
/// handler that has started a task, whether it passed goes to the journal:
/// a run after a crash must not find it otherwise.
pub(crate) fn limited<R>(ms: i64, line: i32, wait: impl FnOnce(Limit) -> R) -> Option<R> {
    let journaled = crate::rt_std::JOURNALED.get();
    let here = journaled.and_then(|j| Some((j, (j.waits)()?)));
    let limit = crate::rt_tasks::limit(ms, line);
    let Some((j, (at, was))) = here else {
        return Some(wait(limit));
    };
    match was {
        Some(Some(ms)) => {
            set_timed_out(ms);
            return None;
        }
        Some(None) => return Some(wait(None)),
        None => {}
    }
    TIMED_OUT.set(false);
    let result = wait(limit);
    let passed = TIMED_OUT.replace(false);
    if !CANCELLING.get() {
        (j.waited)(&at, passed.then_some(ms.max(0)), line);
    }
    Some(result)
}

fn set_timed_out(ms: i64) {
    let text = crate::heap::first_of(&Shape::Str);
    let message = kavach_runtime_core::tasks::timed_out(ms);
    crate::rt_errors::set_error(crate::shapes::new_text(&message, text));
}

/// Back from waiting: this thread's turn has come. `false` when the
/// wait ended without what it waited for: this task is cancelled (then
/// it is on its way out), or the time `limit` passed (then the wait's
/// error is set).
pub(crate) fn resumed(waited: Result<(), Stop>, limit: Limit, line: i32) -> bool {
    crate::rt::kv_stack_limit.store(LIMIT.get(), std::sync::atomic::Ordering::Relaxed);
    TIMED_OUT.set(matches!((&waited, limit), (Err(Stop::TimedOut), Some(_))));
    match (waited, limit) {
        (Ok(()), _) => true,
        (Err(Stop::Cancelled), _) => {
            CANCELLING.set(true);
            false
        }
        (Err(Stop::Held), _) => panic_with(kavach_runtime_core::tasks::HELD, line),
        (Err(Stop::TimedOut), Some((_, ms))) => {
            set_timed_out(ms);
            false
        }
        (Err(_), _) => panic_with("every task is waiting for another one (a deadlock)", line),
    }
}
