// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A worker's completion port (decision 0159): the queue its thread
//! waits on when it has nothing to run (`poller.rs`). Each finished
//! operation comes off it as a read or write event of its socket's
//! number; a packet with no operation is an interrupt from another
//! thread.

use super::op::Op;
use crate::net::poller::Seen;
use std::io;
use std::os::windows::io::RawSocket;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use windows_sys::Win32::Foundation::{
    ERROR_INVALID_PARAMETER, HANDLE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
};
use windows_sys::Win32::Networking::WinSock::{
    SO_PROTOCOL_INFOW, SOCKET, SOL_SOCKET, XP1_IFS_HANDLES, getsockopt,
};
use windows_sys::Win32::Storage::FileSystem::SetFileCompletionNotificationModes;
use windows_sys::Win32::System::IO::{
    CreateIoCompletionPort, GetQueuedCompletionStatusEx, OVERLAPPED_ENTRY,
    PostQueuedCompletionStatus,
};

/// A socket's number with the poller (0: none), shared with its
/// operations, which count their completions under it.
pub type Number = Arc<AtomicUsize>;

/// A socket that waits through the completion port.
pub trait Source {
    /// Its number with the poller.
    fn number(&self) -> &Number;
}

/// The completion key of every socket; interrupts use 0.
const SOCKET_KEY: usize = 1;

/// `FILE_SKIP_COMPLETION_PORT_ON_SUCCESS`: a call that finishes at once
/// gives its result then, and puts nothing on the port.
const SKIP_ON_SUCCESS: u8 = 1;

/// How many completions one look takes off the port at most.
const AT_ONCE: usize = 128;

/// The waiting side of one worker's port.
pub(in crate::net) struct Queue {
    port: usize,
}

/// Registers sockets with one worker's port, joins them to it, and ends
/// its waits.
pub(in crate::net) struct Registry {
    port: usize,
}

/// A new port; `None` when the system gives none. It lives as long as
/// the program: operations in flight may complete on it at any time.
pub(in crate::net) fn make() -> Option<(Queue, Registry)> {
    // SAFETY: makes a new port; no handle or memory of ours is passed.
    let port = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, std::ptr::null_mut(), 0, 0) };
    if port.is_null() {
        return None;
    }
    let port = port as usize;
    Some((Queue { port }, Registry { port }))
}

impl Queue {
    /// Waits up to `timeout` (`None`: as long as it takes) for finished
    /// operations, completes them, and puts the events they make in
    /// `seen`.
    pub(in crate::net) fn wait(
        &mut self,
        timeout: Option<Duration>,
        seen: &mut Vec<Seen>,
    ) -> io::Result<()> {
        seen.clear();
        // Rounded up, so a wait for a timer never ends before it.
        let ms = timeout.map_or(u32::MAX, |t| {
            u32::try_from(t.as_micros().div_ceil(1000))
                .map_or(u32::MAX - 1, |ms| ms.min(u32::MAX - 1))
        });
        let mut entries = [OVERLAPPED_ENTRY::default(); AT_ONCE];
        let mut got = 0u32;
        // SAFETY: `entries` is ours and `AT_ONCE` long; the call writes at
        // most that many, and says how many in `got`.
        let ok = unsafe {
            GetQueuedCompletionStatusEx(
                self.port as HANDLE,
                entries.as_mut_ptr(),
                AT_ONCE as u32,
                &mut got,
                ms,
                0,
            )
        };
        if ok == 0 {
            let e = io::Error::last_os_error();
            return match e.raw_os_error() {
                Some(c) if c == WAIT_TIMEOUT as i32 => Ok(()),
                _ => Err(e),
            };
        }
        for e in &entries[..got as usize] {
            if e.lpOverlapped.is_null() {
                seen.push(Seen {
                    n: 0,
                    read: false,
                    write: false,
                    closed: false,
                });
                continue;
            }
            // SAFETY: only `Op::start` puts an OVERLAPPED on our ports: the
            // first field of an `Op`, with a reference the system holds
            // until this completion, which comes once.
            let op = unsafe { Op::from_completion(e.lpOverlapped) };
            seen.push(op.complete(e.dwNumberOfBytesTransferred));
        }
        Ok(())
    }
}

impl Registry {
    /// Registers `source` under number `n`: its completions count there.
    pub(in crate::net) fn register(&self, source: &mut impl Source, n: usize) -> bool {
        source.number().store(n, Ordering::Release);
        true
    }

    /// Gives `source` the number `n`.
    pub(in crate::net) fn reregister(&self, source: &mut impl Source, n: usize) -> bool {
        self.register(source, n)
    }

    /// Its completions count nowhere from now on.
    pub(in crate::net) fn deregister(&self, source: &mut impl Source) -> bool {
        source.number().store(0, Ordering::Release);
        true
    }

    /// Ends a wait on the port now.
    pub(in crate::net) fn interrupt(&self) {
        // SAFETY: a packet with no OVERLAPPED: nothing of ours is pointed to.
        unsafe { PostQueuedCompletionStatus(self.port as HANDLE, 0, 0, std::ptr::null()) };
    }

    /// Joins `socket` to this port, so its overlapped calls complete here.
    /// Whether a call that finishes at once skips the port (only for the
    /// system's own provider, decision 0159 point 8).
    pub(in crate::net) fn join(&self, socket: RawSocket) -> io::Result<bool> {
        // SAFETY: `socket` is open (the caller holds it), and the port
        // lives as long as the program.
        let r =
            unsafe { CreateIoCompletionPort(socket as HANDLE, self.port as HANDLE, SOCKET_KEY, 0) };
        if r.is_null() {
            let e = io::Error::last_os_error();
            // On a port already (a socket handed back by `start_tls`'s
            // handshake): it completes there.
            if e.raw_os_error() != Some(ERROR_INVALID_PARAMETER as i32) {
                return Err(e);
            }
        }
        Ok(system_provider(socket) && {
            // SAFETY: `socket` is open; the call only sets its mode.
            unsafe { SetFileCompletionNotificationModes(socket as HANDLE, SKIP_ON_SUCCESS) != 0 }
        })
    }
}

/// Whether `socket` belongs to the system's own provider, whose handles
/// are plain kernel handles (`XP1_IFS_HANDLES`): only then may a call
/// that finishes at once skip the port.
fn system_provider(socket: RawSocket) -> bool {
    // `WSAPROTOCOL_INFOW` is 628 bytes; its first field is
    // `dwServiceFlags1`.
    let mut info = [0u32; 160];
    let mut len = std::mem::size_of_val(&info) as i32;
    // SAFETY: `info` is ours, aligned for the structure, and `len` says
    // how long it is; the call writes at most that much.
    let r = unsafe {
        getsockopt(
            socket as SOCKET,
            SOL_SOCKET,
            SO_PROTOCOL_INFOW,
            info.as_mut_ptr().cast(),
            &mut len,
        )
    };
    r == 0 && info[0] & XP1_IFS_HANDLES != 0
}

/// Joins `socket` to the port of this thread's worker.
pub(super) fn join_here(socket: RawSocket) -> io::Result<bool> {
    crate::net::poller::registry_here()
        .ok_or_else(|| io::Error::other("no completion port"))?
        .join(socket)
}
