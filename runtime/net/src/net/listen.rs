// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Listening (spec 14.10): TCP listeners, plain and TLS, QUIC listeners
//! and UDP sockets, made the same on every system; accepting with a TLS
//! handshake that doesn't block.

use super::{DEADLINE, NetFail, Shared, Socket, Try, fail_of, poller, quic, sock, tls};
use std::io::ErrorKind;
use std::net::{ToSocketAddrs, UdpSocket};
use std::sync::Mutex;

/// One try at a TLS listener's `accept`: new clients join the handshakes
/// in progress, under the listener's number (`token`), so any of them
/// moving on wakes the task in `accept`; the first one finished is the
/// connection.
pub(super) fn tls_accept(
    l: &mut sock::TcpListener,
    config: &tls::ServerTls,
    pending: &mut Vec<tls::Handshake>,
    token: Option<usize>,
) -> Try<Shared> {
    loop {
        match l.accept() {
            Ok((s, peer)) => {
                let _ = s.set_nodelay(true);
                if let Ok(mut h) = tls::start(s, config, peer.to_string())
                    && token.is_none_or(|n| poller::register_as(h.socket(), n))
                {
                    pending.push(h);
                }
            }
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => break,
            Err(e) if pending.is_empty() => return Try::Fail(fail_of(e)),
            Err(_) => break,
        }
    }
    let mut i = 0;
    while i < pending.len() {
        match pending[i].step() {
            Try::Done(()) => {
                let mut h = pending.remove(i);
                let token = token.and_then(|n| poller::move_to_own(h.socket(), n));
                let address = h.peer.clone();
                return Try::Done(Shared {
                    socket: Mutex::new(Socket::Tls(Box::new(h.finished()))),
                    address,
                    token: std::sync::atomic::AtomicUsize::new(token.unwrap_or(0)),
                    turn: super::writing::Turn::default(),
                    #[cfg(not(windows))]
                    drained: std::sync::atomic::AtomicU64::new(0),
                });
            }
            Try::Wait if pending[i].started.elapsed() < DEADLINE => i += 1,
            // Failed, or too slow: dropped.
            _ => drop(pending.remove(i)),
        }
    }
    Try::Wait
}

pub(super) fn tcp_stream(s: sock::TcpStream, address: String) -> Shared {
    let _ = s.set_nodelay(true);
    Shared::new(Socket::Stream(s), address)
}

/// `net.listen(address, reuse_port)`.
pub fn listen(address: &str, reuse_port: bool) -> Result<Shared, NetFail> {
    // Windows has no SO_REUSEPORT; its SO_REUSEADDR would let a second
    // listener take the port without spreading connections (decision 0167).
    if reuse_port && cfg!(windows) {
        return Err(NetFail::Failed(
            "`reuse_port` needs Linux or macOS: Windows has no SO_REUSEPORT".into(),
        ));
    }
    let (l, address) = bind_listener(address, reuse_port).map_err(fail_of)?;
    Ok(Shared::new(Socket::Listener(l), address))
}

/// A listening socket at `address`, and the address it got; with
/// `reuse_port`, others may listen there too (SO_REUSEPORT, decision
/// 0167). Connections not accepted yet wait in the longest queue the
/// system allows (decision 0079): Rust's `bind` asks for 128 places, and
/// the system drops those past it, which try again only after a second
/// or more.
pub(super) fn bind_listener(
    address: &str,
    reuse_port: bool,
) -> std::io::Result<(sock::TcpListener, String)> {
    use socket2::{Domain, Protocol, Socket as Raw, Type};
    let at = address_of(address)?;
    let raw = Raw::new(Domain::for_address(at), Type::STREAM, Some(Protocol::TCP))?;
    // As Rust's `bind` does: a port can be listened on again at once.
    #[cfg(unix)]
    raw.set_reuse_address(true)?;
    #[cfg(unix)]
    if reuse_port {
        raw.set_reuse_port(true)?;
    }
    #[cfg(windows)]
    let _ = reuse_port;
    raw.bind(&at.into())?;
    raw.listen(i32::MAX)?;
    raw.set_nonblocking(true)?;
    let l = std::net::TcpListener::from(raw);
    let address = l
        .local_addr()
        .map_or(address.to_string(), |a| a.to_string());
    Ok((sock::TcpListener::from_std(l), address))
}

/// The address `to` names (`host:port`), looked up when it is a name.
pub(super) fn address_of(to: &str) -> std::io::Result<std::net::SocketAddr> {
    to.to_socket_addrs()?
        .next()
        .ok_or_else(|| std::io::Error::new(ErrorKind::NotFound, "no such host"))
}

/// `net.bind(address)`: a UDP socket.
pub fn bind(address: &str) -> Result<Shared, NetFail> {
    let u = UdpSocket::bind(address).map_err(fail_of)?;
    u.set_nonblocking(true).map_err(fail_of)?;
    let address = u
        .local_addr()
        .map_or(address.to_string(), |a| a.to_string());
    Ok(Shared::new(
        Socket::Udp(sock::UdpSocket::from_std(u)),
        address,
    ))
}

/// `net.listen_tls(address, cert, key, protocols, clients)`.
pub fn listen_tls(
    address: &str,
    cert: &str,
    key: &str,
    protocols: &[String],
    clients: &str,
) -> Result<Shared, NetFail> {
    let config = tls::server_config(cert, key, protocols, clients)?;
    let (l, address) = bind_listener(address, false).map_err(fail_of)?;
    Ok(Shared::new(
        Socket::TlsListener(l, config, Vec::new()),
        address,
    ))
}

/// `net.listen_quic(address, cert, key, protocols, clients)` (decision
/// 0022).
pub fn listen_quic(
    address: &str,
    cert: &str,
    key: &str,
    protocols: &[String],
    clients: &str,
) -> Result<Shared, NetFail> {
    let (l, address) = quic::listen(address, cert, key, protocols, clients)?;
    Ok(Shared::new(Socket::QuicListener(Box::new(l)), address))
}
