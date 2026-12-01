// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The readiness queue's looks, and which events end them.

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
    let waiter = Some((Box::new(|| {}) as Waker, Want::Read));
    sockets(p).insert(
        n,
        Entry {
            waiter,
            ..Entry::default()
        },
    );
    n
}

#[test]
fn only_an_event_a_task_waits_for_ends_a_look() {
    let p = make().unwrap();
    let n = reader(&p);
    let mut woken = Vec::new();
    let seen = |read, write| Seen { n, read, write };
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
