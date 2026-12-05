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
