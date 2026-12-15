// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use std::net::TcpStream;
use std::time::{Duration, Instant};

/// Connections that come faster than a program accepts them wait in the
/// listener's queue (decision 0079). With Rust's 128 places, the system
/// drops those past it, and each tries again only after a second or more;
/// Windows refuses them. 180 fit in the system's longest queue (about 200
/// on a desktop Windows, thousands elsewhere).
#[test]
fn a_listener_queues_many_connections_before_accepting() {
    let (_listener, address) = super::listen::bind_listener("127.0.0.1:0", false).expect("listens");
    let to = address.parse().expect("an address");
    let started = Instant::now();
    let open: Vec<TcpStream> = (0..180)
        .map(|i| {
            TcpStream::connect_timeout(&to, Duration::from_secs(5))
                .unwrap_or_else(|e| panic!("connection {i}: {e}"))
        })
        .collect();
    let took = started.elapsed();
    assert_eq!(open.len(), 180);
    assert!(
        took < Duration::from_millis(900),
        "took {took:?}: some tried again"
    );
}

/// Reads one piece from `c`, waiting alone between tries, as the model
/// call's helper threads do: `None` if it took past `deadline`.
fn read_alone(c: &super::Shared, deadline: Instant) -> Option<Vec<u8>> {
    use super::poller::{Ready, wait_alone};
    loop {
        let seen = c.events_for(c.wants_read());
        match c.read() {
            super::Try::Done(got) => return got,
            super::Try::Fail(_) => return None,
            super::Try::Wait if Instant::now() >= deadline => return None,
            super::Try::Wait => wait_alone(c, c.wants_read(), seen, Some(deadline)),
        }
    }
}

/// Threads that wait alone on one queue each wake for their own socket,
/// even when another thread waiting on the queue takes its event: none
/// sleeps on until its deadline.
#[test]
fn threads_waiting_alone_on_one_queue_each_wake() {
    use super::poller::{Ready, wait_alone};
    use std::io::Write;
    const N: usize = 16;
    let server = std::net::TcpListener::bind("127.0.0.1:0").expect("listens");
    let to = server.local_addr().expect("an address").to_string();
    let answering = std::thread::spawn(move || {
        let held: Vec<TcpStream> = (0..N)
            .map(|_| server.accept().expect("a client").0)
            .collect();
        // One at a time, so each answer comes while others wait.
        for mut s in held {
            std::thread::sleep(Duration::from_millis(20));
            s.write_all(b"x").expect("sent");
        }
        std::thread::sleep(Duration::from_secs(1));
    });
    let started = Instant::now();
    let waiting: Vec<_> = (0..N)
        .map(|_| {
            let to = to.clone();
            std::thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(20);
                let connecting = super::connect(&to);
                let c = loop {
                    let seen = connecting.events();
                    match connecting.poll() {
                        super::Try::Done(c) => break c,
                        super::Try::Fail(_) => panic!("connects"),
                        super::Try::Wait => {
                            wait_alone(&connecting, super::poller::Want::Any, seen, Some(deadline))
                        }
                    }
                };
                read_alone(&c, deadline)
            })
        })
        .collect();
    for w in waiting {
        assert_eq!(w.join().expect("a reader").as_deref(), Some(&b"x"[..]));
    }
    let took = started.elapsed();
    answering.join().expect("the server");
    assert!(
        took < Duration::from_secs(5),
        "took {took:?}: a thread slept on"
    );
}

/// `roots: "system"` (decision 0180) keeps the certificates rustls can
/// use from the system's store and skips the rest; a store left with
/// none fails, with a reason that starts with `roots:` and names the
/// first error met while reading it.
#[test]
fn the_system_store_needs_a_certificate() {
    use rustls::pki_types::CertificateDer;
    let junk = || vec![CertificateDer::from(vec![1u8, 2, 3])];
    let none = "roots: the system's certificate store has no certificates";
    let denied = "roots: the system's certificate store can't be read: opening directory: denied";
    for (certs, errors, said) in [
        (vec![], vec![], none),
        (junk(), vec![], none),
        (
            vec![],
            vec!["opening directory: denied".to_string()],
            denied,
        ),
        (
            junk(),
            vec!["opening directory: denied".to_string()],
            denied,
        ),
    ] {
        match super::tls::system_store(certs, &errors) {
            Err(super::NetFail::Failed(why)) => assert_eq!(why, said),
            _ => panic!("a store without a certificate was used: {said}"),
        }
    }
}

/// Two tasks write on one connection: the second, tried while the first
/// waits for room, goes after it. Each arrives whole and once; on
/// Windows the second used to take the first one's finished send for its
/// own, and the first was sent again. A write given up lets the next go.
#[test]
fn writes_from_two_tasks_go_one_after_the_other() {
    use super::Try;
    use std::io::Read;
    for given_up in [false, true] {
        let server = std::net::TcpListener::bind("127.0.0.1:0").expect("listens");
        let to = server.local_addr().expect("an address").to_string();
        let Ok(c) = connect_alone(&to) else {
            panic!("connects")
        };
        let (mut from, _) = server.accept().expect("accepted");
        // More than the system holds while nobody reads.
        let (long, short) = (vec![b'a'; 32 << 20], b"the second");
        let mut first = Some(c.writing());
        let mut second = c.writing();
        assert!(matches!(first.as_mut().unwrap().go_on(&long), Try::Wait));
        assert!(matches!(second.go_on(short), Try::Wait));
        let reading = std::thread::spawn(move || {
            let mut all = Vec::new();
            from.read_to_end(&mut all).expect("read");
            all
        });
        if given_up {
            first = None;
        }
        let deadline = Instant::now() + Duration::from_secs(20);
        // The second tries first each time, as a task woken first does.
        let mut waits = true;
        while first.is_some() || waits {
            assert!(Instant::now() < deadline, "a write waits without end");
            super::poller::idle(Some(Duration::from_millis(10)));
            waits = waits && matches!(second.go_on(short), Try::Wait);
            if first
                .as_mut()
                .is_some_and(|w| matches!(w.go_on(&long), Try::Done(())))
            {
                first = None;
            }
        }
        drop((first, second));
        drop(c);
        let got = reading.join().expect("the reader");
        let (a, b) = got.split_at(got.len() - short.len());
        assert!(b == short && a.iter().all(|x| *x == b'a'), "in order");
        match given_up {
            true => assert!(a.len() < long.len()),
            false => assert_eq!(a.len(), long.len()),
        }
    }
}

/// Connects to `to`, waiting alone between tries.
fn connect_alone(to: &str) -> Result<super::Shared, super::NetFail> {
    use super::poller::{Ready, Want, wait_alone};
    let deadline = Instant::now() + Duration::from_secs(10);
    let connecting = super::connect(to);
    loop {
        let seen = connecting.events();
        match connecting.poll() {
            super::Try::Done(c) => return Ok(c),
            super::Try::Fail(f) => return Err(f),
            super::Try::Wait => wait_alone(&connecting, Want::Any, seen, Some(deadline)),
        }
    }
}

/// A connection to an address given as numbers is made on the readiness
/// queue, without a helper thread, and fails as one made there would.
#[cfg(not(windows))]
#[test]
fn connecting_to_numbers_succeeds_or_is_refused() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").expect("listens");
    let to = server.local_addr().expect("an address").to_string();
    let Ok(c) = connect_alone(&to) else {
        panic!("connects")
    };
    assert_eq!(c.address, to);
    drop(server);
    assert!(matches!(connect_alone(&to), Err(super::NetFail::Refused)));
}

/// A read that found less than it could take skips the next try until
/// the socket's next event; but an event that also said the other side
/// closed came with it, and the next read finds the end at once. Both
/// arrived before the queue saw them, as one event (a server that writes
/// its whole reply and closes: the model call's token servers).
#[cfg(not(windows))]
#[test]
fn the_end_after_a_short_read_is_found() {
    use std::io::Write;
    let server = std::net::TcpListener::bind("127.0.0.1:0").expect("listens");
    let to = server.local_addr().expect("an address").to_string();
    let Ok(c) = connect_alone(&to) else {
        panic!("connects")
    };
    let (mut from, _) = server.accept().expect("accepted");
    let deadline = Instant::now() + Duration::from_secs(10);
    // More after the short read wakes the reader.
    from.write_all(b"abc").expect("sent");
    assert_eq!(read_alone(&c, deadline).as_deref(), Some(&b"abc"[..]));
    from.write_all(b"def").expect("sent");
    assert_eq!(read_alone(&c, deadline).as_deref(), Some(&b"def"[..]));
    // A last piece and the end, seen by the queue together.
    from.write_all(b"ghi").expect("sent");
    drop(from);
    std::thread::sleep(Duration::from_millis(50));
    super::poller::idle(Some(Duration::ZERO));
    assert_eq!(read_alone(&c, deadline).as_deref(), Some(&b"ghi"[..]));
    assert!(matches!(c.read(), super::Try::Done(None)));
}
