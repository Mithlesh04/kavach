// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! UDP in batches (spec 14.10, decision 0209): `sock.send_all(datagrams)`
//! and `sock.receive_some()`. Each try sends or receives as many
//! datagrams as the socket takes or has without waiting, so a caller
//! waits once for the batch, not once per datagram. On Linux a send
//! takes one `sendmmsg` call for up to `BATCH` datagrams, through
//! `rustix`'s safe call; elsewhere, and for receiving, one call a
//! datagram.

use super::{NetFail, Shared, Socket, Try, attempt, fail_of, listen, read_into, sock};
use std::io::ErrorKind;
use std::net::SocketAddr;

/// The most datagrams `receive_some` gives at a time.
pub const BATCH: usize = 64;

/// The address a datagram goes to, looked up once for the whole batch.
pub fn udp_address(to: &str) -> Result<SocketAddr, NetFail> {
    listen::address_of(to).map_err(fail_of)
}

impl Shared {
    /// One try at `sock.send_all(datagrams)`, from datagram `*sent` on:
    /// each goes whole, and `*sent` counts those gone. `Wait` once the
    /// socket has no room for the next.
    pub fn send_batch(&self, datagrams: &[(Vec<u8>, SocketAddr)], sent: &mut usize) -> Try<()> {
        self.with(|s| {
            let Socket::Udp(u) = s else {
                return Try::Fail(NetFail::Failed("not a UDP socket".into()));
            };
            while *sent < datagrams.len() {
                match attempt(send_some(u, &datagrams[*sent..])) {
                    Try::Done(n) => *sent += n,
                    Try::Wait => return Try::Wait,
                    Try::Fail(f) => return Try::Fail(f),
                }
            }
            Try::Done(())
        })
    }

    /// One try at `sock.receive_some()`: every datagram already waiting,
    /// up to `BATCH`, each with where it came from; `Wait` while none is.
    pub fn recv_batch(&self) -> Try<Vec<(Vec<u8>, String)>> {
        self.with(|s| {
            let Socket::Udp(u) = s else {
                return Try::Fail(NetFail::Failed("not a UDP socket".into()));
            };
            let mut got = Vec::new();
            while got.len() < BATCH {
                let one = read_into(|buf| match u.recv_from(buf) {
                    // Windows reports a datagram sent earlier to a closed
                    // port here; for UDP that means nothing.
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => Try::Wait,
                    r => attempt(r).map(|(n, from)| (n, from.to_string())),
                });
                match one {
                    Try::Done(d) => got.push(d),
                    Try::Wait if got.is_empty() => return Try::Wait,
                    Try::Fail(f) if got.is_empty() => return Try::Fail(f),
                    // What came before stays received: the next call
                    // meets the error again if it lasts.
                    Try::Wait | Try::Fail(_) => break,
                }
            }
            Try::Done(got)
        })
    }
}

/// Sends the first datagrams of `datagrams` (at least one): how many went.
#[cfg(target_os = "linux")]
fn send_some(u: &sock::UdpSocket, datagrams: &[(Vec<u8>, SocketAddr)]) -> std::io::Result<usize> {
    use rustix::net::addr::SocketAddrArg;
    use rustix::net::{MMsgHdr, SendAncillaryBuffer, SendFlags};
    use std::io::IoSlice;
    let batch = &datagrams[..datagrams.len().min(BATCH)];
    let addresses: Vec<_> = batch.iter().map(|(_, to)| to.as_any()).collect();
    let data: Vec<[IoSlice<'_>; 1]> = batch.iter().map(|(d, _)| [IoSlice::new(d)]).collect();
    let mut none: Vec<SendAncillaryBuffer<'_, '_, '_>> = batch
        .iter()
        .map(|_| SendAncillaryBuffer::default())
        .collect();
    let mut messages: Vec<MMsgHdr<'_>> = (addresses.iter().zip(&data).zip(none.iter_mut()))
        .map(|((to, d), c)| MMsgHdr::new_with_addr(to, d, c))
        .collect();
    Ok(rustix::net::sendmmsg(u, &mut messages, SendFlags::empty())?)
}

/// Sends the first datagram of `datagrams`: 1.
#[cfg(not(target_os = "linux"))]
fn send_some(
    u: &mut sock::UdpSocket,
    datagrams: &[(Vec<u8>, SocketAddr)],
) -> std::io::Result<usize> {
    let (data, to) = &datagrams[0];
    u.send_to(data, *to).map(|_| 1)
}

#[cfg(test)]
mod tests {
    use super::{BATCH, Try, udp_address};
    use crate::net::bind;

    fn done<T>(t: Try<T>) -> T {
        match t {
            Try::Done(v) => v,
            Try::Wait => panic!("waits"),
            Try::Fail(_) => panic!("fails"),
        }
    }

    /// Tries `once` until it is done, for at most 5 seconds. Between
    /// tries it waits on this thread's poller, as a worker does: on
    /// Windows a receive in flight finishes only when its completion
    /// is taken off the port.
    fn until_done<T>(mut once: impl FnMut() -> Try<T>) -> T {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            match once() {
                Try::Wait if std::time::Instant::now() < end => {
                    crate::net::poller::idle(Some(std::time::Duration::from_millis(1)));
                }
                t => return done(t),
            }
        }
    }

    #[test]
    fn a_batch_goes_whole_and_comes_back_in_batches() {
        let a = bind("127.0.0.1:0").ok().expect("a socket");
        let b = bind("127.0.0.1:0").ok().expect("a socket");
        let to = udp_address(&b.address).ok().expect("an address");
        let datagrams: Vec<_> = (0..200u32)
            .map(|i| (i.to_le_bytes().to_vec(), to))
            .collect();
        let mut sent = 0;
        let mut seen = Vec::new();
        // Received as they go, so the system's buffer never drops any.
        while seen.len() < datagrams.len() {
            if sent < datagrams.len() {
                let end = (sent + 50).min(datagrams.len());
                until_done(|| a.send_batch(&datagrams[..end], &mut sent));
            }
            let got = until_done(|| b.recv_batch());
            assert!(!got.is_empty() && got.len() <= BATCH);
            for (data, from) in got {
                assert_eq!(from, a.address);
                seen.push(u32::from_le_bytes(data.try_into().expect("4 bytes")));
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, (0..200).collect::<Vec<_>>());
    }

    #[test]
    fn nothing_waiting_is_a_wait_and_an_empty_batch_is_done() {
        let a = bind("127.0.0.1:0").ok().expect("a socket");
        assert!(matches!(a.recv_batch(), Try::Wait));
        let mut sent = 0;
        done(a.send_batch(&[], &mut sent));
        assert_eq!(sent, 0);
    }
}
