// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The readiness queue's looks, and which events end them.

#[cfg(windows)]
use super::idle::take_events_via;
use super::idle::{LOOK_AGAIN, LOOK_MISSES, take_events};
use super::*;
use std::time::{Duration, Instant};

#[test]
fn looks_stop_when_they_find_nothing_and_start_again_when_they_do() {
    let mut looks = Looks::default();
    for _ in 0..LOOK_MISSES {
        assert!(looks.now());
        looks.found(false);
    }
    // Given up: only every `LOOK_AGAIN`th sleep still looks.
    let looked = (0..LOOK_AGAIN).filter(|_| looks.now()).count();
    assert_eq!(looked, 1);
    looks.found(true);
    assert!((0..LOOK_AGAIN).all(|_| looks.now()));
}

/// Polls `p`'s queue until `take_events` says it found something, or
/// a second passes.
fn found_within_a_second(p: &Poller, woken: &mut Vec<Waker>) -> bool {
    let until = Instant::now() + Duration::from_secs(1);
    let mut queue = p.queue.lock().unwrap();
    let (queue, seen, _) = &mut *queue;
    while Instant::now() < until {
        queue.wait(Some(Duration::from_millis(50)), seen).unwrap();
        if take_events(p, seen, woken) {
            return true;
        }
    }
    false
}

/// A socket numbered `n` on `p`, whose task waits to read.
fn reader(p: &Poller) -> usize {
    let n = 1 << WORKER_BITS;
    let mut entry = Entry::default();
    entry.add_waiter(Box::new(|| {}), Want::Read);
    sockets(p).insert(n, entry);
    n
}

/// A waker that counts its calls in `calls`.
fn counted(calls: &std::sync::Arc<std::sync::atomic::AtomicUsize>) -> Waker {
    let calls = std::sync::Arc::clone(calls);
    Box::new(move || {
        calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    })
}

/// One task reads a socket while another writes to it: each waits for
/// its own event, and neither wait takes the other's place (both waited
/// for their deadlines before, 2026-12-06).
#[test]
fn a_reader_and_a_writer_each_wake_at_their_own_event() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let p = make().unwrap();
    let n = 1 << WORKER_BITS;
    let (reads, writes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut entry = Entry::default();
    entry.add_waiter(counted(&reads), Want::Read);
    entry.add_waiter(counted(&writes), Want::Write);
    sockets(&p).insert(n, entry);
    let seen = |read, write| Seen {
        n,
        read,
        write,
        closed: false,
    };
    let mut woken = Vec::new();
    assert!(take_events(&p, &[seen(true, false)], &mut woken));
    woken.drain(..).for_each(|wake| wake());
    assert_eq!(
        (reads.load(Ordering::SeqCst), writes.load(Ordering::SeqCst)),
        (1, 0)
    );
    assert!(take_events(&p, &[seen(false, true)], &mut woken));
    woken.drain(..).for_each(|wake| wake());
    assert_eq!(
        (reads.load(Ordering::SeqCst), writes.load(Ordering::SeqCst)),
        (1, 1)
    );
    assert!(sockets(&p)[&n].waiters.is_empty());
}

/// Waits given up pile up only so far: past `MOST_WAITERS` the oldest
/// goes, and an event still wakes the rest.
#[test]
fn a_socket_keeps_only_its_latest_waiters() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let calls = Arc::new(AtomicUsize::new(0));
    let mut entry = Entry::default();
    for _ in 0..MOST_WAITERS + 5 {
        entry.add_waiter(counted(&calls), Want::Read);
    }
    assert_eq!(entry.waiters.len(), MOST_WAITERS);
    let p = make().unwrap();
    let n = 1 << WORKER_BITS;
    sockets(&p).insert(n, entry);
    let mut woken = Vec::new();
    assert!(take_events(
        &p,
        &[Seen {
            n,
            read: true,
            write: false,
            closed: false,
        }],
        &mut woken
    ));
    woken.drain(..).for_each(|wake| wake());
    assert_eq!(calls.load(Ordering::SeqCst), MOST_WAITERS);
}

#[test]
fn only_an_event_a_task_waits_for_ends_a_look() {
    let p = make().unwrap();
    let n = reader(&p);
    let mut woken = Vec::new();
    let seen = |read, write| Seen {
        n,
        read,
        write,
        closed: false,
    };
    // Writable (or a send finished): the task waiting to read sleeps on.
    assert!(!take_events(&p, &[seen(false, true)], &mut woken));
    assert!(woken.is_empty());
    assert_eq!(sockets(&p)[&n].writes, 1);
    // Something to read wakes it.
    assert!(take_events(&p, &[seen(true, false)], &mut woken));
    assert_eq!(woken.len(), 1);
    // An interrupt from another thread ends a look too.
    p.registry.interrupt();
    assert!(found_within_a_second(&p, &mut woken));
}

/// The system says a connected socket is writable, which wakes no task
/// waiting to read; something to read does.
#[cfg(not(windows))]
#[test]
fn a_connected_socket_wakes_only_its_reader() {
    use std::io::Write;
    let p = make().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = mio::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut server, _) = listener.accept().unwrap();
    let n = reader(&p);
    assert!(p.registry.register(&mut client, n));
    let mut woken = Vec::new();
    assert!(!found_within_a_second(&p, &mut woken));
    assert!(woken.is_empty());
    assert!(sockets(&p)[&n].writes > 0);
    server.write_all(b"x").unwrap();
    assert!(found_within_a_second(&p, &mut woken));
    assert_eq!(woken.len(), 1);
}

/// A socket joins the completion port of the worker that first reads on
/// it (decision 0159); moved to another worker's queue after that, its
/// completions still come on the first port, and still wake its task.
#[cfg(windows)]
#[test]
fn a_socket_moved_after_its_first_read_still_wakes_its_task() {
    use crate::net::iocp::Stream;
    use std::io::{ErrorKind, Read, Write};
    use std::os::windows::io::AsRawSocket;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let (first, second) = (make().unwrap(), make().unwrap());
    let of = |n: usize| match n & WORKER_MASK {
        0 => Some(&first),
        1 => Some(&second),
        _ => None,
    };
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let ours = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    // On the first worker: its port, and a number on its queue.
    first.registry.join(ours.as_raw_socket()).unwrap();
    let mut s = Stream::from_std(ours);
    let n = 1 << WORKER_BITS;
    sockets(&first).insert(n, Entry::default());
    assert!(first.registry.register(&mut s, n));
    let read = s.read(&mut [0; 8]);
    assert!(matches!(read, Err(e) if e.kind() == ErrorKind::WouldBlock));
    // Moved to the second worker, as `move_here` does; its task waits.
    assert!(first.registry.deregister(&mut s));
    sockets(&first).remove(&n);
    let m = 1 << WORKER_BITS | 1;
    let woke = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&woke);
    let mut entry = Entry::default();
    entry.add_waiter(
        Box::new(move || flag.store(true, Ordering::SeqCst)),
        Want::Read,
    );
    sockets(&second).insert(m, entry);
    assert!(second.registry.register(&mut s, m));
    peer.write_all(b"x").unwrap();
    let mut woken = Vec::new();
    let until = Instant::now() + Duration::from_secs(5);
    while woken.is_empty() && Instant::now() < until {
        let mut queue = first.queue.lock().unwrap();
        let (queue, seen, _) = &mut *queue;
        queue.wait(Some(Duration::from_millis(50)), seen).unwrap();
        take_events_via(&first, seen, &mut woken, of);
    }
    assert_eq!(woken.len(), 1, "the completion woke the moved task");
    woken.pop().unwrap()();
    assert!(woke.load(Ordering::SeqCst));
    assert_eq!(sockets(&second)[&m].reads, 1);
    let mut got = [0; 8];
    assert_eq!(s.read(&mut got).unwrap(), 1);
    assert_eq!(got[0], b'x');
}
