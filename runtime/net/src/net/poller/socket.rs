// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A socket on a worker's queue: registering it, moving it between
//! queues, counting its events and waiting for the next one.

use super::{
    Entry, Seen, Source, WORKER_MASK, Waker, Want, idle, number, poller, poller_of, sockets,
};

/// Registers `source` for reading and writing; gives its number, or
/// `None` without a poller.
pub fn register(source: &mut impl Source) -> Option<usize> {
    let p = poller()?;
    let n = number(p, kavach_runtime_core::tasks::this_worker());
    sockets(p).insert(n, Entry::default());
    if !p.registry.register(source, n) {
        sockets(p).remove(&n);
        return None;
    }
    Some(n)
}

/// Registers `source` under socket `n`'s number, so its events count as
/// `n`'s: a TLS listener's handshakes in progress wake its `accept`.
pub fn register_as(source: &mut impl Source, n: usize) -> bool {
    poller_of(n).is_some_and(|p| p.registry.register(source, n))
}

/// Gives `source`, registered under socket `under`'s number, a number of
/// its own, on the same queue.
pub fn move_to_own(source: &mut impl Source, under: usize) -> Option<usize> {
    let p = poller_of(under)?;
    let n = number(p, under & WORKER_MASK);
    sockets(p).insert(n, Entry::default());
    if !p.registry.reregister(source, n) {
        sockets(p).remove(&n);
        return None;
    }
    Some(n)
}

/// Whether socket `n` is on the queue of this thread's worker.
pub fn is_here(n: usize) -> bool {
    n & WORKER_MASK == kavach_runtime_core::tasks::this_worker()
}

/// Moves `source`, socket `n`, to the queue of this thread's worker;
/// gives its new number, or `None` when it couldn't move (then it stays).
pub fn move_here(source: &mut impl Source, n: usize) -> Option<usize> {
    let (from, to) = (poller_of(n)?, poller()?);
    if !from.registry.deregister(source) {
        return None;
    }
    sockets(from).remove(&n);
    let m = number(to, kavach_runtime_core::tasks::this_worker());
    sockets(to).insert(m, Entry::default());
    if !to.registry.register(source, m) {
        sockets(to).remove(&m);
        return None;
    }
    Some(m)
}

/// How many events socket `n` has had: noted before each try.
pub fn events(n: usize) -> u64 {
    events_for(n, Want::Any)
}

/// Socket `n`'s count of the events a wait for `want` cares about.
pub fn events_for(n: usize, want: Want) -> u64 {
    poller_of(n)
        .and_then(|p| sockets(p).get(&n).map(|e| e.count(want)))
        .unwrap_or(0)
}

/// Whether socket `n` has had no event to read since the count `reads`
/// (`events_for(n, Want::Read)`), and none said it was closed: then a
/// read that emptied it at that count would find nothing yet.
pub fn no_read_since(n: usize, reads: u64) -> bool {
    poller_of(n)
        .and_then(|p| sockets(p).get(&n).map(|e| !e.closed && e.reads == reads))
        .unwrap_or(false)
}

/// Calls `wake` at socket `n`'s next event, unless one came after the
/// count `seen`: then `false`, and the caller tries again now.
pub fn wait(n: usize, seen: u64, wake: Waker) -> bool {
    wait_for(n, seen, Want::Any, wake)
}

/// `wait`, for the next event a wait for `want` cares about.
pub fn wait_for(n: usize, seen: u64, want: Want, wake: Waker) -> bool {
    let Some(p) = poller_of(n) else { return false };
    let mut all = sockets(p);
    match all.get_mut(&n) {
        Some(entry) if entry.count(want) == seen => {
            entry.add_waiter(wake, want);
            true
        }
        _ => false,
    }
}

/// A write that others waited for on socket `n` ended: counts as an event
/// to write, and wakes them.
pub fn write_ended(n: usize) {
    let mut woken = Vec::new();
    if let Some(p) = poller_of(n) {
        let seen = Seen {
            n,
            read: false,
            write: true,
            closed: false,
        };
        idle::count(&mut sockets(p), &seen, &mut woken);
    }
    for wake in woken {
        wake();
    }
}

/// Takes `source`, socket `n`, off its queue: it is about to change
/// (a plain connection that starts TLS) and will be registered again.
pub fn deregister(source: &mut impl Source, n: usize) {
    if let Some(p) = poller_of(n) {
        p.registry.deregister(source);
        sockets(p).remove(&n);
    }
}

/// Socket `n` is closed: it has no more events.
pub fn forget(n: usize) {
    if let Some(p) = poller_of(n) {
        sockets(p).remove(&n);
    }
}
