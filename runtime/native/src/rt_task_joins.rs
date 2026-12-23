// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The tasks of a function that spawns (spec 9.2): its mark in this
//! task's list of spawned tasks, letting go of the ones that ended while
//! it runs, and the join when it returns, which cancels and waits for
//! the rest. A `Task` it hands out holds its flag, set as it returns, so
//! `.wait()` on it fails with `the task was cancelled` (9.6).

use crate::heap::release;
use crate::rt_tasks::{MARKS, ME, SPAWNED, resumed, sched, task_of};
use std::sync::Arc;

/// A function running on this task that spawns tasks (`TaskMark`): where
/// its share of `SPAWNED` starts, and the flag its tasks hold, set when
/// it returns (`TaskObj::returned`), made at its first spawn.
pub(crate) type Mark = (usize, Option<Arc<std::sync::atomic::AtomicBool>>);

/// The flag of the function running now that spawns (`Mark`), made at
/// its first spawn; none outside such a function.
pub(crate) fn owner_flag() -> Option<Arc<std::sync::atomic::AtomicBool>> {
    MARKS.with(|m| {
        let mut m = m.borrow_mut();
        let (_, owner) = m.last_mut()?;
        Some(Arc::clone(owner.get_or_insert_with(Default::default)))
    })
}

/// A loop that never returns (a server's) would keep every task it
/// spawned until its function returns. As the running function's share of
/// `SPAWNED` doubles, its finished tasks are let go of: the join would
/// skip them anyway, and a handle the program holds keeps the result.
pub(crate) fn let_go_of_finished() {
    let from = MARKS.with(|m| m.borrow().last().map_or(0, |(at, _)| *at));
    SPAWNED.with(|s| {
        let mut s = s.borrow_mut();
        let mine = s.len().saturating_sub(from);
        if mine < 64 || !mine.is_power_of_two() {
            return;
        }
        let sched = sched();
        let kept: Vec<i64> = s
            .drain(from..)
            .filter(|&task| {
                let done = sched.is_done(task_of(task).0);
                if done {
                    release(task);
                }
                !done
            })
            .collect();
        s.extend(kept);
    });
}

/// The tasks this task spawned after the first `mark`: those still
/// running are cancelled, then each is waited for, in order, and let go
/// of (spec 9.2).
/// Waits for the tasks spawned since `mark`; a function's end cancels them
/// first (9.2), an arena's end (`cancel` false) lets them finish (6.3),
/// until this task is itself cancelled (9.6).
pub(crate) fn join(mark: usize, cancel: bool, line: i32) {
    let tasks = SPAWNED.with(|s| {
        let mut s = s.borrow_mut();
        let from = mark.min(s.len());
        s.split_off(from)
    });
    join_all(tasks, cancel, line);
}

/// Waits for `tasks`, the runtime's own objects around them (owned), in
/// order: cancelled first when `cancel`, or as soon as this task is. A
/// function's join, and a `Tasks` dropping (`rt_task_owners.rs`).
pub(crate) fn join_all(tasks: Vec<i64>, mut cancel: bool, line: i32) {
    let s = sched();
    // A task cancelled with `cancel()` stops its tasks at once too.
    let cancel_all = || {
        for &task in &tasks {
            s.cancel_with(ME.get(), task_of(task).0);
        }
    };
    if cancel {
        cancel_all();
    }
    for &task in &tasks {
        let (id, _) = task_of(task);
        if !cancel && !resumed(s.wait_for(ME.get(), id), None, line) {
            cancel_all();
            cancel = true;
        }
        if cancel {
            resumed(s.join(ME.get(), id), None, line);
        }
    }
    tasks.into_iter().for_each(release);
}
