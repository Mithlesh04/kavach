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
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

/// Each waiting task that holds a lock (its number plus one, as
/// `SharedCell::owner` holds it), and the cell whose lock it waits for.
static WAITING: Mutex<Vec<(usize, Arc<SharedCell>)>> = Mutex::new(Vec::new());

/// What the task that would close the circle panics with.
const CROSSED: &str = "these `update`s wait for each other: another task's `update` holds this \
     `Shared`, and waits for one this task holds (spec 6.2)";

/// Takes `cell`'s lock for task `me` (its number plus one), which another
/// task holds now: waits twice as long after each try, so many cores
/// wanting one value don't all hammer it at once. Panics at `line` if
/// this task holds a lock the holder waits for, through any chain.
pub(super) fn wait_for(cell: &Arc<SharedCell>, me: usize, line: i32) {
    let noted = kavach_runtime_core::tasks::holding();
    if noted && closes_a_circle(cell, me) {
        crate::rt::panic_with(CROSSED, line);
    }
    spin(cell, me);
    if noted {
        waiting().retain(|(t, _)| *t != me);
    }
}

/// Waits for `cell`'s lock and takes it for task `me`: twice as long
/// after each try, so many cores wanting one value don't all hammer it.
pub(super) fn spin(cell: &SharedCell, me: usize) {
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
