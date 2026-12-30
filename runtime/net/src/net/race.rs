// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Connecting to a name with several addresses (spec 14.10): a name may
//! have an IPv6 address the machine can't reach before an IPv4 one it can.

use super::NetFail;
use std::net::SocketAddr;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How long an address has to answer before the next one is tried beside
/// it (RFC 8305's "Connection Attempt Delay").
const HEAD_START: Duration = Duration::from_millis(250);

/// What the first of `addrs` to answer gave `connect`, which is given an
/// address and the time left of `budget`. They are tried in the order the
/// resolver gave them, the next one beginning when the one before fails or
/// hasn't answered within `HEAD_START`; those begun go on until one
/// answers, and what the others make is dropped. When none answers, the
/// last failure.
pub(super) fn race<T: Send + 'static>(
    addrs: &[SocketAddr],
    budget: Duration,
    connect: impl Fn(SocketAddr, Duration) -> Result<T, NetFail> + Clone + Send + 'static,
) -> Result<T, NetFail> {
    match addrs {
        [] => return Err(NetFail::Failed("no such host".into())),
        [only] => return connect(*only, budget),
        _ => {}
    }
    let ends = Instant::now() + budget;
    let (send, answers) = mpsc::channel();
    let mut last = NetFail::TimedOut;
    let mut waiting = addrs.iter().copied();
    let mut running = 0;
    loop {
        let left = ends.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(last);
        }
        if let Some(to) = waiting.next() {
            let (send, connect) = (send.clone(), connect.clone());
            // A late answer is sent to nobody, which drops it.
            std::thread::spawn(move || send.send(connect(to, left)));
            running += 1;
        }
        if running == 0 {
            return Err(last);
        }
        let patience = match waiting.len() {
            0 => left,
            _ => HEAD_START.min(left),
        };
        match answers.recv_timeout(patience) {
            Ok(Ok(made)) => return Ok(made),
            Ok(Err(f)) => {
                last = f;
                running -= 1;
            }
            // Slow to answer: the next address begins beside it.
            Err(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::NetFail;
    use super::super::connect::tcp_to;
    use super::race;
    use std::net::{SocketAddr, TcpListener};
    use std::time::{Duration, Instant};

    const BUDGET: Duration = Duration::from_secs(20);

    /// A loopback address nobody listens at: a port that was just freed.
    fn closed_port() -> SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").expect("listens");
        l.local_addr().expect("an address")
    }

    #[test]
    fn the_next_address_is_tried_when_one_fails() {
        let open = TcpListener::bind("127.0.0.1:0").expect("listens");
        let to = open.local_addr().expect("an address");
        let s = race(&[closed_port(), to], BUDGET, tcp_to);
        assert_eq!(s.ok().expect("connects").peer_addr().expect("a peer"), to);
    }

    /// On Windows a closed port takes 2 seconds to refuse, and an address
    /// nobody has (TEST-NET-1) may never answer: neither holds up the next.
    #[test]
    fn a_slow_address_does_not_hold_up_the_next() {
        let open = TcpListener::bind("127.0.0.1:0").expect("listens");
        let to = open.local_addr().expect("an address");
        let nobody = SocketAddr::from(([192, 0, 2, 1], 9));
        let started = Instant::now();
        let s = race(&[closed_port(), nobody, to], BUDGET, tcp_to);
        assert_eq!(s.ok().expect("connects").peer_addr().expect("a peer"), to);
        let took = started.elapsed();
        assert!(took < Duration::from_millis(1_800), "took {took:?}");
    }

    #[test]
    fn the_last_failure_comes_when_every_address_fails() {
        let s = race(&[closed_port(), closed_port()], BUDGET, tcp_to);
        assert!(matches!(s, Err(NetFail::Refused)));
        assert!(matches!(race(&[], BUDGET, tcp_to), Err(NetFail::Failed(_))));
    }
}
