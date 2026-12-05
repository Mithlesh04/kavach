// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Waiting for a `Shared` value's lock, and `update`s that would wait for
//! each other (spec 6.2, decision 0153). Task 1 inside `a.update`
//! reaches for `b` while task 2 inside `b.update` reaches for `a`: each
//! has read its own value, so neither can let go without losing an
//! update. The task whose wait would close the circle panics, which lets
//! go of its locks (`let_go_after_panic`), and the other goes on.
//!
//! Only a task that already holds a lock can be part of a circle, so
//! only its waits are noted, in `WAITING`: what each waiting task waits
//! for. Noting a wait and following the chain happen under one lock, so
//! of two tasks that close a circle, the second to note its wait always
//! sees the first's.

use super::SharedCell;
use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, OnceLock};

/// Each waiting task that holds a lock (its number plus one, as
/// `SharedCell::owner` holds it), and the cell whose lock it waits for.
pub(super) static WAITING: Mutex<Vec<(usize, Arc<SharedCell>)>> = Mutex::new(Vec::new());

/// What the task that would close the circle panics with.
const CROSSED: &str = "these `update`s wait for each other: another task's `update` holds this \
     `Shared`, and waits for one this task holds (spec 6.2)";

/// How a task panics: `rt::panic_with`.
type Panic = fn(&str, i32) -> !;

/// How a wait to show a value panics, set by the first `update` (`arm`):
/// only a task inside an `update` can close a circle, and a program that
/// only prints doesn't link the panic's code (decision 0024).
static PANIC: OnceLock<Panic> = OnceLock::new();

thread_local! {
    /// The line of the `print`, text template or `json.of` showing values
    /// on this thread now (`shown_at`), or 0: where a wait to show a
    /// `Shared` that would close a circle panics.
    static SHOWN_AT: Cell<i32> = const { Cell::new(0) };
}

/// An `update` is about to take a lock: a wait to show a value may panic.
pub(super) fn arm() {
    PANIC.get_or_init(|| crate::rt::panic_with as Panic);
}

/// Runs `f`, which shows values, for the `print`, template or JSON writer
/// at `line`.
pub(crate) fn shown_at<R>(line: i32, f: impl FnOnce() -> R) -> R {
    let was = SHOWN_AT.replace(line);
    let r = f();
    SHOWN_AT.set(was);
    r
}

/// Takes `cell`'s lock for task `me` (its number plus one), which another
/// task holds now: waits twice as long after each try, so many cores
/// wanting one value don't all hammer it at once. Panics at `line` if
/// this task holds a lock the holder waits for, through any chain.
pub(super) fn wait_for(cell: &Arc<SharedCell>, me: usize, line: i32) {
    wait(cell, me, line, Some(crate::rt::panic_with));
}

/// Takes `cell`'s lock to show its value, as `wait_for` does: a wait that
/// would close a circle panics at the line `shown_at` gave.
pub(super) fn wait_to_show(cell: &Arc<SharedCell>, me: usize) {
    wait(cell, me, SHOWN_AT.get(), PANIC.get().copied());
}

fn wait(cell: &Arc<SharedCell>, me: usize, line: i32, panic: Option<Panic>) {
    let noted = kavach_runtime_core::tasks::holding();
    if noted
        && closes_a_circle(cell, me)
        && let Some(panic) = panic
    {
        panic(CROSSED, line);
    }
    spin(cell, me);
    if noted {
        waiting().retain(|(t, _)| *t != me);
    }
}

/// Waits for `cell`'s lock and takes it for task `me`: twice as long
/// after each try, so many cores wanting one value don't all hammer it.
fn spin(cell: &SharedCell, me: usize) {
    let mut backoff = 1u32;
    while cell
        .owner
        .compare_exchange_weak(0, me, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        while cell.owner.load(Ordering::Relaxed) != 0 {
            if backoff < 1 << 10 {
                for _ in 0..backoff {
                    std::hint::spin_loop();
                }
                backoff *= 2;
            } else {
                std::thread::yield_now();
            }
        }
    }
}

fn waiting() -> std::sync::MutexGuard<'static, Vec<(usize, Arc<SharedCell>)>> {
    WAITING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether task `me` waiting for `cell` would close a circle of waits:
/// `cell`'s owner waits for a cell whose owner waits … for one `me`
/// holds. If not, notes that `me` waits for `cell`. A wait noted but
/// already over (its task took the lock and is about to take its note
/// back) leads to its own task, never to `me`, so it can't make a
/// circle that isn't there.
fn closes_a_circle(cell: &Arc<SharedCell>, me: usize) -> bool {
    let mut waiting = waiting();
    let mut at = Arc::clone(cell);
    for _ in 0..=waiting.len() {
        let owner = at.owner.load(Ordering::Acquire);
        if owner == me {
            return true;
        }
        match waiting.iter().find(|(t, _)| *t == owner) {
            Some((_, next)) => at = Arc::clone(next),
            None => break,
        }
    }
    waiting.push((me, Arc::clone(cell)));
    false
}
