// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls that may block, such as a file's (spec 9.7): they run on a small
//! pool of threads while their task waits, so the other tasks of its
//! worker take their turns meanwhile.
//!
//! The task first lets the tasks that are ready take their turns, however
//! quick the call, so the order of turns doesn't hang on how fast the
//! disk is. Then it waits for the call as for a socket (`wait_io`): the
//! pool's thread wakes it.
//!
//! Waking a sleeping thread costs more than a small read, and a call
//! makes two wake-ups: the pool's thread, then the task's. So where more
//! than one core runs the program, a pool thread spins a moment for the
//! next call before it sleeps, and a task with nothing else to run spins a
//! moment for its call's result (`turns.rs`).

use super::{Scheduler, Stop, TaskId};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

/// Threads in the pool at most: a few calls at once keep a disk busy.
const THREADS: usize = 4;

type Job = Box<dyn FnOnce() + Send>;

/// The calls waiting for a thread, how many threads wait for a call (and
/// of those, how many sleep), and how many there are.
#[derive(Default)]
struct Jobs {
    queue: VecDeque<Job>,
    idle: usize,
    asleep: usize,
    threads: usize,
}

struct Pool {
    jobs: Mutex<Jobs>,
    more: Condvar,
    /// The queue's length, for a thread spinning without the lock.
    queued: AtomicUsize,
    /// Whether a thread spins for the next call: one at most.
    spinning: AtomicBool,
}

static POOL: OnceLock<Pool> = OnceLock::new();

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Hands `job` to the pool, starting a thread for it when none waits and
/// there is room. When no thread can start at all, runs it here.
fn submit(job: Job) {
    let pool = POOL.get_or_init(|| Pool {
        jobs: Mutex::new(Jobs::default()),
        more: Condvar::new(),
        queued: AtomicUsize::new(0),
        spinning: AtomicBool::new(false),
    });
    let mut jobs = lock(&pool.jobs);
    jobs.queue.push_back(job);
    pool.queued.store(jobs.queue.len(), Ordering::Release);
    if jobs.idle == 0 && jobs.threads < THREADS {
        let started = std::thread::Builder::new()
            .name("kavach-files".into())
            .spawn(|| serve(pool));
        if started.is_ok() {
            jobs.threads += 1;
        } else if jobs.threads == 0 {
            let job = jobs.queue.pop_back();
            pool.queued.store(jobs.queue.len(), Ordering::Release);
            drop(jobs);
            if let Some(job) = job {
                job();
            }
            return;
        }
    }
    // A spinning thread sees the call without a signal.
    if jobs.asleep > 0 {
        pool.more.notify_one();
    }
}

/// A pool thread: runs calls as they come, for as long as the program.
fn serve(pool: &'static Pool) {
    let mut jobs = lock(&pool.jobs);
    loop {
        if let Some(job) = jobs.queue.pop_front() {
            pool.queued.store(jobs.queue.len(), Ordering::Release);
            drop(jobs);
            job();
            jobs = lock(&pool.jobs);
            continue;
        }
        jobs.idle += 1;
        if !pool.spinning.swap(true, Ordering::AcqRel) {
            drop(jobs);
            super::turns::spin_alone(|| pool.queued.load(Ordering::Acquire) > 0);
            pool.spinning.store(false, Ordering::Release);
            jobs = lock(&pool.jobs);
        }
        if jobs.queue.is_empty() {
            jobs.asleep += 1;
            jobs = pool.more.wait(jobs).unwrap_or_else(|e| e.into_inner());
            jobs.asleep -= 1;
        }
        jobs.idle -= 1;
    }
}

/// A call's result, once the pool has it, and the wait its task is in
/// for it, once it waits; `done` once the result is there, for a task
/// spinning without the lock.
struct Slot<T> {
    value: Mutex<(Option<T>, Option<u64>)>,
    done: AtomicBool,
}

impl Scheduler {
    /// Runs `call` on the pool while task `me` waits for it: the tasks
    /// ready now take their turns first, then any that become ready while
    /// the call runs. A cancel doesn't end this wait: the call finishes,
    /// and the cancel counts at the task's next wait (spec 9.6). Inside
    /// `Shared.update`, where a task never waits (spec 6.2), the call runs
    /// here.
    pub fn off_worker<T: Send + 'static>(
        self: &Arc<Self>,
        me: TaskId,
        call: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Stop> {
        if super::HOLDING.get() > 0 {
            return Ok(call());
        }
        let slot = Arc::new(Slot {
            value: Mutex::new((None, None)),
            done: AtomicBool::new(false),
        });
        let (sched, theirs) = (Arc::clone(self), Arc::clone(&slot));
        submit(Box::new(move || {
            let value = call();
            let waiting = {
                let mut s = lock(&theirs.value);
                s.0 = Some(value);
                theirs.done.store(true, Ordering::Release);
                s.1
            };
            if let Some(wait) = waiting {
                sched.wake_from_thread(me, wait);
            }
        }));
        // The tasks ready now go first: a wait until now.
        match self.wait(me, None, Some(Instant::now()), false) {
            Ok(()) | Err(Stop::TimedOut) => {}
            Err(stop) => return Err(stop),
        }
        // With no other task ready, the result may come before a sleep
        // would end.
        if self.lock_of(me).ready.is_empty() {
            self.spin_until(|| slot.done.load(Ordering::Acquire));
        }
        loop {
            {
                let mut s = lock(&slot.value);
                if let Some(value) = s.0.take() {
                    return Ok(value);
                }
                s.1 = Some(self.next_wait(me));
            }
            self.lock_of(me).io_waiting += 1;
            let waited = self.wait(me, None, None, false);
            self.lock_of(me).io_waiting -= 1;
            waited?;
        }
    }
}
