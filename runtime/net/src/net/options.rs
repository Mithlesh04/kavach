// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Socket options (spec 14.10, decision 0167): whether a TCP connection
//! sends each write at once, and the multicast groups a UDP socket
//! receives. Sharing a port is chosen while listening (`listen.rs`).

use super::{NetFail, Shared, Socket, fail_of, tls};
use std::net::{IpAddr, Ipv4Addr};

impl Shared {
    /// `conn.set_no_delay(on)`: TCP_NODELAY, on for every TCP connection
    /// from the start. It does nothing on a QUIC connection, which has no
    /// TCP under it, or on a closed one; a connection the other side has
    /// dropped fails at its next read or write instead.
    pub fn set_no_delay(&self, on: bool) {
        self.with(|s| {
            let _ = match s {
                Socket::Stream(st) => st.set_nodelay(on),
                Socket::Tls(t) => tls::socket(t).set_nodelay(on),
                _ => Ok(()),
            };
        });
    }

    /// Whether TCP_NODELAY is on: `None` for anything but TCP.
    #[cfg(test)]
    pub(crate) fn no_delay(&self) -> Option<bool> {
        self.with(|s| match s {
            Socket::Stream(st) => st.nodelay().ok(),
            Socket::Tls(t) => tls::socket(t).nodelay().ok(),
            _ => None,
        })
    }

    /// `sock.join_multicast(group)` (`join`) or `sock.leave_multicast(group)`,
    /// on the system's default interface. `group` is an IPv4 or IPv6
    /// multicast address, without a port.
    pub fn multicast(&self, group: &str, join: bool) -> Result<(), NetFail> {
        let Some(at) = group.parse().ok().filter(IpAddr::is_multicast) else {
            return Err(NetFail::Failed("not a multicast group".into()));
        };
        self.with(|s| {
            let Socket::Udp(u) = s else {
                return Err(NetFail::Failed("not a UDP socket".into()));
            };
            #[cfg(windows)]
            let u = u.socket();
            let any = Ipv4Addr::UNSPECIFIED;
            match (at, join) {
                (IpAddr::V4(g), true) => u.join_multicast_v4(&g, &any),
                (IpAddr::V4(g), false) => u.leave_multicast_v4(&g, &any),
                (IpAddr::V6(g), true) => u.join_multicast_v6(&g, 0),
                (IpAddr::V6(g), false) => u.leave_multicast_v6(&g, 0),
            }
            .map_err(fail_of)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::poller::{Ready, Want, wait_alone};
    use super::super::{NetFail, Shared, Try, bind, connect, listen};
    use std::time::{Duration, Instant};

    /// Tries `once` until it is done, waiting on `ready` between tries.
    fn until<T>(ready: &dyn Ready, want: Want, mut once: impl FnMut() -> Try<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let seen = ready.events_for(want);
            match once() {
                Try::Done(v) => return v,
                Try::Fail(_) => panic!("the operation failed"),
                Try::Wait => {
                    assert!(Instant::now() < deadline, "took too long");
                    wait_alone(ready, want, seen, Some(deadline));
                }
            }
        }
    }

    fn reason(f: NetFail) -> String {
        match f {
            NetFail::Failed(why) => why,
            NetFail::Refused => "refused".into(),
            NetFail::TimedOut => "timed out".into(),
            NetFail::Denied => "denied".into(),
        }
    }

    /// A connection and the one its listener accepted.
    fn pair() -> (Shared, Shared) {
        let listener = listen("127.0.0.1:0", false).unwrap_or_else(|_| panic!("listens"));
        let connecting = connect(&listener.address);
        let client = until(&connecting, Want::Any, || connecting.poll());
        let server = until(&listener, listener.wants_read(), || listener.accept());
        (client, server)
    }

    #[test]
    fn tcp_connections_send_each_write_at_once_until_told_not_to() {
        let (client, server) = pair();
        assert_eq!(client.no_delay(), Some(true), "a connection made");
        assert_eq!(server.no_delay(), Some(true), "a connection accepted");
        client.set_no_delay(false);
        assert_eq!(client.no_delay(), Some(false));
        client.set_no_delay(true);
        assert_eq!(client.no_delay(), Some(true));
        client.close();
        client.set_no_delay(false);
        assert_eq!(client.no_delay(), None, "closed: nothing to set");
    }

    #[cfg(unix)]
    #[test]
    fn listeners_that_ask_share_a_port() {
        let first = listen("127.0.0.1:0", true).unwrap_or_else(|f| panic!("{}", reason(f)));
        let second = listen(&first.address, true).unwrap_or_else(|f| panic!("{}", reason(f)));
        assert_eq!(first.address, second.address);
        assert!(
            listen(&first.address, false).is_err(),
            "one that didn't ask"
        );
    }

    #[cfg(windows)]
    #[test]
    fn sharing_a_port_is_refused_on_windows() {
        let e = listen("127.0.0.1:0", true).err().map(reason);
        assert!(e.is_some_and(|why| why.contains("SO_REUSEPORT")));
    }

    #[test]
    fn only_multicast_groups_can_be_joined() {
        let sock = bind("0.0.0.0:0").unwrap_or_else(|_| panic!("binds"));
        for not_group in ["127.0.0.1", "10.1.2.3", "::1", "239.1.2.3:5000", "group"] {
            let e = sock.multicast(not_group, true).err().map(reason);
            assert_eq!(e.as_deref(), Some("not a multicast group"), "{not_group}");
        }
    }

    /// Needs a machine whose default interface carries multicast (one
    /// with a network, or a multicast route): the datagram goes out and
    /// comes back through it, as multicast loopback is on.
    #[test]
    fn a_joined_group_brings_its_datagrams() {
        let group = "239.255.71.67";
        let sock = bind("0.0.0.0:0").unwrap_or_else(|_| panic!("binds"));
        sock.multicast(group, true)
            .unwrap_or_else(|f| panic!("joins: {}", reason(f)));
        let port = sock.address.rsplit_once(':').map_or("0", |(_, p)| p);
        let to = format!("{group}:{port}");
        let sender = bind("0.0.0.0:0").unwrap_or_else(|_| panic!("binds"));
        until(&sender, sender.wants_write(), || sender.send_to(b"hi", &to));
        let (data, _) = until(&sock, sock.wants_read(), || sock.recv_from());
        assert_eq!(data, b"hi");
        sock.multicast(group, false)
            .unwrap_or_else(|f| panic!("leaves: {}", reason(f)));
    }
}
