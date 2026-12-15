// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Socket options (spec 14.10, decision 0167): whether a TCP connection
//! sends each write at once, its keepalive, and the multicast groups a
//! UDP socket receives. Sharing a port is chosen while listening
//! (`listen.rs`).

use super::{NetFail, Shared, Socket, fail_of, tls};
use socket2::{SockRef, TcpKeepalive};
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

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

    /// `net.set_keepalive(conn, idle, interval, count)`: after `idle` seconds
    /// with nothing received, a probe every `interval` seconds, and the
    /// connection dropped after `count` with no answer. `std/net.kav`
    /// checks the values. It does nothing on a QUIC connection, which
    /// has keep-alive of its own, or on a closed one.
    pub fn set_keepalive(&self, idle: u64, interval: u64, count: u32) -> Result<(), NetFail> {
        let keepalive = TcpKeepalive::new()
            .with_time(Duration::from_secs(idle))
            .with_interval(Duration::from_secs(interval))
            .with_retries(count);
        self.with(|s| match s {
            Socket::Stream(st) => SockRef::from(&*st).set_tcp_keepalive(&keepalive),
            Socket::Tls(t) => SockRef::from(&*tls::socket(t)).set_tcp_keepalive(&keepalive),
            _ => Ok(()),
        })
        .map_err(fail_of)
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
    /// multicast address, without a port, of the socket's own family.
    /// Leaving a group it isn't in does nothing (spec 14.10).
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
            if u.local_addr().is_ok_and(|a| a.is_ipv4() != at.is_ipv4()) {
                let (group, want) = match at {
                    IpAddr::V4(_) => ("IPv4", "0.0.0.0"),
                    IpAddr::V6(_) => ("IPv6", "[::]"),
                };
                return Err(NetFail::Failed(format!(
                    "an {group} group needs a socket bound to an {group} address, such as {want}:5000"
                )));
            }
            match (at, join) {
                (IpAddr::V4(g), true) => u.join_multicast_v4(&g, &any).map_err(fail_of),
                (IpAddr::V6(g), true) => u.join_multicast_v6(&g, 0).map_err(fail_of),
                // The system's only complaint: the socket isn't in it.
                (IpAddr::V4(g), false) => {
                    let _ = u.leave_multicast_v4(&g, &any);
                    Ok(())
                }
                (IpAddr::V6(g), false) => {
                    let _ = u.leave_multicast_v6(&g, 0);
                    Ok(())
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::poller::{Ready, Want, wait_alone};
    use super::super::{NetFail, Shared, Socket, Try, bind, connect, listen};
    use socket2::SockRef;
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

    /// What the system says a connection's keepalive is: whether it is
    /// on, its idle time and interval (Windows can't read those back), and
    /// its count.
    type Keepalive = (
        Option<bool>,
        Option<Duration>,
        Option<Duration>,
        Option<u32>,
    );

    fn keepalive_of(s: &Shared) -> Keepalive {
        s.with(|sock| match sock {
            Socket::Stream(st) => {
                let r = SockRef::from(&*st);
                #[cfg(unix)]
                let times = (r.tcp_keepalive_time().ok(), r.tcp_keepalive_interval().ok());
                #[cfg(windows)]
                let times = (Some(Duration::from_secs(30)), Some(Duration::from_secs(10)));
                let count = r.tcp_keepalive_retries().ok();
                (r.keepalive().ok(), times.0, times.1, count)
            }
            _ => (None, None, None, None),
        })
    }

    #[test]
    fn keepalive_is_set_on_connections_made_and_accepted() {
        let (client, server) = pair();
        let (secs30, secs10) = (Duration::from_secs(30), Duration::from_secs(10));
        for s in [&client, &server] {
            assert_eq!(keepalive_of(s).0, Some(false), "off until set");
            s.set_keepalive(30, 10, 3)
                .unwrap_or_else(|f| panic!("{}", reason(f)));
            let set = (Some(true), Some(secs30), Some(secs10), Some(3));
            assert_eq!(keepalive_of(s), set);
        }
        client.close();
        assert!(
            client.set_keepalive(30, 10, 3).is_ok(),
            "closed: nothing to set"
        );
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

    /// An IPv6 group on an IPv4 socket is refused before the system is
    /// asked, and leaving a group never joined does nothing.
    #[test]
    fn groups_are_of_the_sockets_family() {
        let sock = bind("0.0.0.0:0").unwrap_or_else(|_| panic!("binds"));
        for join in [true, false] {
            let e = sock.multicast("ff02::1", join).err().map(reason);
            let want = "an IPv6 group needs a socket bound to an IPv6 address, such as [::]:5000";
            assert_eq!(e.as_deref(), Some(want));
        }
        assert!(sock.multicast("239.1.2.3", false).is_ok());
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
