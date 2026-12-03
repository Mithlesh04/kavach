// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The completion port's sockets (decision 0159): buffers that outlive
//! cancelled reads, reads left in flight, sends given up, closes that
//! wait for a send, many connections, and peers that leave.

use super::op::Phase;
use super::{Listener, Stream, Udp, port};
use crate::net::poller;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::windows::io::AsRawSocket;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Takes completions off this thread's port until `done` holds, or five
/// seconds pass.
fn until(mut done: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if done() {
            return true;
        }
        poller::idle(Some(Duration::from_millis(5)));
    }
    done()
}

/// A connected pair: ours on the port, the peer a standard stream.
fn pair() -> (Stream, TcpStream) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let ours = TcpStream::connect(l.local_addr().unwrap()).unwrap();
    let (peer, _) = l.accept().unwrap();
    (Stream::from_std(ours), peer)
}

fn would_block<T>(r: std::io::Result<T>) -> bool {
    matches!(r, Err(e) if e.kind() == ErrorKind::WouldBlock)
}

/// Reads all `s` has now, through the port.
fn read_now(s: &mut Stream) -> std::io::Result<Vec<u8>> {
    let mut got = Vec::new();
    let mut last = Ok(());
    until(|| match s.with_unread(|b| (b.len(), b.to_vec())) {
        Ok(b) => {
            got = b;
            true
        }
        Err(e) if e.kind() == ErrorKind::WouldBlock => false,
        Err(e) => {
            last = Err(e);
            true
        }
    });
    last.map(|()| got)
}

#[test]
fn a_dropped_streams_read_buffer_lives_until_its_cancel_completes() {
    // On a port of its own: other tests take completions off worker 0's
    // port, and could take this cancel's before it is counted below.
    let (mut queue, registry) = port::make().unwrap();
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let ours = TcpStream::connect(l.local_addr().unwrap()).unwrap();
    let (_peer, _) = l.accept().unwrap();
    registry.join(ours.as_raw_socket()).unwrap();
    let mut s = Stream::from_std(ours);
    assert!(
        would_block(s.read(&mut [0; 16])),
        "nothing sent: the read is in flight"
    );
    let op = s.read_op();
    drop(s);
    // The system still holds the block, buffer and all, until the
    // cancel's completion comes off the port.
    assert_eq!(Arc::strong_count(&op), 2);
    let (end, mut seen) = (Instant::now() + Duration::from_secs(5), Vec::new());
    while Arc::strong_count(&op) > 1 && Instant::now() < end {
        queue
            .wait(Some(Duration::from_millis(5)), &mut seen)
            .unwrap();
    }
    assert_eq!(Arc::strong_count(&op), 1, "the cancel completed");
    assert!(matches!(op.take(), Phase::Done { status, .. } if status != 0));
}

#[test]
fn a_read_left_in_flight_gives_its_bytes_to_the_next_read() {
    let (mut s, mut peer) = pair();
    // A task's read waits, and the task is cancelled: the read stays.
    assert!(would_block(s.read(&mut [0; 16])));
    peer.write_all(b"kept").unwrap();
    assert_eq!(read_now(&mut s).unwrap(), b"kept");
}

#[test]
fn a_peer_that_closes_mid_read_ends_the_read() {
    let (mut s, peer) = pair();
    assert!(would_block(s.read(&mut [0; 16])));
    drop(peer);
    assert_eq!(read_now(&mut s).unwrap(), b"", "the other side closed");
    assert_eq!(read_now(&mut s).unwrap(), b"", "and stays closed");
}

#[test]
fn a_peer_that_resets_mid_read_fails_the_read() {
    let (mut s, peer) = pair();
    assert!(would_block(s.read(&mut [0; 16])));
    socket2::SockRef::from(&peer)
        .set_linger(Some(Duration::ZERO))
        .unwrap();
    drop(peer);
    let e = read_now(&mut s).expect_err("a reset");
    assert_eq!(e.kind(), ErrorKind::ConnectionReset);
}

/// Writes 64 KiB chunks numbered from `first` until a send stays in
/// flight; gives the bytes written and the chunk in flight.
fn fill(s: &mut Stream) -> (Vec<u8>, Vec<u8>) {
    let mut written = Vec::new();
    for i in 0u32.. {
        let chunk: Vec<u8> = (0..64 * 1024).map(|j| (i as usize * 7 + j) as u8).collect();
        match s.write(&chunk) {
            Ok(n) => written.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return (written, chunk),
            Err(e) => panic!("{e}"),
        }
        assert!(i < 100_000, "a send never stayed in flight");
    }
    unreachable!()
}

/// Everything `peer` receives until the other side closes.
fn drain(mut peer: TcpStream) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut all = Vec::new();
        peer.read_to_end(&mut all).unwrap();
        all
    })
}

#[test]
fn a_send_counts_only_for_the_write_it_was_for() {
    let (mut s, peer) = pair();
    let (mut sent, given_up) = fill(&mut s);
    let reading = drain(peer);
    // The write of `given_up` is given up (its task was cancelled); its
    // send goes out all the same. The next write is another one.
    let next = b"the next write".to_vec();
    let mut tried = 0;
    assert!(until(|| match s.write(&next) {
        Ok(n) => {
            tried = n;
            true
        }
        Err(e) => {
            assert_eq!(e.kind(), ErrorKind::WouldBlock);
            false
        }
    }));
    assert_eq!(tried, next.len(), "credited with its own bytes");
    sent.extend_from_slice(&given_up);
    sent.extend_from_slice(&next);
    let write = s.write_op();
    assert!(until(|| !write.busy()));
    drop(s);
    assert!(reading.join().unwrap() == sent, "every byte, in order");
}

#[test]
fn closing_while_a_send_is_in_flight_sends_it_first() {
    let (mut s, peer) = pair();
    let (mut sent, in_flight) = fill(&mut s);
    sent.extend_from_slice(&in_flight);
    let write = s.write_op();
    drop(s);
    let reading = drain(peer);
    assert!(until(|| !write.busy() || Arc::strong_count(&write) == 1));
    assert!(
        reading.join().unwrap() == sent,
        "nothing cut off by the close"
    );
}

#[test]
fn many_connections_read_at_once() {
    const N: usize = 300;
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = l.local_addr().unwrap();
    let mut l = Listener::from_std(l);
    let mut peers = Vec::new();
    let mut ours = Vec::new();
    for _ in 0..N {
        peers.push(TcpStream::connect(to).unwrap());
        let mut got = None;
        assert!(until(|| {
            got = l.accept().ok();
            got.is_some()
        }));
        let (s, at) = got.unwrap();
        assert_eq!(at, peers.last().unwrap().local_addr().unwrap());
        ours.push(s);
    }
    // Every read in flight at once, more than one look takes.
    for s in &mut ours {
        assert!(would_block(s.read(&mut [0; 8])));
    }
    for (i, p) in peers.iter_mut().enumerate() {
        p.write_all(format!("{i:05}").as_bytes()).unwrap();
    }
    for (i, s) in ours.iter_mut().enumerate() {
        assert_eq!(read_now(s).unwrap(), format!("{i:05}").as_bytes());
    }
}

#[test]
fn an_accept_waits_for_its_client() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let to = l.local_addr().unwrap();
    let mut l = Listener::from_std(l);
    assert!(would_block(l.accept()), "no client yet");
    let mut client = TcpStream::connect(to).unwrap();
    let mut got = None;
    assert!(until(|| {
        got = l.accept().ok();
        got.is_some()
    }));
    let (mut s, at) = got.unwrap();
    assert_eq!(at, client.local_addr().unwrap());
    client.write_all(b"hi").unwrap();
    assert_eq!(read_now(&mut s).unwrap(), b"hi");
}

#[test]
fn datagrams_go_both_ways() {
    let mut a = Udp::from_std(UdpSocket::bind("127.0.0.1:0").unwrap());
    let b = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut buf = [0u8; 64];
    assert!(would_block(a.recv_from(&mut buf)), "nothing sent yet");
    b.send_to(b"ping", a.local_addr().unwrap()).unwrap();
    let mut got = None;
    assert!(until(|| {
        got = a.recv_from(&mut buf).ok();
        got.is_some()
    }));
    assert_eq!(got.unwrap(), (4, b.local_addr().unwrap()));
    assert_eq!(&buf[..4], b"ping");
    let mut sent = 0;
    assert!(until(|| {
        sent = a.send_to(b"pong", b.local_addr().unwrap()).unwrap_or(0);
        sent > 0
    }));
    let (n, from) = b.recv_from(&mut buf).unwrap();
    assert_eq!((&buf[..n], from), (&b"pong"[..], a.local_addr().unwrap()));
}
