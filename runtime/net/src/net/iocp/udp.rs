// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A UDP socket on the completion port (decision 0159): `WSARecvFrom`
//! into the receive operation's buffer and address, `WSASendTo` from a
//! copy of the datagram and its address.

use super::op::{Addr, Op, Phase, Side, Started};
use super::port::{self, Number, Source};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6, UdpSocket};
use std::os::windows::io::{AsRawSocket, OwnedSocket, RawSocket};
use std::sync::Arc;
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, SOCKET, WSABUF, WSAGetLastError, WSARecvFrom, WSASendTo,
};

/// Room for the largest datagram.
const DATAGRAM: usize = 64 * 1024;

pub struct Udp {
    /// `None` only while it is dropped.
    sock: Option<UdpSocket>,
    number: Number,
    joined: Option<bool>,
    recv: Arc<Op>,
    send: Arc<Op>,
}

fn would_block() -> io::Error {
    io::Error::from(ErrorKind::WouldBlock)
}

impl Udp {
    pub fn from_std(u: UdpSocket) -> Udp {
        let number = Number::default();
        Udp {
            sock: Some(u),
            recv: Op::new(Side::Read, &number),
            send: Op::new(Side::Write, &number),
            number,
            joined: None,
        }
    }

    /// The standard socket, for its options (multicast groups).
    pub fn socket(&self) -> &UdpSocket {
        self.sock.as_ref().expect("open until dropped")
    }

    fn raw(&self) -> RawSocket {
        self.socket().as_raw_socket()
    }

    #[cfg(test)]
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket().local_addr()
    }

    fn join(&mut self) -> io::Result<bool> {
        if let Some(skips) = self.joined {
            return Ok(skips);
        }
        self.socket().set_nonblocking(false)?;
        let skips = port::join_here(self.raw())?;
        self.joined = Some(skips);
        Ok(skips)
    }

    /// The next datagram, into `out`, and where it came from.
    /// `WouldBlock` while a receive is in flight.
    pub fn recv_from(&mut self, out: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        loop {
            let n = match self.recv.take() {
                Phase::Flight => return Err(would_block()),
                Phase::Done { status: 0, bytes } => bytes,
                Phase::Done { .. } => match self.recv.error(self.raw()) {
                    // A datagram sent earlier to a closed port: for UDP
                    // that means nothing.
                    e if e.kind() == ErrorKind::ConnectionReset => continue,
                    e => return Err(e),
                },
                Phase::Idle => match self.start_recv() {
                    Ok(Some(n)) => n,
                    Ok(None) => return Err(would_block()),
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(e) => return Err(e),
                },
            } as usize;
            let from = address_from(&self.recv.addr())?;
            let n = n.min(out.len());
            out[..n].copy_from_slice(&self.recv.buf()[..n]);
            return Ok((n, from));
        }
    }

    fn start_recv(&mut self) -> io::Result<Option<u32>> {
        let skips = self.join()?;
        let raw = self.raw() as SOCKET;
        let recv = Arc::clone(&self.recv);
        let buf = {
            let mut b = recv.buf();
            b.resize(DATAGRAM, 0);
            b.as_mut_ptr()
        };
        let (from, from_len) = {
            let mut a = recv.addr();
            a.len = a.bytes.len() as i32;
            (a.bytes.as_mut_ptr(), &raw mut a.len)
        };
        let flags = recv.flags();
        let started = recv.start(skips, |overlapped| {
            let wsabuf = WSABUF {
                len: DATAGRAM as u32,
                buf,
            };
            let mut got = 0u32;
            // SAFETY: the buffer, the address, its length and the flags
            // live in the operation, which the system holds a reference
            // to until the completion (`Op::start`); the call copies
            // `wsabuf`.
            unsafe {
                let r = WSARecvFrom(
                    raw,
                    &wsabuf,
                    1,
                    &mut got,
                    flags,
                    from.cast(),
                    from_len,
                    overlapped,
                    None,
                );
                if r == 0 {
                    Ok(got)
                } else {
                    Err(WSAGetLastError())
                }
            }
        });
        match started {
            Started::Now(n) => Ok(Some(n)),
            Started::Pending => Ok(None),
            Started::Failed(e) => Err(e),
        }
    }

    /// Sends `data` to `to`, whole; `WouldBlock` while a send is in
    /// flight.
    pub fn send_to(&mut self, data: &[u8], to: SocketAddr) -> io::Result<usize> {
        loop {
            match self.send.take() {
                Phase::Flight => return Err(would_block()),
                Phase::Done { status: 0, bytes } => {
                    let same = *self.send.buf() == data
                        && address_from(&self.send.addr()).ok() == Some(to);
                    if same {
                        return Ok(bytes as usize);
                    }
                    // A send given up (decision 0159 point 7).
                }
                Phase::Done { .. } => return Err(self.send.error(self.raw())),
                Phase::Idle => return self.start_send(data, to),
            }
        }
    }

    fn start_send(&mut self, data: &[u8], to: SocketAddr) -> io::Result<usize> {
        let skips = self.join()?;
        let raw = self.raw() as SOCKET;
        let send = Arc::clone(&self.send);
        let buf = {
            let mut b = send.buf();
            b.clear();
            b.extend_from_slice(data);
            b.as_mut_ptr()
        };
        let (addr, addr_len) = {
            let mut a = send.addr();
            address_into(to, &mut a);
            (a.bytes.as_ptr(), a.len)
        };
        let started = send.start(skips, |overlapped| {
            let wsabuf = WSABUF {
                len: data.len() as u32,
                buf,
            };
            let mut sent = 0u32;
            // SAFETY: the datagram and its address live in the operation,
            // which the system holds a reference to until the completion
            // (`Op::start`); the call copies `wsabuf`.
            unsafe {
                let r = WSASendTo(
                    raw,
                    &wsabuf,
                    1,
                    &mut sent,
                    0,
                    addr.cast(),
                    addr_len,
                    overlapped,
                    None,
                );
                if r == 0 {
                    Ok(sent)
                } else {
                    Err(WSAGetLastError())
                }
            }
        });
        match started {
            Started::Now(n) => Ok(n as usize),
            Started::Pending => Err(would_block()),
            Started::Failed(e) => Err(e),
        }
    }
}

/// The address the system wrote: a `SOCKADDR_IN` or `SOCKADDR_IN6`.
fn address_from(a: &Addr) -> io::Result<SocketAddr> {
    let b = &a.bytes;
    let u16_at = |i: usize| u16::from_ne_bytes([b[i], b[i + 1]]);
    let u32_at = |i: usize| u32::from_ne_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let port = u16::from_be_bytes([b[2], b[3]]);
    match u16_at(0) {
        AF_INET => {
            let ip = Ipv4Addr::new(b[4], b[5], b[6], b[7]);
            Ok(SocketAddr::V4(SocketAddrV4::new(ip, port)))
        }
        AF_INET6 => {
            let mut ip = [0u8; 16];
            ip.copy_from_slice(&b[8..24]);
            let ip = Ipv6Addr::from(ip);
            Ok(SocketAddr::V6(SocketAddrV6::new(
                ip,
                port,
                u32_at(4),
                u32_at(24),
            )))
        }
        _ => Err(io::Error::other("an address of an unknown family")),
    }
}

/// Writes `to` as a `SOCKADDR_IN` or `SOCKADDR_IN6`.
fn address_into(to: SocketAddr, a: &mut Addr) {
    a.bytes = [0; 128];
    a.bytes[2..4].copy_from_slice(&to.port().to_be_bytes());
    match to {
        SocketAddr::V4(v4) => {
            a.bytes[0..2].copy_from_slice(&AF_INET.to_ne_bytes());
            a.bytes[4..8].copy_from_slice(&v4.ip().octets());
            a.len = 16;
        }
        SocketAddr::V6(v6) => {
            a.bytes[0..2].copy_from_slice(&AF_INET6.to_ne_bytes());
            a.bytes[4..8].copy_from_slice(&v6.flowinfo().to_ne_bytes());
            a.bytes[8..24].copy_from_slice(&v6.ip().octets());
            a.bytes[24..28].copy_from_slice(&v6.scope_id().to_ne_bytes());
            a.len = 28;
        }
    }
}

impl Source for Udp {
    fn number(&self) -> &Number {
        &self.number
    }
}

impl Drop for Udp {
    /// Cancels the receive in flight; closes the socket now, or when the
    /// send in flight finishes (decision 0159 point 9).
    fn drop(&mut self) {
        let Some(sock) = self.sock.take() else {
            return;
        };
        self.recv.cancel(sock.as_raw_socket());
        drop(self.send.close_after(OwnedSocket::from(sock)));
    }
}

#[cfg(test)]
mod tests {
    use super::{Addr, address_from, address_into};
    use std::net::SocketAddr;

    #[test]
    fn addresses_go_into_and_come_back_from_the_system_form() {
        for text in ["127.0.0.1:5353", "[::1]:443", "[fe80::1%7]:80"] {
            let to: SocketAddr = text.parse().unwrap();
            let mut a = Addr {
                bytes: [0; 128],
                len: 0,
            };
            address_into(to, &mut a);
            assert_eq!(address_from(&a).unwrap(), to, "{text}");
        }
    }
}
