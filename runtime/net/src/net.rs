// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! TCP and Unix sockets (spec 14.10, `net/unix.rs`), the same for the
//! interpreter and native code. Each operation is tried without
//! blocking. When it can't go on yet, the caller waits through the
//! scheduler, so other tasks run (spec 9.7) and a cancelled task stops
//! (9.6), then tries again: a TCP or UDP socket
//! wakes it when the system says it is ready (`net/poller.rs`, decision
//! 0046), or on Windows when its overlapped read or write finished
//! (`net/iocp.rs`, decision 0159); QUIC tries again after a short sleep
//! (`backoff`).
//! Connecting, which may also look the name up and do a TLS handshake
//! (`net/tls.rs`, decision 0021), runs on a helper thread that the
//! caller polls the same way. QUIC connections (`net/quic.rs`, decision
//! 0022) carry streams instead of one byte stream; a QUIC listener's
//! connections share its UDP socket.

pub mod cert;
mod connect;
#[cfg(windows)]
mod iocp;
mod listen;
mod options;
pub mod poller;
mod quic;
mod race;
mod ready;
mod sendfile;
mod tls;
mod udp_batch;
mod unix;
mod upgrade;
mod writing;

pub use connect::{Connecting, connect, connect_quic, connect_tls};
pub use listen::{bind, listen, listen_quic, listen_tls};
pub use tls::ClientTls;
pub use udp_batch::{BATCH, udp_address};
pub use unix::{connect_unix, listen_unix};
pub use upgrade::{accept_tls, start_tls};
pub use writing::Writing;

use std::io::{ErrorKind, Write};
use std::sync::Mutex;
use std::time::Duration;

/// How long a network wait may take before it fails with `TimedOut`
/// (all but `accept`).
pub const DEADLINE: Duration = Duration::from_secs(30);

/// The most `read` gives at a time.
const READ_SIZE: usize = 64 * 1024;

thread_local! {
    /// Where reads land, made once per thread: a read that finds nothing
    /// yet costs no memory, and one that finds 4 bytes keeps 4, not 64 KB.
    static READ_BUFFER: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Runs `read` on this thread's read buffer, and gives the first `n`
/// bytes it read, as a `Vec` of their own.
fn read_into<T>(read: impl FnOnce(&mut [u8]) -> Try<(usize, T)>) -> Try<(Vec<u8>, T)> {
    READ_BUFFER.with(|b| {
        let mut buf = b.borrow_mut();
        if buf.len() < READ_SIZE {
            buf.resize(READ_SIZE, 0);
        }
        read(&mut buf).map(|(n, extra)| (buf[..n].to_vec(), extra))
    })
}

/// How long to wait before try number `n` (from 0): 1 ms, doubling up to
/// 8 ms.
pub fn backoff(n: u32) -> Duration {
    Duration::from_millis(1 << n.min(3))
}

/// The sockets a task waits on: `mio`'s, which say when they are ready,
/// or on Windows those whose reads and writes complete (decision 0159).
mod sock {
    #[cfg(not(windows))]
    pub(super) use mio::net::{TcpListener, TcpStream, UdpSocket, UnixListener};

    #[cfg(windows)]
    pub(super) use super::iocp::{
        Listener as TcpListener, Listener as UnixListener, Stream as TcpStream, Udp as UdpSocket,
    };
}

enum Socket {
    Listener(sock::TcpListener),
    /// A listener whose connections speak TLS, with its settings and the
    /// handshakes in progress.
    TlsListener(sock::TcpListener, tls::ServerTls, Vec<tls::Handshake>),
    /// A connection: TCP, or a Unix socket's (`unix.rs`), read and
    /// written the same way.
    Stream(sock::TcpStream),
    /// A Unix socket listener, which removes its socket file when it goes.
    UnixListener(Box<unix::Listener>),
    Tls(Box<tls::Stream>),
    Quic(Box<quic::Conn>),
    /// A QUIC listener: its connections share its UDP socket.
    QuicListener(Box<quic::Listener>),
    Udp(sock::UdpSocket),
    Closed,
}

/// A listener or a connection, shared by every copy of its value.
pub struct Shared {
    socket: Mutex<Socket>,
    /// Where it listens, or the other side's address (for errors).
    pub address: String,
    /// Its number with the poller, when the system says when it is ready;
    /// 0 when not. It changes when the socket moves to the queue of the
    /// worker whose task waits on it (`here`).
    token: std::sync::atomic::AtomicUsize,
    /// Whose turn it is to write (`writing.rs`).
    turn: writing::Turn,
    /// One more than its count of events to read (`poller::events_for`)
    /// noted before its last read, when that read found less than it
    /// could take; 0 otherwise. Readiness is edge-triggered, so until
    /// another event the socket has nothing to read, and a read waits
    /// without asking the system (as Tokio does on Linux and macOS).
    #[cfg(not(windows))]
    drained: std::sync::atomic::AtomicU64,
}

impl Drop for Shared {
    fn drop(&mut self) {
        if let Some(n) = self.token() {
            poller::forget(n);
        }
    }
}

impl Shared {
    /// `socket`, registered with the poller when it is plain TCP.
    fn new(mut socket: Socket, address: String) -> Shared {
        let token = match &mut socket {
            Socket::Listener(l) | Socket::TlsListener(l, ..) => poller::register(l),
            Socket::UnixListener(l) => poller::register(&mut l.socket),
            Socket::Stream(s) => poller::register(s),
            Socket::Tls(t) => poller::register(tls::socket(t)),
            Socket::Udp(u) => poller::register(u),
            _ => None,
        };
        Shared {
            socket: Mutex::new(socket),
            address,
            token: std::sync::atomic::AtomicUsize::new(token.unwrap_or(0)),
            turn: writing::Turn::default(),
            #[cfg(not(windows))]
            drained: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// Its number with the poller, if it has one.
    pub fn token(&self) -> Option<usize> {
        Some(self.token.load(std::sync::atomic::Ordering::Acquire)).filter(|n| *n != 0)
    }

    /// How many readiness events it has had (`poller::events`).
    pub fn events(&self) -> u64 {
        self.token().map_or(0, poller::events)
    }

    /// Its number on the queue of this thread's worker. With tasks on all
    /// cores (decision 0049), a socket made by one task and used by
    /// another (a connection accepted by `serve`, read by its handler)
    /// moves to the queue of the worker that waits on it, so its events
    /// wake that worker directly (on Windows, only when it first read or
    /// wrote there: its completions come on that port, `take_events_via`).
    /// A TLS listener stays: its handshakes in progress count under its
    /// number.
    fn here(&self, n: usize) -> usize {
        if poller::is_here(n) {
            return n;
        }
        let moved = self.with(|s| match s {
            Socket::Listener(l) => poller::move_here(l, n),
            Socket::UnixListener(l) => poller::move_here(&mut l.socket, n),
            Socket::Stream(s) => poller::move_here(s, n),
            Socket::Tls(t) => poller::move_here(tls::socket(t), n),
            Socket::Udp(u) => poller::move_here(u, n),
            _ => None,
        });
        match moved {
            Some(m) => {
                self.token.store(m, std::sync::atomic::Ordering::Release);
                // Counted under the old number.
                #[cfg(not(windows))]
                self.drained.store(0, std::sync::atomic::Ordering::Relaxed);
                m
            }
            None => n,
        }
    }
}

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Socket({})", self.address)
    }
}

/// Why a network operation failed: `NetError` (spec 14.10).
pub enum NetFail {
    Refused,
    TimedOut,
    Failed(String),
    /// An address a `uses Net(host:, port:)` doesn't allow (spec 8.1),
    /// found by the engines before the system is asked.
    Denied,
}

/// What one try gave: done, not yet (try again later), or failed.
pub enum Try<T> {
    Done(T),
    Wait,
    Fail(NetFail),
}

impl<T> Try<T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> Try<U> {
        match self {
            Try::Done(v) => Try::Done(f(v)),
            Try::Wait => Try::Wait,
            Try::Fail(e) => Try::Fail(e),
        }
    }
}

fn fail_of(e: std::io::Error) -> NetFail {
    match e.kind() {
        ErrorKind::ConnectionRefused => NetFail::Refused,
        ErrorKind::TimedOut => NetFail::TimedOut,
        _ => NetFail::Failed(e.to_string()),
    }
}

fn attempt<T>(r: std::io::Result<T>) -> Try<T> {
    match r {
        Ok(v) => Try::Done(v),
        Err(e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::Interrupted => {
            Try::Wait
        }
        Err(e) => Try::Fail(fail_of(e)),
    }
}

impl Shared {
    /// One try at `sock.send(data, to)`: the whole datagram, or nothing.
    pub fn send_to(&self, data: &[u8], to: &str) -> Try<()> {
        self.with(|s| match s {
            Socket::Udp(u) => {
                match attempt(listen::address_of(to).and_then(|a| u.send_to(data, a))) {
                    Try::Done(_) => Try::Done(()),
                    Try::Wait => Try::Wait,
                    Try::Fail(f) => Try::Fail(f),
                }
            }
            _ => Try::Fail(NetFail::Failed("not a UDP socket".into())),
        })
    }

    /// One try at `sock.receive()`: a datagram and where it came from.
    pub fn recv_from(&self) -> Try<(Vec<u8>, String)> {
        self.with(|s| match s {
            Socket::Udp(u) => read_into(|buf| {
                match u.recv_from(buf) {
                    // Windows reports a datagram sent earlier to a closed
                    // port here; for UDP that means nothing.
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => Try::Wait,
                    got => attempt(got).map(|(n, from)| (n, from.to_string())),
                }
            }),
            _ => Try::Fail(NetFail::Failed("not a UDP socket".into())),
        })
    }

    fn with<R>(&self, f: impl FnOnce(&mut Socket) -> R) -> R {
        f(&mut self.socket.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// One try at `listener.accept()`. A TLS listener runs the handshake
    /// too, without blocking; a client that fails it, or doesn't finish
    /// it within the deadline, is dropped, and the wait goes on.
    pub fn accept(&self) -> Try<Shared> {
        let token = self.token();
        self.with(|s| match s {
            Socket::Listener(l) => {
                attempt(l.accept()).map(|(s, peer)| listen::tcp_stream(s, peer.to_string()))
            }
            // The program that connected has no path of its own: its
            // address is the listener's (spec 14.10).
            Socket::UnixListener(l) => {
                attempt(l.accept()).map(|s| listen::tcp_stream(s, self.address.clone()))
            }
            Socket::TlsListener(l, config, pending) => {
                listen::tls_accept(l, config, pending, token)
            }
            Socket::QuicListener(l) => l
                .accept()
                .map(|(c, peer)| Shared::new(Socket::Quic(Box::new(c)), peer)),
            _ => Try::Fail(NetFail::Failed("not listening".into())),
        })
    }

    /// Whether a connection begun without blocking (`connect.rs`) is
    /// made: done once it is, failed with the system's reason.
    #[cfg(not(windows))]
    fn connected(&self) -> Try<()> {
        self.with(|s| match s {
            Socket::Stream(st) => match st.take_error() {
                Ok(Some(e)) | Err(e) => Try::Fail(fail_of(e)),
                Ok(None) => match st.peer_addr() {
                    Ok(_) => Try::Done(()),
                    Err(e) if e.kind() == ErrorKind::NotConnected => Try::Wait,
                    Err(e) => Try::Fail(fail_of(e)),
                },
            },
            _ => Try::Fail(NetFail::Failed("connect".into())),
        })
    }

    /// One try at `conn.read()`: `None` once the other side has closed.
    pub fn read(&self) -> Try<Option<Vec<u8>>> {
        self.with(|s| match s {
            // The bytes are in the read's own buffer already.
            #[cfg(windows)]
            Socket::Stream(st) => attempt(st.with_unread(|b| (b.len(), b.to_vec())))
                .map(|bytes| (!bytes.is_empty()).then_some(bytes)),
            #[cfg(not(windows))]
            Socket::Stream(st) => self.read_plain(st),
            // A TLS stream may hold what it read already: it always asks.
            Socket::Tls(t) => read_into(|buf| tls::read(t, buf).map(|n| (n, ())))
                .map(|(bytes, ())| (!bytes.is_empty()).then_some(bytes)),
            _ => Try::Fail(NetFail::Failed("the connection is closed".into())),
        })
    }

    /// One try at reading plain `st`, unless it was emptied and has had
    /// no event to read since (`drained`).
    #[cfg(not(windows))]
    fn read_plain(&self, st: &mut sock::TcpStream) -> Try<Option<Vec<u8>>> {
        use std::io::Read;
        use std::sync::atomic::Ordering::Relaxed;
        let token = self.token();
        let drained = self.drained.load(Relaxed);
        if let Some(n) = token
            && drained != 0
            && poller::no_read_since(n, drained - 1)
        {
            return Try::Wait;
        }
        let reads = token.map_or(0, |n| poller::events_for(n, poller::Want::Read));
        let tried = read_into(|buf| attempt(st.read(buf)).map(|n| (n, buf.len())));
        let emptied = matches!(tried, Try::Done((ref b, len)) if !b.is_empty() && b.len() < len);
        self.drained
            .store(if emptied { reads + 1 } else { 0 }, Relaxed);
        tried.map(|(bytes, _)| (!bytes.is_empty()).then_some(bytes))
    }

    /// One try at sending the rest of `data`, from `sent`; done when all
    /// of it is sent. Only for the write whose turn it is (`Writing`).
    fn write(&self, data: &[u8], sent: &mut usize) -> Try<()> {
        self.with(|s| match s {
            Socket::Stream(st) => loop {
                if *sent >= data.len() {
                    return Try::Done(());
                }
                match attempt(st.write(&data[*sent..])) {
                    Try::Done(n) => *sent += n,
                    Try::Wait => return Try::Wait,
                    Try::Fail(f) => return Try::Fail(f),
                }
            },
            Socket::Tls(t) => tls::write(t, data, sent),
            _ => Try::Fail(NetFail::Failed("the connection is closed".into())),
        })
    }

    /// `conn.client_cert()`: the names of the certificate a client showed
    /// this server (mutual TLS), if it showed one.
    pub fn client_cert(&self) -> Option<cert::CertNames> {
        self.with(|s| match s {
            Socket::Tls(t) => tls::client_cert(t).and_then(|der| cert::names(&der)),
            Socket::Quic(q) => q.peer_cert(true).and_then(|der| cert::names(&der)),
            _ => None,
        })
    }

    /// `conn.peer_certificate()`: the other side's TLS certificate, as
    /// DER, for channel binding (SCRAM's `tls-server-end-point`).
    pub fn peer_certificate(&self) -> Option<Vec<u8>> {
        self.with(|s| match s {
            Socket::Tls(t) => tls::peer_cert(t),
            Socket::Quic(q) => q.peer_cert(false),
            _ => None,
        })
    }

    /// `conn.protocol()`: what TLS agreed to speak (ALPN), if anything.
    pub fn protocol(&self) -> Option<String> {
        self.with(|s| match s {
            Socket::Tls(t) => tls::protocol(t),
            Socket::Quic(q) => q.protocol(),
            _ => None,
        })
    }

    /// `conn.close()`.
    pub fn close(&self) {
        self.with(|s| {
            match s {
                Socket::Tls(t) => tls::close(t),
                Socket::Quic(q) => q.close(),
                _ => {}
            }
            *s = Socket::Closed;
        });
    }

    fn quic<T>(&self, f: impl FnOnce(&mut quic::Conn) -> Try<T>) -> Try<T> {
        self.with(|s| match s {
            Socket::Quic(q) => f(q),
            _ => Try::Fail(NetFail::Failed("not a QUIC connection".into())),
        })
    }

    /// One try at `conn.open_stream(two_way)` (QUIC): the new stream's
    /// number.
    pub fn open_stream(&self, two_way: bool) -> Try<u64> {
        self.quic(|q| q.open(two_way))
    }

    /// One try at `conn.write_stream(stream, data, done)` (QUIC), from
    /// `sent`; done when all of it is sent.
    pub fn write_stream(&self, stream: u64, data: &[u8], sent: &mut usize, done: bool) -> Try<()> {
        self.quic(|q| q.write(stream, data, sent, done))
    }

    /// One try at `conn.read_stream(stream)` (QUIC): `None` once the other
    /// side has ended the stream.
    pub fn read_stream(&self, stream: u64) -> Try<Option<Vec<u8>>> {
        self.quic(|q| q.read(stream))
    }

    /// One try at `conn.accept_stream()` (QUIC): the next two-way stream
    /// the other side opened, or `None` once the connection has ended.
    pub fn accept_stream(&self) -> Try<Option<u64>> {
        self.quic(|q| q.accept_stream())
    }
}

thread_local! {
    /// The deadline of this thread's next network op, from `.timeout(d)`
    /// (native code). Kept here, not in the native runtime, so its code
    /// stays with the network's (decision 0024).
    static NEXT: std::cell::Cell<Option<Duration>> = const { std::cell::Cell::new(None) };
}

/// The next network op on this thread waits at most `d`.
pub fn set_next_deadline(d: Duration) {
    NEXT.with(|n| n.set(Some(d)));
}

/// The deadline set for this op, if any; it applies once.
pub fn take_next_deadline() -> Option<Duration> {
    NEXT.with(std::cell::Cell::take)
}

#[cfg(test)]
mod tests;
