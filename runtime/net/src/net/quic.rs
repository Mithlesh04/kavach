// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! QUIC connections (decision 0022): `quinn-proto`'s state machine, with
//! no I/O of its own, driven by a UDP socket and the caller's
//! try-and-wait loop, as TCP is. A client's connection has a socket of
//! its own; a server's connections share their listener's
//! (`quic/listen.rs`). Every try first "pumps" the socket: it takes in
//! the datagrams that arrived, each for its connection, runs the timers
//! that are due and sends what the connections have to send. TLS 1.3
//! runs inside QUIC, checked against the roots `tls.rs` uses.

mod listen;

pub(super) use listen::{Listener, listen};

use super::race::race;
use super::{ClientTls, DEADLINE, NetFail, Try, fail_of};
use bytes::{Bytes, BytesMut};
use quinn_proto::crypto::rustls::QuicClientConfig;
use quinn_proto::{
    ClientConfig, Connection, ConnectionHandle, DatagramEvent, Dir, Endpoint, EndpointConfig,
    Event, Incoming, ReadError, StreamId, VarInt, WriteError,
};
use std::collections::{HashMap, VecDeque};
use std::io::ErrorKind;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The largest datagram taken in.
const DATAGRAM: usize = 64 * 1024;

/// The most connections one listener keeps, handshakes included; a client
/// past it is refused.
const MOST_LINKS: usize = 100_000;

/// One UDP socket, the QUIC endpoint on it and its connections.
pub(super) struct Place {
    socket: UdpSocket,
    endpoint: Endpoint,
    links: HashMap<ConnectionHandle, Link>,
    /// A server's connections whose handshake finished, for `accept`.
    arrived: VecDeque<ConnectionHandle>,
    /// Whether new connections are taken: a listener still open.
    listening: bool,
}

/// One connection, and what the program knows of it.
struct Link {
    conn: Connection,
    /// The streams in use, by the number the program knows them by.
    streams: HashMap<u64, Stream>,
    /// Why the connection ended, once it has.
    lost: Option<String>,
    /// Whether the program has it: a server's connection is the
    /// program's once accepted, a client's from the start.
    accepted: bool,
    /// Whether the program let it go: forgotten once it has drained.
    let_go: bool,
}

#[derive(Clone, Copy)]
struct Stream {
    id: StreamId,
    /// The other side ended it: `quinn-proto` forgets such a stream once
    /// read to the end, but the program still reads `none` there.
    ended: bool,
    /// This side ended it.
    sent: bool,
}

impl Link {
    fn new(conn: Connection, accepted: bool) -> Link {
        Link {
            conn,
            streams: HashMap::new(),
            lost: None,
            accepted,
            let_go: false,
        }
    }

    /// Fails once the connection has ended.
    fn alive(&self) -> Result<(), NetFail> {
        match &self.lost {
            Some(why) => Err(NetFail::Failed(why.clone())),
            None => Ok(()),
        }
    }

    fn stream(&self, n: u64) -> Result<Stream, NetFail> {
        let s = self.streams.get(&n).copied();
        s.ok_or_else(|| NetFail::Failed(format!("no stream {n}")))
    }

    /// Notes that stream `n` ended on one side (`sent`: this one); one
    /// ended on both is forgotten, so a long connection keeps no list of
    /// every stream it had.
    fn ended(&mut self, n: u64, sent: bool) {
        if let Some(s) = self.streams.get_mut(&n) {
            if sent {
                s.sent = true;
            } else {
                s.ended = true;
            }
            if s.sent && s.ended {
                self.streams.remove(&n);
            }
        }
    }
}

fn lock(place: &Mutex<Place>) -> MutexGuard<'_, Place> {
    place.lock().unwrap_or_else(|e| e.into_inner())
}

fn send(socket: &UdpSocket, data: &[u8], to: SocketAddr) {
    let _ = socket.send_to(data, to);
}

impl Place {
    fn new(socket: UdpSocket, endpoint: Endpoint, listening: bool) -> Place {
        Place {
            socket,
            endpoint,
            links: HashMap::new(),
            arrived: VecDeque::new(),
            listening,
        }
    }

    /// Takes in what arrived, runs the timers that are due, and sends what
    /// the connections have to send.
    fn pump(&mut self) {
        let now = Instant::now();
        let mut buf = vec![0u8; DATAGRAM];
        loop {
            let (n, from) = match self.socket.recv_from(&mut buf) {
                Ok(got) => got,
                // A datagram sent earlier to a closed port (Windows).
                Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                Err(_) => break,
            };
            let mut response = Vec::new();
            let data = BytesMut::from(&buf[..n]);
            let event = self
                .endpoint
                .handle(now, from, None, None, data, &mut response);
            match event {
                Some(DatagramEvent::ConnectionEvent(h, e)) => {
                    if let Some(l) = self.links.get_mut(&h) {
                        l.conn.handle_event(e);
                    }
                }
                Some(DatagramEvent::NewConnection(incoming)) => self.arrive(incoming, now),
                Some(DatagramEvent::Response(t)) => {
                    send(&self.socket, &response[..t.size], t.destination);
                }
                None => {}
            }
        }
        let handles: Vec<ConnectionHandle> = self.links.keys().copied().collect();
        for h in handles {
            self.step(h, now);
        }
        self.links.retain(|_, l| !(l.let_go && l.conn.is_drained()));
    }

    /// A client starting a connection: taken while listening, refused
    /// otherwise.
    fn arrive(&mut self, incoming: Incoming, now: Instant) {
        let mut out = Vec::new();
        if !self.listening || self.links.len() >= MOST_LINKS {
            let t = self.endpoint.refuse(incoming, &mut out);
            send(&self.socket, &out[..t.size], t.destination);
            return;
        }
        match self.endpoint.accept(incoming, now, &mut out, None) {
            Ok((h, conn)) => {
                self.links.insert(h, Link::new(conn, false));
            }
            Err(e) => {
                if let Some(t) = e.response {
                    send(&self.socket, &out[..t.size], t.destination);
                }
            }
        }
    }

    /// Runs connection `h`'s timers and events, and sends what it has to.
    fn step(&mut self, h: ConnectionHandle, now: Instant) {
        let Some(l) = self.links.get_mut(&h) else {
            return;
        };
        if l.conn.poll_timeout().is_some_and(|t| t <= now) {
            l.conn.handle_timeout(now);
        }
        while let Some(e) = l.conn.poll_endpoint_events() {
            if let Some(back) = self.endpoint.handle_event(h, e) {
                l.conn.handle_event(back);
            }
        }
        while let Some(e) = l.conn.poll() {
            match e {
                Event::ConnectionLost { reason } => l.lost = Some(reason.to_string()),
                Event::Connected if !l.accepted => self.arrived.push_back(h),
                _ => {}
            }
        }
        let mut out = Vec::new();
        while let Some(t) = l.conn.poll_transmit(now, 1, &mut out) {
            send(&self.socket, &out[..t.size], t.destination);
            out.clear();
        }
    }
}

/// A connection the program holds: a client's, or one a listener
/// accepted.
pub(crate) struct Conn {
    place: Arc<Mutex<Place>>,
    handle: ConnectionHandle,
}

/// Connects to `address` (`host:port`), checking the certificate against
/// `host` and the built-in roots and those `extra` adds, showing its
/// certificate when it has one (mutual TLS), and offering `protocols`
/// (ALPN); waits for the handshake.
pub(super) fn connect(
    address: &str,
    protocols: &[String],
    extra: &ClientTls,
) -> Result<Conn, NetFail> {
    let addrs: Vec<SocketAddr> = address.to_socket_addrs().map_err(fail_of)?.collect();
    let tls = super::tls::quic_config(protocols, extra)?;
    let crypto = QuicClientConfig::try_from(tls).map_err(|e| NetFail::Failed(e.to_string()))?;
    let config = ClientConfig::new(Arc::new(crypto));
    let host = address.rsplit_once(':').map_or(address, |(h, _)| h);
    let host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    race(&addrs, DEADLINE, move |to, left| {
        connect_to(to, &host, config.clone(), left)
    })?
}

/// A connection to `remote`, whose certificate names `host`, made within
/// `left`. The inner result is what the server there answered: a server
/// that isn't trusted has answered, so no other address is tried.
fn connect_to(
    remote: SocketAddr,
    host: &str,
    config: ClientConfig,
    left: Duration,
) -> Result<Result<Conn, NetFail>, NetFail> {
    let local = if remote.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = UdpSocket::bind(local).map_err(fail_of)?;
    socket.set_nonblocking(true).map_err(fail_of)?;
    let mut endpoint = Endpoint::new(Arc::new(EndpointConfig::default()), None, true, None);
    let (handle, conn) = endpoint
        .connect(Instant::now(), config, remote, host)
        .map_err(|e| NetFail::Failed(e.to_string()))?;
    let mut place = Place::new(socket, endpoint, false);
    place.links.insert(handle, Link::new(conn, true));
    let c = Conn {
        place: Arc::new(Mutex::new(place)),
        handle,
    };
    let started = Instant::now();
    loop {
        let handshaking = c.with(|l| match l.alive() {
            Err(f) => Try::Fail(f),
            Ok(()) => Try::Done(l.conn.is_handshaking()),
        });
        match handshaking {
            Try::Done(false) => return Ok(Ok(c)),
            Try::Fail(f) => return Ok(Err(f)),
            _ if started.elapsed() > left => return Err(NetFail::TimedOut),
            _ => std::thread::sleep(super::backoff(1)),
        }
    }
}

impl Conn {
    /// Pumps the socket, runs `f` on this connection, and sends what it
    /// gave the connection to send.
    fn with<T>(&self, f: impl FnOnce(&mut Link) -> Try<T>) -> Try<T> {
        let mut p = lock(&self.place);
        p.pump();
        let Some(l) = p.links.get_mut(&self.handle) else {
            return Try::Fail(NetFail::Failed("the connection is closed".into()));
        };
        let got = f(l);
        p.step(self.handle, Instant::now());
        got
    }

    /// One try at opening a stream: two-way, or only for sending.
    pub(super) fn open(&mut self, two_way: bool) -> Try<u64> {
        self.with(|l| {
            if let Err(f) = l.alive() {
                return Try::Fail(f);
            }
            let dir = if two_way { Dir::Bi } else { Dir::Uni };
            match l.conn.streams().open(dir) {
                Some(id) => {
                    let n = u64::from(id);
                    // A stream only for sending has nothing to read.
                    let (ended, sent) = (!two_way, false);
                    l.streams.insert(n, Stream { id, ended, sent });
                    Try::Done(n)
                }
                // The other side's limit on open streams: wait for room.
                None => Try::Wait,
            }
        })
    }

    /// One try at taking the next two-way stream the other side opened;
    /// `None` once the connection has ended.
    pub(super) fn accept_stream(&mut self) -> Try<Option<u64>> {
        self.with(|l| match l.conn.streams().accept(Dir::Bi) {
            Some(id) => {
                let n = u64::from(id);
                let (ended, sent) = (false, false);
                l.streams.insert(n, Stream { id, ended, sent });
                Try::Done(Some(n))
            }
            None if l.lost.is_some() || l.conn.is_closed() => Try::Done(None),
            None => Try::Wait,
        })
    }

    /// One try at sending the rest of `data` (from `sent`) on stream `n`,
    /// then ending its sending side when `done`.
    pub(super) fn write(&mut self, n: u64, data: &[u8], sent: &mut usize, done: bool) -> Try<()> {
        self.with(|l| {
            let id = match l.alive().and_then(|_| l.stream(n)) {
                Ok(s) => s.id,
                Err(f) => return Try::Fail(f),
            };
            while *sent < data.len() {
                match l.conn.send_stream(id).write(&data[*sent..]) {
                    Ok(k) => *sent += k,
                    Err(WriteError::Blocked) => return Try::Wait,
                    Err(e) => return Try::Fail(NetFail::Failed(e.to_string())),
                }
            }
            if done {
                if let Err(e) = l.conn.send_stream(id).finish() {
                    return Try::Fail(NetFail::Failed(e.to_string()));
                }
                l.ended(n, true);
            }
            Try::Done(())
        })
    }

    /// One try at reading stream `n`: what arrived, or `None` once the
    /// other side has ended the stream.
    pub(super) fn read(&mut self, n: u64) -> Try<Option<Vec<u8>>> {
        self.with(|l| {
            let s = match l.stream(n) {
                Ok(s) => s,
                Err(f) => return Try::Fail(f),
            };
            if s.ended {
                l.ended(n, false);
                return Try::Done(None);
            }
            let mut recv = l.conn.recv_stream(s.id);
            let mut chunks = match recv.read(true) {
                Ok(c) => c,
                Err(e) => return Try::Fail(NetFail::Failed(e.to_string())),
            };
            let mut got = Vec::new();
            let ended = loop {
                match chunks.next(usize::MAX) {
                    Ok(Some(chunk)) => got.extend_from_slice(&chunk.bytes),
                    Ok(None) => break true,
                    Err(ReadError::Blocked) => break false,
                    Err(ReadError::Reset(code)) => {
                        let _ = chunks.finalize();
                        let why = format!("the stream was reset ({code})");
                        return Try::Fail(NetFail::Failed(why));
                    }
                }
            };
            let _ = chunks.finalize();
            if ended && let Some(s) = l.streams.get_mut(&n) {
                s.ended = true;
            }
            match (got.is_empty(), ended) {
                (false, _) => Try::Done(Some(got)),
                (true, true) => {
                    l.ended(n, false);
                    Try::Done(None)
                }
                (true, false) => match l.alive() {
                    Ok(()) => Try::Wait,
                    Err(f) => Try::Fail(f),
                },
            }
        })
    }

    /// The other side's certificate, as DER: the server's on a client,
    /// the client's (mutual TLS) on a server; `client` asks only for a
    /// client's, on a server's connection.
    pub(super) fn peer_cert(&self, client: bool) -> Option<Vec<u8>> {
        let p = lock(&self.place);
        let l = p.links.get(&self.handle)?;
        if client && !l.conn.side().is_server() {
            return None;
        }
        let certs = l.conn.crypto_session().peer_identity()?;
        let certs = certs
            .downcast::<Vec<rustls::pki_types::CertificateDer<'static>>>()
            .ok()?;
        Some(certs.first()?.as_ref().to_vec())
    }

    /// The protocol the two sides agreed on (ALPN).
    pub(super) fn protocol(&self) -> Option<String> {
        let p = lock(&self.place);
        let l = p.links.get(&self.handle)?;
        let data = l.conn.crypto_session().handshake_data()?;
        let data = data
            .downcast::<quinn_proto::crypto::rustls::HandshakeData>()
            .ok()?;
        data.protocol
            .map(|p| String::from_utf8_lossy(&p).into_owned())
    }

    pub(super) fn close(&mut self) {
        let _ = self.with(|l| {
            l.conn
                .close(Instant::now(), VarInt::from_u32(0), Bytes::new());
            Try::Done(())
        });
    }
}

impl Drop for Conn {
    /// Closes the connection if the program didn't; a server's is
    /// forgotten once it has drained.
    fn drop(&mut self) {
        let mut p = lock(&self.place);
        if let Some(l) = p.links.get_mut(&self.handle) {
            l.conn
                .close(Instant::now(), VarInt::from_u32(0), Bytes::new());
            l.let_go = true;
        }
        p.step(self.handle, Instant::now());
    }
}

#[cfg(test)]
mod tests;
