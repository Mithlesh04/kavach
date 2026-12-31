// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Choosing the next task a worker runs (`pick`): the tasks whose time
//! has come become ready, then the first ready one runs; with none, the
//! worker waits for a time, a socket, or another worker's wake-up. The
//! ready tasks are kept in the order they became ready (`push_ready`).

use super::{SLOT_MASK, Scheduler, Sleep, State, TaskId};
use std::cmp::Reverse;
use std::sync::MutexGuard;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

impl Scheduler {
    /// Whether every worker has nothing to run and nothing to wait for
    /// that could make a task ready: no timer, no socket. Takes each
    /// shard's lock in turn, never two at once: so no worker may leave
    /// its idling meanwhile, as one could wake a task of a shard already
    /// seen, and be idle again before its own is.
    fn all_quiet(&self) -> bool {
        let left = self.left_idle.load(Ordering::SeqCst);
        if self.asleep.load(Ordering::SeqCst) != self.shards.len() {
            return false;
        }
        let quiet = (0..self.shards.len()).all(|w| {
            let st = self.lock(w);
            let live = st.timers.iter().any(|Reverse((_, _, t, wait, _))| {
                st.task(*t).is_some_and(|t| t.waiting && t.wait == *wait)
            });
            st.ready.is_empty() && st.io_waiting == 0 && !live
        });
        quiet && self.left_idle.load(Ordering::SeqCst) == left
    }

    /// A worker is idle no more.
    fn leave_idle(&self) {
        self.asleep.fetch_sub(1, Ordering::SeqCst);
        self.left_idle.fetch_add(1, Ordering::SeqCst);
    }

    /// The next task `worker` runs: tasks whose time has come join the
    /// ready ones, and the one ready first runs. With none ready, waits
    /// for the earliest time. `None` when no task can ever run again.
    /// With several workers, another may make a task ready, so it waits
    /// for that instead (sockets are then watched by a thread of their
    /// own, `set_io_idle`).
    pub(super) fn pick<'s>(
        &'s self,
        mut st: MutexGuard<'s, State>,
        worker: usize,
    ) -> (MutexGuard<'s, State>, Option<TaskId>) {
        loop {
            let many = self.shards.len() > 1;
            if st.io_waiting > 0 && st.ready.is_empty() && !many {
                // Sockets ready now, without waiting.
                (st, _) = self.io_idle(st, Some(Duration::ZERO));
            }
            let now = Instant::now();
            while let Some(&Reverse((rank, _, t, wait, at))) = st.timers.peek() {
                if at > now && !self.stopping() {
                    break;
                }
                st.timers.pop();
                // A shard's timers are its own tasks'. A sleeper became
                // ready at its time, however late this looks, so it runs
                // before the tasks that became ready after it (spec 9.7).
                wake(&mut st, t, wait, Some((at, rank)));
            }
            if let Some(t) = st.ready.pop_front() {
                return (st, Some(t));
            }
            // Timers for waits that already ended don't count.
            let live = |s: &State, t: TaskId, wait: u64| {
                s.task(t).is_some_and(|t| t.waiting && t.wait == wait)
            };
            while let Some(&Reverse((_, _, t, wait, _))) = st.timers.peek() {
                if live(&st, t, wait) {
                    break;
                }
                st.timers.pop();
            }
            let next = st.timers.peek().map(|&Reverse((.., at))| at);
            let turn = &self.shards[worker].turn;
            if many && !self.stopping() {
                // Another worker, or a socket, may make a task ready: the
                // worker sleeps on its own queue once it has one, and says
                // how, so a wake-up knows how to reach it.
                let left = next.map(|at| at.saturating_duration_since(now));
                if self.deadlocked.load(Ordering::Acquire) {
                    return (st, None);
                }
                let asleep = self.asleep.fetch_add(1, Ordering::SeqCst) + 1;
                if asleep == self.shards.len() && next.is_none() && st.io_waiting == 0 {
                    // The last worker to have nothing to do: if no task is
                    // ready, waits for a time or for a socket anywhere,
                    // every task waits for another one.
                    drop(st);
                    let quiet = self.all_quiet();
                    st = self.lock(worker);
                    if quiet && st.ready.is_empty() {
                        self.leave_idle();
                        self.deadlocked.store(true, Ordering::Release);
                        drop(st);
                        self.wake_everyone();
                        st = self.lock(worker);
                        return (st, None);
                    }
                    if !st.ready.is_empty() {
                        // A task became ready while the lock was let go: its
                        // waker found this worker awake, so sent no signal.
                        self.leave_idle();
                        continue;
                    }
                }
                if super::io::has_queue() {
                    st.sleeping = Sleep::OnQueue;
                    (st, _) = self.io_idle(st, left);
                } else {
                    st.sleeping = Sleep::OnTurn;
                    st = match left {
                        Some(d) => turn
                            .wait_timeout(st, d)
                            .map(|r| r.0)
                            .unwrap_or_else(|e| e.into_inner().0),
                        None => turn.wait(st).unwrap_or_else(|e| e.into_inner()),
                    };
                }
                st.sleeping = Sleep::Awake;
                self.leave_idle();
                continue;
            }
            if st.io_waiting > 0 && !self.stopping() {
                // Wait for a socket, or the next time, on the queue.
                let left = next.map(|at| at.saturating_duration_since(now));
                let (back, polled) = self.io_idle(st, left);
                st = back;
                if !polled {
                    // No queue: the waker comes from another thread
                    // (`wake_wait`), through the condition variable.
                    st = match left {
                        Some(d) => turn
                            .wait_timeout(st, d)
                            .map(|r| r.0)
                            .unwrap_or_else(|e| e.into_inner().0),
                        None => turn.wait(st).unwrap_or_else(|e| e.into_inner()),
                    };
                }
                continue;
            }
            let Some(at) = next else {
                if self.stopping() && wake_all(&mut st) {
                    continue;
                }
                return (st, None);
            };
            // Only this thread runs, so sleeping here holds up no one.
            st = turn
                .wait_timeout(st, at.saturating_duration_since(now))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }
}

/// The program is ending, and nothing is ready: the tasks that still wait,
/// for a file call, a socket or another task, all become ready, to see
/// that it ends (`Stop::Stopped`). What they wait for may come only after
/// the main task has ended, when no one is left to hand them a turn. The
/// main task is last: what the others still print counts. `false` when
/// none waits.
fn wake_all(st: &mut State) -> bool {
    let all: Vec<_> = (st.tasks.iter().enumerate().rev())
        .filter(|(_, t)| t.waiting)
        .map(|(slot, t)| (super::id(slot, st.worker, t.generation), t.wait))
        .collect();
    for &(t, wait) in &all {
        wake(st, t, wait, None);
    }
    !all.is_empty()
}

/// Task `t` became ready at `at`: it joins the ready tasks in the order
/// of when they became ready, which for a sleep is its `rank`, after any
/// that became ready at the same time (spec 9.7). Most become ready now,
/// so the search starts at the back.
pub(super) fn push_ready(st: &mut State, t: TaskId, at: Instant, rank: Instant) {
    let task = &mut st.tasks[t & SLOT_MASK];
    (task.ready_at, task.rank) = (Some(at), Some(rank));
    let tasks = &st.tasks;
    let place = (st.ready.iter())
        .rposition(|&o| tasks[o & SLOT_MASK].rank.is_none_or(|r| r <= rank))
        .map_or(0, |i| i + 1);
    st.ready.insert(place, t);
}

/// Wait `wait` of task `t` is over: `t` becomes ready, if it is still in
/// that wait (and `t` still names its slot); at `timer`, the time its
/// wait ended, when that is what ended it, or else now. When it became
/// ready, gives its worker and how that sleeps, for `Scheduler::woke`.
pub(super) fn wake(
    st: &mut State,
    t: TaskId,
    wait: u64,
    timer: Option<(Instant, Instant)>,
) -> Option<(usize, Sleep)> {
    st.task(t)?;
    let task = &mut st.tasks[t & SLOT_MASK];
    if task.waiting && task.wait == wait {
        task.waiting = false;
        task.timer_fired = timer.is_some();
        let (at, rank) = timer.unwrap_or_else(|| {
            let now = Instant::now();
            (now, now)
        });
        task.lag = at.saturating_duration_since(rank);
        push_ready(st, t, at, rank);
        return Some((st.worker, std::mem::take(&mut st.sleeping)));
    }
    None
}
