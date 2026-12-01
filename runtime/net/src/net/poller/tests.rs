// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The readiness queue's looks, and which events end them.

use super::*;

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
    let (poll, events, _) = &mut *queue;
    while Instant::now() < until {
        poll.poll(events, Some(Duration::from_millis(50))).unwrap();
        if take_events(p, events, woken) {
            return true;
        }
    }
    false
}

#[test]
fn only_an_event_a_task_waits_for_ends_a_look() {
    use std::io::Write;
    let p = make().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = mio::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut server, _) = listener.accept().unwrap();
    let n = 1 << WORKER_BITS;
    let waiter = || Some((Box::new(|| {}) as Waker, Want::Read));
    sockets(&p).insert(
        n,
        Entry {
            waiter: waiter(),
            ..Entry::default()
        },
    );
    let interest = Interest::READABLE | Interest::WRITABLE;
    p.registry
        .register(&mut client, Token(n), interest)
        .unwrap();
    // Connected and writable: the task waiting to read stays asleep.
    let mut woken = Vec::new();
    assert!(!found_within_a_second(&p, &mut woken));
    assert!(woken.is_empty());
    assert!(sockets(&p)[&n].writes > 0);
    // Something to read wakes it.
    server.write_all(b"x").unwrap();
    assert!(found_within_a_second(&p, &mut woken));
    assert_eq!(woken.len(), 1);
    // An interrupt from another thread ends a look too.
    p.interrupt.wake().unwrap();
    assert!(found_within_a_second(&p, &mut woken));
}
