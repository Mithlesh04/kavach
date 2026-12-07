// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unix sockets (spec 14.10): connections between programs on one
//! machine, named by a path. A connection is a stream socket like TCP's,
//! so the rest of the runtime reads, writes and waits on it as on one;
//! only connecting, listening, accepting and the peer's user differ. A
//! listener removes its socket file when it goes. On Windows (10 and
//! later) the completion port carries them too (decision 0159).

use super::connect::{Connecting, on_helper};
use super::{NetFail, Shared, Socket, fail_of, sock};
use socket2::{Domain, SockAddr, Socket as Raw, Type};
use std::io;

/// `net.connect_unix(path)`, on a helper thread.
pub fn connect_unix(path: &str) -> Connecting {
    let to = path.to_string();
    on_helper(path, move || {
        let s = (|| {
            let raw = Raw::new(Domain::UNIX, Type::STREAM, None)?;
            raw.connect(&SockAddr::unix(&to)?)?;
            raw.set_nonblocking(true)?;
            Ok(std::net::TcpStream::from(raw))
        })()
        // No socket file is nobody listening too, as Windows says it.
        .map_err(|e: io::Error| match e.kind() {
            io::ErrorKind::NotFound => NetFail::Refused,
            _ => fail_of(e),
        })?;
        Ok(Socket::Stream(sock::TcpStream::from_std(s)))
    })
}

/// A listening Unix socket, and the path of its socket file.
pub(super) struct Listener {
    pub(super) socket: sock::UnixListener,
    path: String,
}

impl Drop for Listener {
    /// Removes the socket file this listener made.
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// `net.listen_unix(path)`: fails when a file is at `path` already.
pub fn listen_unix(path: &str) -> Result<Shared, NetFail> {
    let raw = Raw::new(Domain::UNIX, Type::STREAM, None).map_err(fail_of)?;
    raw.bind(&SockAddr::unix(path).map_err(fail_of)?)
        .map_err(fail_of)?;
    // From here the file is this listener's: it goes when the listener
    // does, even when listening fails.
    let made = |raw: Raw| -> io::Result<sock::UnixListener> {
        raw.listen(i32::MAX)?;
        raw.set_nonblocking(true)?;
        #[cfg(unix)]
        let l = sock::UnixListener::from_std(raw.into());
        #[cfg(windows)]
        let l = sock::UnixListener::from_std(std::net::TcpListener::from(raw));
        Ok(l)
    };
    let socket = made(raw).map_err(|e| {
        let _ = std::fs::remove_file(path);
        fail_of(e)
    })?;
    let listener = Listener {
        socket,
        path: path.to_string(),
    };
    Ok(Shared::new(
        Socket::UnixListener(Box::new(listener)),
        path.to_string(),
    ))
}

impl Listener {
    /// The next connection, as a stream the rest of the runtime reads and
    /// writes like TCP's.
    #[cfg(unix)]
    pub(super) fn accept(&mut self) -> io::Result<sock::TcpStream> {
        let (s, _) = self.socket.accept()?;
        Ok(sock::TcpStream::from(std::os::fd::OwnedFd::from(s)))
    }

    #[cfg(windows)]
    pub(super) fn accept(&mut self) -> io::Result<sock::TcpStream> {
        self.socket.accept_unix()
    }
}

impl Shared {
    /// `conn.peer_user()`: on Linux, the user id of the program on the
    /// other side of a Unix socket, as the system recorded it when they
    /// connected (decision 0188).
    #[cfg(target_os = "linux")]
    pub fn peer_user(&self) -> Option<i64> {
        self.with(|s| match s {
            Socket::Stream(st) if is_unix(socket2::SockRef::from(&*st)) => {
                let cred = rustix::net::sockopt::socket_peercred(&*st).ok()?;
                Some(i64::from(cred.uid.as_raw()))
            }
            _ => None,
        })
    }

    /// `none`: other systems have no peer user yet (decision 0188).
    #[cfg(not(target_os = "linux"))]
    pub fn peer_user(&self) -> Option<i64> {
        None
    }
}

/// Whether `s` is a Unix socket.
#[cfg(target_os = "linux")]
fn is_unix(s: socket2::SockRef<'_>) -> bool {
    s.local_addr().is_ok_and(|a| a.domain() == Domain::UNIX)
}
