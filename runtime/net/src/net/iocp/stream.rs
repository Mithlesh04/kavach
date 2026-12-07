// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A TCP connection on the completion port (decision 0159): `WSARecv`
//! into the read operation's buffer, `WSASend` from a copy in the write
//! operation's. It reads and writes like a socket that doesn't block,
//! so TLS (`tls.rs`) runs over it unchanged.

use super::op::{Op, Phase, Side, Started};
use super::port::{self, Number, Source};
use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::os::windows::io::{AsRawSocket, AsSocket, BorrowedSocket, OwnedSocket, RawSocket};
use std::sync::Arc;
use windows_sys::Win32::Networking::WinSock::{SOCKET, WSABUF, WSAGetLastError, WSARecv, WSASend};

/// A connection's first read buffer; it doubles while reads fill it.
const FIRST_READ: usize = 8 * 1024;
/// The largest read buffer (the most `conn.read()` gives at a time).
const MOST_READ: usize = 64 * 1024;
/// The most one send takes from a write.
const MOST_SENT: usize = 64 * 1024;

pub struct Stream {
    /// `None` once handed back (`into_std`).
    sock: Option<TcpStream>,
    number: Number,
    /// Whether it is on a port yet, and whether it skips the port then.
    joined: Option<bool>,
    read: Arc<Op>,
    /// The bytes received that no read has taken yet: `read`'s buffer,
    /// from `unread.0` to `unread.1`.
    unread: (usize, usize),
    /// The size of the next read's buffer.
    size: usize,
    write: Arc<Op>,
}

fn would_block() -> io::Error {
    io::Error::from(ErrorKind::WouldBlock)
}

impl Stream {
    /// A connected standard stream, on no port until its first read or
    /// write.
    pub fn from_std(s: TcpStream) -> Stream {
        let number = Number::default();
        Stream {
            sock: Some(s),
            read: Op::new(Side::Read, &number),
            write: Op::new(Side::Write, &number),
            number,
            joined: None,
            unread: (0, 0),
            size: FIRST_READ,
        }
    }

    fn socket(&self) -> &TcpStream {
        self.sock
            .as_ref()
            .expect("a stream is open until handed back")
    }

    fn raw(&self) -> RawSocket {
        self.socket().as_raw_socket()
    }

    pub fn set_nodelay(&self, on: bool) -> io::Result<()> {
        self.socket().set_nodelay(on)
    }

    #[cfg(test)]
    pub fn nodelay(&self) -> io::Result<bool> {
        self.socket().nodelay()
    }

    /// Joins the port of this thread's worker at the first read or write
    /// (decision 0159 point 10); whether calls that finish at once skip
    /// the port.
    fn join(&mut self) -> io::Result<bool> {
        if let Some(skips) = self.joined {
            return Ok(skips);
        }
        // Overlapped calls on a socket that blocks are in flight, never
        // "would block", as Go's are.
        self.socket().set_nonblocking(false)?;
        let skips = port::join_here(self.raw())?;
        self.joined = Some(skips);
        Ok(skips)
    }

    /// Calls `f` with the bytes received and not read yet (none once the
    /// other side has closed); `f` says how many it took. `WouldBlock`
    /// while a read is in flight: its completion wakes the task.
    pub fn with_unread<R>(&mut self, f: impl FnOnce(&[u8]) -> (usize, R)) -> io::Result<R> {
        if self.unread.0 == self.unread.1 {
            let n = match self.read.take() {
                Phase::Flight => return Err(would_block()),
                Phase::Done { status: 0, bytes } => bytes,
                Phase::Done { .. } => return Err(self.read.error(self.raw())),
                Phase::Idle => self.start_read()?.ok_or_else(would_block)?,
            } as usize;
            if n == self.size && self.size < MOST_READ {
                self.size *= 2;
            }
            self.unread = (0, n);
        }
        let (from, to) = self.unread;
        let (took, r) = f(&self.read.buf()[from..to]);
        self.unread.0 = (from + took).min(to);
        Ok(r)
    }

    /// Asks for the next bytes: their count when they were there at once.
    fn start_read(&mut self) -> io::Result<Option<u32>> {
        let skips = self.join()?;
        let (raw, size) = (self.raw() as SOCKET, self.size);
        let read = Arc::clone(&self.read);
        let buf = {
            let mut b = read.buf();
            b.resize(size, 0);
            b.as_mut_ptr()
        };
        let flags = read.flags();
        let started = read.start(skips, |overlapped| {
            let wsabuf = WSABUF {
                len: size as u32,
                buf,
            };
            let mut got = 0u32;
            // SAFETY: `buf` (`size` bytes) and `flags` live in the
            // operation, which the system holds a reference to until the
            // completion (`Op::start`); the call copies `wsabuf`.
            unsafe {
                if WSARecv(raw, &wsabuf, 1, &mut got, flags, overlapped, None) == 0 {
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

    /// Whether bytes received, or a read in flight, would be lost if the
    /// socket were handed back (`into_std`).
    pub fn reading(&self) -> bool {
        self.unread.0 < self.unread.1 || self.read.busy()
    }

    #[cfg(test)]
    pub(super) fn read_op(&self) -> Arc<Op> {
        Arc::clone(&self.read)
    }

    #[cfg(test)]
    pub(super) fn write_op(&self) -> Arc<Op> {
        Arc::clone(&self.write)
    }

    /// The standard stream, for a handshake that blocks (`start_tls`).
    /// A send in flight still goes first: the system keeps the order.
    pub fn into_std(mut self) -> TcpStream {
        self.sock
            .take()
            .expect("a stream is open until handed back")
    }
}

impl Read for Stream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.with_unread(|b| {
            let n = b.len().min(out.len());
            out[..n].copy_from_slice(&b[..n]);
            (n, n)
        })
    }
}

impl Write for Stream {
    /// Sends up to `MOST_SENT` bytes of `data`; the count once the system
    /// has them. `WouldBlock` while a send is in flight.
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        loop {
            match self.write.take() {
                Phase::Flight => return Err(would_block()),
                Phase::Done { status: 0, bytes } => {
                    let n = bytes as usize;
                    if data.len() >= n && self.write.buf()[..n] == data[..n] {
                        return Ok(n);
                    }
                    // The send of a write given up (decision 0159 point
                    // 7): its bytes went out; this write starts now.
                }
                Phase::Done { .. } => return Err(self.write.error(self.raw())),
                Phase::Idle => return self.start_write(data),
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Stream {
    fn start_write(&mut self, data: &[u8]) -> io::Result<usize> {
        let skips = self.join()?;
        let raw = self.raw() as SOCKET;
        let n = data.len().min(MOST_SENT);
        let write = Arc::clone(&self.write);
        let buf = {
            let mut b = write.buf();
            b.clear();
            b.extend_from_slice(&data[..n]);
            b.as_mut_ptr()
        };
        let started = write.start(skips, |overlapped| {
            let wsabuf = WSABUF { len: n as u32, buf };
            let mut sent = 0u32;
            // SAFETY: `buf` (`n` bytes) lives in the operation, which the
            // system holds a reference to until the completion
            // (`Op::start`); the call copies `wsabuf`.
            unsafe {
                if WSASend(raw, &wsabuf, 1, &mut sent, 0, overlapped, None) == 0 {
                    Ok(sent)
                } else {
                    Err(WSAGetLastError())
                }
            }
        });
        match started {
            Started::Now(sent) => Ok(sent as usize),
            Started::Pending => Err(would_block()),
            Started::Failed(e) => Err(e),
        }
    }
}

/// For socket options through `socket2` (`options.rs`).
impl AsSocket for Stream {
    fn as_socket(&self) -> BorrowedSocket<'_> {
        self.socket().as_socket()
    }
}

impl Source for Stream {
    fn number(&self) -> &Number {
        &self.number
    }
}

impl Drop for Stream {
    /// Cancels the read in flight; closes the socket now, or when the
    /// send in flight finishes (decision 0159 point 9).
    fn drop(&mut self) {
        let Some(sock) = self.sock.take() else {
            return;
        };
        self.read.cancel(sock.as_raw_socket());
        drop(self.write.close_after(OwnedSocket::from(sock)));
    }
}
