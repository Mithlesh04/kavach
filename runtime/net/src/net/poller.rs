// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The I/O event loop (decision 0046): the system wakes the tasks
//! waiting for a socket. On Linux and macOS it is the readiness queue
//! (epoll, kqueue) through `mio` (`poller/readiness.rs`); on Windows,
//! a completion port of our own (decision 0159, `iocp/port.rs`), whose
//! finished reads and writes count as events the same way.
//!
//! There is no thread of its own. A thread with nothing else to do waits
//! on the queue: the scheduler's, when no task is ready but some wait for
//! a socket (`tasks::set_io_idle`), or a program's only thread while it
//! waits. It first looks at the queue for a moment (`LOOK`), while that
//! finds something. Its events wake the waiting tasks directly, so a
//! wake-up costs one switch between threads, as a blocking read does in C.
//!
//! With tasks on all cores (decision 0049), each worker has a queue of
//! its own, for the sockets its tasks made, and waits on it when it has
//! nothing to run. A socket's number says whose queue it is on.
//!
//! Each registered socket counts the events it has had. A task notes the
//! count before it tries an operation; when the operation would block,
//! it waits only if no event came since (`wait` gives `false` otherwise,
//! and the task tries again at once). So an event that arrives between
//! the try and the wait is never lost. Readiness is edge-triggered: an
//! event comes when a socket changes, which is why a task waits only
//! after an operation said it would block.

#[cfg(not(windows))]
mod readiness;
#[cfg(not(windows))]
use readiness as sys;

#[cfg(windows)]
use super::iocp::port as sys;

mod alone;
mod idle;
mod socket;

pub use alone::wait_alone;
pub use idle::{idle, interrupt};
pub use socket::{
    deregister, events, events_for, forget, is_here, move_here, move_to_own, no_read_since,
    register, register_as, wait, wait_for, write_ended,
};
pub use sys::Source;

use idle::{Looks, idle_on, interrupt_on};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// What wakes a waiting task: called once, by the thread that sees its
/// event.
pub type Waker = Box<dyn FnOnce() + Send>;

/// Something a task can wait for: a socket on the queue, or a connect
/// finishing on its helper thread (`connect.rs`).
pub trait Ready {
    /// How many events it has had: noted before each try.
    fn events(&self) -> u64;
    /// Calls `wake` at the next event after the count `seen`; `false`
    /// when one came already: then the caller tries again now.
    fn on_event(&self, seen: u64, wake: Waker) -> bool;
    fn waits(&self) -> Waits;
    /// `events`, counting only the events a wait for `want` cares about.
    fn events_for(&self, _want: Want) -> u64 {
        self.events()
    }
    /// `on_event` for the next event a wait for `want` cares about.
    fn on_event_for(&self, seen: u64, _want: Want, wake: Waker) -> bool {
        self.on_event(seen, wake)
    }
}

/// What a wait on a socket is for. A connected socket is writable nearly
/// always, and on Windows each look reports it so again: a read woken by
/// that would try and wait again without end, busy all the time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// To read (or accept): readable, closed or failed.
    Read,
    /// To write: writable, closed or failed.
    Write,
    /// Either, as a TLS stream's reads and writes may need both.
    Any,
}

/// How a waiting task learns of the event.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    /// It can't: the caller sleeps a little and tries again (QUIC).
    No,
    /// From the readiness queue, which a thread waiting alone polls.
    OnQueue,
    /// From another thread, which wakes it.
    OnThread,
}

/// What one look at the queue saw of one socket, numbered `n`: whether
/// it can be read (or was closed, or failed) and written. Number 0 is an
/// interrupt from another thread (`interrupt`); sockets count from 1.
pub(super) struct Seen {
    pub(super) n: usize,
    pub(super) read: bool,
    pub(super) write: bool,
    /// Whether the other side closed or the socket failed: a read may
    /// find the end even after one that found less than it could take.
    pub(super) closed: bool,
}

struct Poller {
    /// The queue, what its last look saw, and whether looks find things.
    queue: Mutex<(sys::Queue, Vec<Seen>, Looks)>,
    /// Registers sockets, and ends a wait on the queue early: for an
    /// event from another thread.
    registry: sys::Registry,
    next: AtomicUsize,
    sockets: Mutex<HashMap<usize, Entry>>,
}

#[derive(Default)]
struct Entry {
    /// How many events the socket has had: any, readable and writable.
    events: u64,
    reads: u64,
    writes: u64,
    /// Whether an event said it was closed or failed (`Seen::closed`).
    closed: bool,
    /// The tasks waiting, and for what: one task may read while another
    /// writes, and each must wake at its own event. A waiter whose task
    /// gave up (a timeout, a cancel) stays until an event takes it; its
    /// wake-up does nothing then.
    waiters: Vec<(Waker, Want)>,
}

/// The most waiters a socket keeps. Only tasks that gave up pile up, when
/// they wait again and again with no event between (`read().timeout(d)`
/// in a loop on a quiet connection): past this, the oldest is let go.
const MOST_WAITERS: usize = 16;

impl Entry {
    fn count(&self, want: Want) -> u64 {
        match want {
            Want::Read => self.reads,
            Want::Write => self.writes,
            Want::Any => self.events,
        }
    }

    /// Adds a task waiting for `want`, beside those waiting already.
    fn add_waiter(&mut self, wake: Waker, want: Want) {
        if self.waiters.len() >= MOST_WAITERS {
            drop(self.waiters.remove(0));
        }
        self.waiters.push((wake, want));
    }
}

/// Each worker's poller, made at the first use of any; `None` when the
/// system gave no readiness queue (then callers try again after a short
/// sleep).
static POLLERS: OnceLock<Option<Vec<Poller>>> = OnceLock::new();

/// The low bits of a socket's number: the worker whose queue it is on.
const WORKER_BITS: usize = 8;
const WORKER_MASK: usize = (1 << WORKER_BITS) - 1;

/// The pollers, made at their first use.
fn pollers() -> Option<&'static [Poller]> {
    let made = POLLERS.get_or_init(|| {
        let workers = kavach_runtime_core::tasks::worker_count();
        let all = (0..workers).map(|_| make()).collect::<Option<Vec<_>>>()?;
        kavach_runtime_core::tasks::set_io_idle(idle_on, interrupt_on);
        Some(all)
    });
    made.as_deref()
}

fn make() -> Option<Poller> {
    let (queue, registry) = sys::make()?;
    Some(Poller {
        queue: Mutex::new((queue, Vec::with_capacity(256), Looks::default())),
        registry,
        next: AtomicUsize::new(1),
        sockets: Mutex::new(HashMap::new()),
    })
}

/// The poller of this thread's worker.
fn poller() -> Option<&'static Poller> {
    pollers()?.get(kavach_runtime_core::tasks::this_worker())
}

/// The registry of this thread's worker: on Windows, a socket joins the
/// completion port of the worker that first reads or writes on it.
#[cfg(windows)]
pub(super) fn registry_here() -> Option<&'static sys::Registry> {
    poller().map(|p| &p.registry)
}

/// The poller of worker `w`, once they are made.
fn poller_on(w: usize) -> Option<&'static Poller> {
    POLLERS.get()?.as_deref()?.get(w)
}

/// The poller socket `n` is on.
fn poller_of(n: usize) -> Option<&'static Poller> {
    poller_on(n & WORKER_MASK)
}

/// A new socket number on the queue of worker `worker`, poller `p`.
fn number(p: &Poller, worker: usize) -> usize {
    p.next.fetch_add(1, Ordering::Relaxed) << WORKER_BITS | worker
}

fn sockets(p: &Poller) -> std::sync::MutexGuard<'_, HashMap<usize, Entry>> {
    p.sockets.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests;
