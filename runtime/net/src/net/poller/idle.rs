// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Waiting on a worker's queue: a thread with nothing to run looks at
//! it for a moment, then sleeps on it, and wakes the tasks its events
//! are for; and ending such a wait early.

use super::{Entry, Poller, Seen, Waker, Want, poller_of, poller_on, sockets};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How long a thread with nothing to run keeps looking at its queue
/// before it sleeps on it. Measured on 100 clients and on a mostly idle
/// server (`docs/architecture/tasks-on-all-cores.md`): longer gains little
/// and costs an idle server's CPU.
#[cfg(not(windows))]
const LOOK: Duration = Duration::from_micros(100);

/// None on Windows: a completion wakes the thread sleeping on its port
/// about as soon as a look would have found it, so a look only costs CPU
/// there. An HTTP client sending each request when the last answer came
/// took 72–76 µs of the server's CPU a request with the look, 30–34
/// without, for 5% fewer requests a second; tasks talking to each other
/// in one program (`benchmarks/net`) took the same time either way
/// (`docs/architecture/tasks-on-all-cores.md`).
#[cfg(windows)]
const LOOK: Duration = Duration::ZERO;

/// A look that keeps finding nothing costs CPU and saves nothing: replies
/// come later than it lasts. After this many in a row, the worker sleeps
/// at once, and looks again only at every `LOOK_AGAIN`th sleep.
pub(super) const LOOK_MISSES: u32 = 8;
pub(super) const LOOK_AGAIN: u32 = 16;

/// Whether looking has found anything lately.
#[derive(Default)]
pub(super) struct Looks {
    misses: u32,
    sleeps: u32,
}

impl Looks {
    /// This sleep starts with a look.
    pub(super) fn now(&mut self) -> bool {
        self.sleeps = self.sleeps.wrapping_add(1);
        self.misses < LOOK_MISSES || self.sleeps.is_multiple_of(LOOK_AGAIN)
    }

    pub(super) fn found(&mut self, found: bool) {
        self.misses = if found {
            0
        } else {
            self.misses.saturating_add(1)
        };
    }
}

/// Waits up to `timeout` (`None`: as long as it takes) for sockets of
/// this thread's worker to be ready, counts their events and wakes their
/// tasks.
pub fn idle(timeout: Option<Duration>) {
    idle_on(kavach_runtime_core::tasks::this_worker(), timeout);
}

/// `idle` on worker `w`'s queue.
pub(super) fn idle_on(w: usize, timeout: Option<Duration>) {
    idle_unless(w, timeout, None);
}

/// `idle_on`, which doesn't wait once `done` is set. It is checked when
/// the queue is this thread's: another thread may have waited on it
/// meanwhile, and taken the event this one waits for.
pub(super) fn idle_unless(w: usize, timeout: Option<Duration>, done: Option<&AtomicBool>) {
    let Some(p) = poller_on(w) else {
        return;
    };
    // Wakers run after the locks are let go: waking takes the
    // scheduler's lock, and a task registering holds that first.
    let mut woken: Vec<Waker> = Vec::new();
    {
        let mut queue = p.queue.lock().unwrap_or_else(|e| e.into_inner());
        if done.is_some_and(|d| d.load(Ordering::Acquire)) {
            return;
        }
        let (queue, seen, looks) = &mut *queue;
        // A reply often comes within the look, and going to sleep and
        // waking cost more than the look does.
        let look = match timeout {
            Some(t) if t.is_zero() => Duration::ZERO,
            _ if looks.now() => timeout.map_or(LOOK, |t| t.min(LOOK)),
            _ => Duration::ZERO,
        };
        let mut found = false;
        if !look.is_zero() {
            let until = Instant::now() + look;
            loop {
                if queue.wait(Some(Duration::ZERO), seen).is_err() {
                    return;
                }
                // Only an event a task waits for ends the look: a socket
                // that waits to read may also say it is writable, which
                // wakes no one.
                found = take_events(p, seen, &mut woken);
                if found || Instant::now() >= until {
                    break;
                }
                std::hint::spin_loop();
            }
            looks.found(found);
        }
        if !found {
            let left = timeout.map(|t| t.saturating_sub(look));
            if queue.wait(left, seen).is_err() {
                return;
            }
            take_events(p, seen, &mut woken);
        }
    }
    for wake in woken {
        wake();
    }
}

/// Counts what the queue `seen` on its sockets, and adds the wakers of
/// the tasks they are for to `woken`. Whether any woke a task, or ended
/// the wait for another thread (`interrupt`).
pub(super) fn take_events(p: &Poller, seen: &[Seen], woken: &mut Vec<Waker>) -> bool {
    take_events_via(p, seen, woken, poller_of)
}

/// `take_events`, where `of` gives the poller a socket's number is on.
/// On Windows a socket's completions come on the port it joined at its
/// first read or write (decision 0159 point 10), and its number may be
/// on another worker's queue by then (`move_here`): an event for a socket
/// not on this queue counts on the queue its number is on, and wakes its
/// task across threads. Never so with epoll and kqueue,
/// where a socket that moves is taken off its first queue.
pub(super) fn take_events_via<'q>(
    p: &Poller,
    seen: &[Seen],
    woken: &mut Vec<Waker>,
    of: impl Fn(usize) -> Option<&'q Poller>,
) -> bool {
    if seen.is_empty() {
        return false;
    }
    let before = woken.len();
    let mut interrupted = false;
    let mut elsewhere = Vec::new();
    {
        let mut all = sockets(p);
        for e in seen {
            interrupted |= e.n == 0;
            match of(e.n) {
                Some(q) if !all.contains_key(&e.n) && e.n != 0 && !std::ptr::eq(q, p) => {
                    elsewhere.push((q, e));
                }
                _ => count(&mut all, e, woken),
            }
        }
    }
    // After this queue's sockets are let go: one lock at a time.
    for (q, e) in elsewhere {
        count(&mut sockets(q), e, woken);
    }
    interrupted || woken.len() > before
}

/// Counts event `e` on its socket in `all`, and adds the wakers of the
/// tasks waiting for it to `woken`; those waiting for something else
/// wait on (a write's task, when the event is a read).
pub(super) fn count(all: &mut HashMap<usize, Entry>, e: &Seen, woken: &mut Vec<Waker>) {
    let Some(entry) = all.get_mut(&e.n) else {
        return;
    };
    entry.events += 1;
    entry.reads += u64::from(e.read);
    entry.writes += u64::from(e.write);
    entry.closed |= e.closed;
    let mut i = 0;
    while i < entry.waiters.len() {
        let wanted = match entry.waiters[i].1 {
            Want::Read => e.read,
            Want::Write => e.write,
            Want::Any => true,
        };
        if wanted {
            woken.push(entry.waiters.remove(i).0);
        } else {
            i += 1;
        }
    }
}

/// Ends a wait on the queue now, so its thread looks again: an event
/// came from another thread. With several workers, the scheduler ends
/// the wait of the worker it wakes (`interrupt_on`).
pub fn interrupt() {
    if !kavach_runtime_core::tasks::many_workers() {
        interrupt_on(0);
    }
}

/// Ends a wait on worker `w`'s queue now.
pub(super) fn interrupt_on(w: usize) {
    if let Some(p) = poller_on(w) {
        p.registry.interrupt();
    }
}
