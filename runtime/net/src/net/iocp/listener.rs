// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A listener on the completion port (decision 0159): `AcceptEx` into a
//! socket made for the next client, one at a time.

use super::op::{Op, Phase, Side, Started};
use super::port::{self, Number, Source};
use super::stream::Stream;
use socket2::{SockRef, Socket, Type};
use std::io::{self, ErrorKind};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::windows::io::{AsRawSocket, OwnedSocket, RawSocket};
use std::sync::Arc;
use windows_sys::Win32::Networking::WinSock::{
    AcceptEx, SO_UPDATE_ACCEPT_CONTEXT, SOCKET, SOL_SOCKET, WSAGetLastError, setsockopt,
};

/// `AcceptEx`'s room for each address: the largest `SOCKADDR` and 16.
const ADDRESS_ROOM: u32 = 128 + 16;

pub struct Listener {
    sock: TcpListener,
    number: Number,
    joined: Option<bool>,
    accept: Arc<Op>,
}

/// Whether accepting failed only for this client, who left before it
/// was accepted: then the next one is accepted.
fn client_left(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted
    )
}

impl Listener {
    pub fn from_std(l: TcpListener) -> Listener {
        let number = Number::default();
        Listener {
            sock: l,
            accept: Op::new(Side::Read, &number),
            number,
            joined: None,
        }
    }

    fn raw(&self) -> RawSocket {
        self.sock.as_raw_socket()
    }

    /// The next client, and its address. `WouldBlock` while an accept is
    /// in flight: its completion wakes the task.
    pub fn accept(&mut self) -> io::Result<(Stream, SocketAddr)> {
        self.accept_with(|s| {
            let peer = s.peer_addr()?;
            Ok((Stream::from_std(s), peer))
        })
    }

    /// The next client of a Unix socket (spec 14.10), which has no
    /// address.
    pub fn accept_unix(&mut self) -> io::Result<Stream> {
        self.accept_with(|s| Ok(Stream::from_std(s)))
    }

    /// The next client, as `done` makes it of its socket.
    fn accept_with<T>(&mut self, done: impl Fn(TcpStream) -> io::Result<T>) -> io::Result<T> {
        loop {
            let status = match self.accept.take() {
                Phase::Flight => return Err(io::Error::from(ErrorKind::WouldBlock)),
                Phase::Done { status, .. } => status,
                Phase::Idle => match self.start_accept() {
                    Ok(true) => 0,
                    Ok(false) => return Err(io::Error::from(ErrorKind::WouldBlock)),
                    Err(e) if client_left(&e) => continue,
                    Err(e) => return Err(e),
                },
            };
            let client = self.accept.accepted().take();
            if status != 0 {
                let e = self.accept.error(self.raw());
                if client_left(&e) {
                    continue;
                }
                return Err(e);
            }
            let client = client.expect("an accept fills in its socket");
            match self.finish(client).and_then(&done) {
                Ok(done) => return Ok(done),
                Err(e) if client_left(&e) => continue,
                Err(e) => return Err(e),
            }
        }
    }

    /// Accepts into a new socket: whether a client was there at once.
    fn start_accept(&mut self) -> io::Result<bool> {
        let skips = match self.joined {
            Some(skips) => skips,
            None => {
                self.sock.set_nonblocking(false)?;
                let skips = port::join_here(self.raw())?;
                self.joined = Some(skips);
                skips
            }
        };
        // TCP over IPv4 or IPv6, or a Unix socket.
        let domain = SockRef::from(&self.sock).local_addr()?.domain();
        let client = Socket::new(domain, Type::STREAM, None)?;
        let (listening, into) = (self.raw() as SOCKET, client.as_raw_socket() as SOCKET);
        *self.accept.accepted() = Some(OwnedSocket::from(client));
        let accept = Arc::clone(&self.accept);
        let buf = {
            let mut b = accept.buf();
            b.resize(2 * ADDRESS_ROOM as usize, 0);
            b.as_mut_ptr()
        };
        let started = accept.start(skips, |overlapped| {
            let mut got = 0u32;
            // SAFETY: `buf` (room for both addresses) and the client's
            // socket live in the operation, which the system holds a
            // reference to until the completion (`Op::start`).
            unsafe {
                let ok = AcceptEx(
                    listening,
                    into,
                    buf.cast(),
                    0,
                    ADDRESS_ROOM,
                    ADDRESS_ROOM,
                    &mut got,
                    overlapped,
                );
                if ok != 0 {
                    Ok(got)
                } else {
                    Err(WSAGetLastError())
                }
            }
        });
        match started {
            Started::Now(_) => Ok(true),
            Started::Pending => Ok(false),
            Started::Failed(e) => {
                self.accept.accepted().take();
                Err(e)
            }
        }
    }

    /// The accepted `client`, as a socket that knows its listener (so its
    /// addresses and `shutdown` work).
    fn finish(&self, client: OwnedSocket) -> io::Result<TcpStream> {
        let listening = self.raw() as SOCKET;
        // SAFETY: both sockets are open; the call reads the listener's
        // handle from `listening`, whose size it is given.
        let r = unsafe {
            setsockopt(
                client.as_raw_socket() as SOCKET,
                SOL_SOCKET,
                SO_UPDATE_ACCEPT_CONTEXT,
                std::ptr::from_ref(&listening).cast(),
                std::mem::size_of::<SOCKET>() as i32,
            )
        };
        if r != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(TcpStream::from(client))
    }
}

impl Source for Listener {
    fn number(&self) -> &Number {
        &self.number
    }
}

impl Drop for Listener {
    /// Cancels the accept in flight; its completion frees the client's
    /// socket.
    fn drop(&mut self) {
        self.accept.cancel(self.raw());
    }
}
