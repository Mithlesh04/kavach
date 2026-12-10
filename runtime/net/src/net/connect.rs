// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Connecting (spec 14.10): looking the name up, connecting and the TLS
//! or QUIC handshake run on a helper thread. When it is done, the helper
//! wakes the task waiting for it (decision 0046), and interrupts the
//! readiness queue in case the scheduler's thread waits on it. A plain
//! TCP connection to an address given as numbers needs no lookup or
//! handshake: outside Windows it connects without blocking, on the
//! readiness queue, with no helper thread.

use super::poller::{self, Ready, Waits, Waker};
use super::{ClientTls, DEADLINE, NetFail, Shared, Socket, Try, fail_of, quic, sock, tls};
use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// `net.connect(address)` or `net.connect_tls(address)` in progress, on
/// a helper thread.
pub struct Connecting {
    how: How,
    address: String,
}

enum How {
    Helper {
        done: mpsc::Receiver<Result<Socket, NetFail>>,
        /// Whether the helper has finished, and the waker of a task
        /// waiting.
        notice: Arc<Mutex<(bool, Option<Waker>)>>,
    },
    /// Connecting without blocking, the socket on the readiness queue,
    /// which says when it is connected (writable) or failed. Taken out
    /// when it is.
    #[cfg(not(windows))]
    Queue(Mutex<Option<Shared>>),
}

pub fn connect(address: &str) -> Connecting {
    #[cfg(not(windows))]
    if let Ok(to) = address.parse::<SocketAddr>() {
        return on_queue(address, to);
    }
    connect_with(address, None)
}

/// `net.connect(address)` to `to`, an address given as numbers: begun
/// without blocking, on the readiness queue.
#[cfg(not(windows))]
fn on_queue(address: &str, to: SocketAddr) -> Connecting {
    let how = match sock::TcpStream::connect(to) {
        Ok(s) => How::Queue(Mutex::new(Some(super::listen::tcp_stream(
            s,
            address.to_string(),
        )))),
        Err(e) => {
            let (send, done) = mpsc::channel();
            let _ = send.send(Err(fail_of(e)));
            let notice = Arc::new(Mutex::new((true, None)));
            How::Helper { done, notice }
        }
    };
    Connecting {
        how,
        address: address.to_string(),
    }
}

/// `net.connect_tls(address, protocols, …)`: TLS, the certificate checked
/// against the host name in `address`, offering `protocols` (ALPN), with
/// `extra` roots and a client certificate when given.
pub fn connect_tls(address: &str, protocols: &[String], extra: &ClientTls) -> Connecting {
    connect_with(address, Some((protocols.to_vec(), extra.clone())))
}

/// `net.connect_quic(address, protocols, …)`: QUIC with TLS 1.3,
/// checked like `connect_tls`, with `extra` roots and a client
/// certificate when given, offering `protocols` (ALPN, decision 0022).
pub fn connect_quic(address: &str, protocols: &[String], extra: &ClientTls) -> Connecting {
    let (to, protocols, extra) = (address.to_string(), protocols.to_vec(), extra.clone());
    on_helper(address, move || {
        quic::connect(&to, &protocols, &extra).map(|q| Socket::Quic(Box::new(q)))
    })
}

/// Connects, with TLS when `tls` holds the protocols to offer and the
/// client's settings.
fn connect_with(address: &str, tls: Option<(Vec<String>, ClientTls)>) -> Connecting {
    let to = address.to_string();
    on_helper(address, move || {
        let tcp = to.to_socket_addrs().map_err(fail_of).and_then(|addrs| {
            let addrs: Vec<SocketAddr> = addrs.collect();
            if addrs.is_empty() {
                return Err(NetFail::Failed("no such host".into()));
            }
            connect_any(&addrs, DEADLINE).map_err(fail_of)
        });
        tcp.and_then(|s| {
            // Every TCP connection sends each write at once (decision 0167).
            let _ = s.set_nodelay(true);
            let Some((protocols, extra)) = &tls else {
                s.set_nonblocking(true).map_err(fail_of)?;
                return Ok(Socket::Stream(sock::TcpStream::from_std(s)));
            };
            let host = to.rsplit_once(':').map_or(to.as_str(), |(h, _)| h);
            Ok(Socket::Tls(Box::new(tls::handshake(
                s, host, protocols, extra,
            )?)))
        })
    })
}

/// Connects to the first of `addrs` that answers, in the order the
/// resolver gave them (spec 14.10): a name may have an IPv6 address the
/// machine can't reach before an IPv4 one it can. Each try gets an equal
/// share of what is left of `budget`. When none answers, the last error.
fn connect_any(addrs: &[SocketAddr], budget: Duration) -> io::Result<TcpStream> {
    let started = Instant::now();
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no such host");
    for (i, a) in addrs.iter().enumerate() {
        let left = budget.saturating_sub(started.elapsed());
        let tries_left = u32::try_from(addrs.len() - i).unwrap_or(u32::MAX);
        let share = left / tries_left;
        if share.is_zero() {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        match TcpStream::connect_timeout(a, share) {
            Ok(s) => return Ok(s),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Runs `work` on a helper thread, which wakes the waiting task when done.
pub(super) fn on_helper(
    address: &str,
    work: impl FnOnce() -> Result<Socket, NetFail> + Send + 'static,
) -> Connecting {
    let (send, done) = mpsc::channel();
    let notice = Arc::new(Mutex::new((false, None)));
    let told = Arc::clone(&notice);
    std::thread::spawn(move || {
        let _ = send.send(work());
        let waker: Option<Waker> = {
            let mut n = told.lock().unwrap_or_else(|e| e.into_inner());
            n.0 = true;
            n.1.take()
        };
        if let Some(wake) = waker {
            wake();
            poller::interrupt();
        }
    });
    Connecting {
        how: How::Helper { done, notice },
        address: address.to_string(),
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Connecting {
    /// One look at whether connecting has finished.
    pub fn poll(&self) -> Try<Shared> {
        match &self.how {
            How::Helper { done, .. } => match done.try_recv() {
                Ok(Ok(socket)) => Try::Done(Shared::new(socket, self.address.clone())),
                Ok(Err(f)) => Try::Fail(f),
                Err(mpsc::TryRecvError::Empty) => Try::Wait,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Try::Fail(NetFail::Failed("connect".into()))
                }
            },
            #[cfg(not(windows))]
            How::Queue(slot) => {
                let mut slot = lock(slot);
                match slot.as_ref().map(Shared::connected) {
                    Some(Try::Done(())) => slot.take().map_or(Try::Wait, Try::Done),
                    Some(Try::Wait) => Try::Wait,
                    Some(Try::Fail(f)) => Try::Fail(f),
                    None => Try::Fail(NetFail::Failed("connect".into())),
                }
            }
        }
    }
}

impl Ready for Connecting {
    fn events(&self) -> u64 {
        match &self.how {
            How::Helper { notice, .. } => u64::from(lock(notice).0),
            #[cfg(not(windows))]
            How::Queue(slot) => lock(slot).as_ref().map_or(0, Shared::events),
        }
    }

    fn on_event(&self, seen: u64, wake: Waker) -> bool {
        match &self.how {
            How::Helper { notice, .. } => {
                let mut n = lock(notice);
                if u64::from(n.0) != seen {
                    return false;
                }
                n.1 = Some(wake);
                true
            }
            #[cfg(not(windows))]
            How::Queue(slot) => (lock(slot).as_ref()).is_some_and(|s| s.on_event(seen, wake)),
        }
    }

    fn waits(&self) -> Waits {
        match &self.how {
            How::Helper { .. } => Waits::OnThread,
            #[cfg(not(windows))]
            How::Queue(slot) => lock(slot).as_ref().map_or(Waits::No, Ready::waits),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::connect_any;
    use std::net::{SocketAddr, TcpListener};
    use std::time::Duration;

    /// A loopback address nobody listens at: a port that was just freed.
    fn closed_port() -> SocketAddr {
        let l = TcpListener::bind("127.0.0.1:0").expect("listens");
        l.local_addr().expect("an address")
    }

    #[test]
    fn connecting_tries_the_next_address_when_one_fails() {
        let open = TcpListener::bind("127.0.0.1:0").expect("listens");
        let to = open.local_addr().expect("an address");
        let s = connect_any(&[closed_port(), to], Duration::from_secs(20)).expect("connects");
        assert_eq!(s.peer_addr().expect("a peer"), to);
    }

    #[test]
    fn connecting_gives_the_last_error_when_every_address_fails() {
        let e = connect_any(&[closed_port(), closed_port()], Duration::from_secs(20))
            .expect_err("nobody listens");
        assert_eq!(e.kind(), std::io::ErrorKind::ConnectionRefused);
    }
}
