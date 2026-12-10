// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One overlapped operation of a socket (decision 0159): its `OVERLAPPED`,
//! the buffer the system reads or writes, and what happened. A socket
//! has one for its reads (or accepts, or datagrams in) and one for its
//! writes, each used again and again.
//!
//! While the operation is in flight, the system owns the `OVERLAPPED`
//! and the buffer, and holds a reference to the block (`Arc`), given at
//! `start` and given back when the completion comes off the port
//! (`from_completion`). So the block, and its buffer, outlive the call
//! whatever happens to the socket or its task. Its owner touches the
//! buffer only when no operation is in flight.

use super::port::Number;
use crate::net::poller::Seen;
use std::io;
use std::os::windows::io::{OwnedSocket, RawSocket};
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::Networking::WinSock::{SOCKET, WSA_IO_PENDING, WSAGetOverlappedResult};
use windows_sys::Win32::System::IO::{CancelIoEx, OVERLAPPED};

/// Which of a socket's events a completion is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Read,
    Write,
}

/// Where an operation is.
#[derive(Clone, Copy)]
pub(super) enum Phase {
    /// Not started, or its result taken.
    Idle,
    /// The system has it.
    Flight,
    /// Finished: its status (an `NTSTATUS`, 0 when it worked) and how
    /// many bytes it moved.
    Done { status: usize, bytes: u32 },
}

/// What `start` gave.
pub(super) enum Started {
    /// Finished at once, with this many bytes; nothing comes on the port.
    Now(u32),
    /// In flight: its completion will come on the port.
    Pending,
    /// Failed at once.
    Failed(io::Error),
}

/// An `OVERLAPPED`, laid out the same, in cells the system may write
/// while the program holds the block: the status, the bytes moved, the
/// file offset (unused for sockets) and the event (none).
#[repr(C)]
struct Overlapped {
    internal: AtomicUsize,
    internal_high: AtomicUsize,
    offset: AtomicU64,
    event: AtomicUsize,
}

const _: () = {
    assert!(
        std::mem::offset_of!(Overlapped, offset) == std::mem::offset_of!(OVERLAPPED, Anonymous)
    );
    assert!(std::mem::offset_of!(Overlapped, event) == std::mem::offset_of!(OVERLAPPED, hEvent));
    assert!(std::mem::size_of::<Overlapped>() >= std::mem::size_of::<OVERLAPPED>());
};

/// An address the system writes (`WSARecvFrom`) or reads (`WSASendTo`):
/// room for any `SOCKADDR`, and its length.
#[repr(C, align(8))]
pub(super) struct Addr {
    pub(super) bytes: [u8; 128],
    pub(super) len: i32,
}

struct State {
    phase: Phase,
    /// A socket to close when this operation finishes: a connection
    /// closed while its send is in flight (decision 0159 point 9).
    then: Option<OwnedSocket>,
}

/// One operation. `overlapped` comes first, so a pointer to it is a
/// pointer to the block.
#[repr(C)]
pub(super) struct Op {
    overlapped: Overlapped,
    side: Side,
    number: Number,
    state: Mutex<State>,
    /// The system's while in flight; the owner's otherwise.
    buf: Mutex<Vec<u8>>,
    /// `WSARecvFrom`'s and `WSASendTo`'s address, `WSARecv`'s flags.
    addr: Mutex<Addr>,
    flags: AtomicU32,
    /// The socket `AcceptEx` fills in.
    accepted: Mutex<Option<OwnedSocket>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Op {
    pub(super) fn new(side: Side, number: &Number) -> Arc<Op> {
        Arc::new(Op {
            overlapped: Overlapped {
                internal: AtomicUsize::new(0),
                internal_high: AtomicUsize::new(0),
                offset: AtomicU64::new(0),
                event: AtomicUsize::new(0),
            },
            side,
            number: Arc::clone(number),
            state: Mutex::new(State {
                phase: Phase::Idle,
                then: None,
            }),
            buf: Mutex::new(Vec::new()),
            addr: Mutex::new(Addr {
                bytes: [0; 128],
                len: 0,
            }),
            flags: AtomicU32::new(0),
            accepted: Mutex::new(None),
        })
    }

    /// The buffer, for its owner while nothing is in flight.
    pub(super) fn buf(&self) -> MutexGuard<'_, Vec<u8>> {
        lock(&self.buf)
    }

    /// The address, for its owner while nothing is in flight.
    pub(super) fn addr(&self) -> MutexGuard<'_, Addr> {
        lock(&self.addr)
    }

    /// `WSARecv`'s flags, which stay valid while the call is in flight.
    pub(super) fn flags(&self) -> *mut u32 {
        self.flags.store(0, Ordering::Relaxed);
        self.flags.as_ptr()
    }

    /// The socket an accept fills in.
    pub(super) fn accepted(&self) -> MutexGuard<'_, Option<OwnedSocket>> {
        lock(&self.accepted)
    }

    /// Starts the operation `call` makes. Given the `OVERLAPPED`, `call`
    /// gives the bytes moved when it finished at once, or the error code
    /// (`WSA_IO_PENDING` when in flight). `skips`: the socket skips the
    /// port when a call finishes at once (`port::Registry::join`).
    pub(super) fn start(
        self: &Arc<Self>,
        skips: bool,
        call: impl FnOnce(*mut OVERLAPPED) -> Result<u32, i32>,
    ) -> Started {
        for cell in [
            &self.overlapped.internal,
            &self.overlapped.internal_high,
            &self.overlapped.event,
        ] {
            cell.store(0, Ordering::Relaxed);
        }
        self.overlapped.offset.store(0, Ordering::Relaxed);
        // In flight before the call: its completion may come on another
        // thread before the call returns here.
        lock(&self.state).phase = Phase::Flight;
        let raw = Arc::into_raw(Arc::clone(self));
        let at_once = match call(raw.cast_mut().cast()) {
            Ok(n) if skips => Ok(n),
            Ok(_) => return Started::Pending,
            Err(WSA_IO_PENDING) => return Started::Pending,
            Err(code) => Err(code),
        };
        // SAFETY: no completion comes for this call (it finished at once
        // on a socket that skips the port then, or it failed at once), so
        // the reference given to the system comes back here, once.
        drop(unsafe { Arc::from_raw(raw) });
        lock(&self.state).phase = Phase::Idle;
        match at_once {
            Ok(n) => Started::Now(n),
            Err(code) => Started::Failed(io::Error::from_raw_os_error(code)),
        }
    }

    /// Where it is; a finished result is taken (the operation is idle
    /// again).
    pub(super) fn take(&self) -> Phase {
        let mut st = lock(&self.state);
        let phase = st.phase;
        if let Phase::Done { .. } = phase {
            st.phase = Phase::Idle;
        }
        phase
    }

    /// Whether the system has it, or it finished and its result waits.
    pub(super) fn busy(&self) -> bool {
        !matches!(lock(&self.state).phase, Phase::Idle)
    }

    /// The block of the `OVERLAPPED` a completion gave, with the
    /// reference `start` gave the system.
    ///
    /// # Safety
    /// `p` must come from a completion of a call `start` made, taken off
    /// the port once.
    pub(super) unsafe fn from_completion(p: *mut OVERLAPPED) -> Arc<Op> {
        // SAFETY: `start` gave the system `Arc::into_raw` of the block,
        // whose first field is the `OVERLAPPED` (`repr(C)`); the caller
        // takes each completion once.
        unsafe { Arc::from_raw(p.cast_const().cast::<Op>()) }
    }

    /// Its completion came off the port, with `bytes` moved: notes the
    /// result, closes the socket left to it, and gives the event.
    pub(super) fn complete(self: Arc<Self>, bytes: u32) -> Seen {
        let status = self.overlapped.internal.load(Ordering::Acquire);
        let then = {
            let mut st = lock(&self.state);
            st.phase = Phase::Done { status, bytes };
            st.then.take()
        };
        drop(then);
        Seen {
            n: self.number.load(Ordering::Acquire),
            read: self.side == Side::Read,
            write: self.side == Side::Write,
            closed: false,
        }
    }

    /// The error of a finished operation on `socket` whose status wasn't
    /// 0, as Winsock words it.
    pub(super) fn error(&self, socket: RawSocket) -> io::Error {
        let (mut n, mut flags) = (0u32, 0u32);
        // SAFETY: `socket` is open, and the OVERLAPPED is ours and no
        // longer in flight; the call only reads it, and writes `n` and
        // `flags`.
        let worked = unsafe {
            WSAGetOverlappedResult(
                socket as SOCKET,
                std::ptr::from_ref(&self.overlapped).cast(),
                &mut n,
                0,
                &mut flags,
            )
        };
        if worked != 0 {
            return io::Error::other("the operation failed");
        }
        io::Error::last_os_error()
    }

    /// Cancels the operation in flight on `socket`, if any; its
    /// completion still comes, and frees the block.
    pub(super) fn cancel(&self, socket: RawSocket) {
        if matches!(lock(&self.state).phase, Phase::Flight) {
            // SAFETY: `socket` is open; the call only matches the
            // OVERLAPPED's address against the calls in flight.
            unsafe {
                CancelIoEx(
                    socket as HANDLE,
                    std::ptr::from_ref(&self.overlapped).cast(),
                )
            };
        }
    }

    /// Leaves `socket` to be closed when the operation in flight
    /// finishes; gives it back when none is.
    pub(super) fn close_after(&self, socket: OwnedSocket) -> Option<OwnedSocket> {
        let mut st = lock(&self.state);
        if matches!(st.phase, Phase::Flight) {
            st.then = Some(socket);
            return None;
        }
        Some(socket)
    }
}
