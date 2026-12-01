// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Completion-based socket I/O on Windows (decision 0159). Each worker
//! has a completion port (`port.rs`). A read, write, accept or datagram
//! is asked for with an overlapped call into a buffer the runtime owns
//! (`op.rs`), and is done when its completion comes off the port: the
//! data is in the buffer then. Each completion counts as a read or write
//! event on its socket's number, so a task waits the same way as with
//! readiness (`poller.rs`).
//!
//! The socket types here stand in for `mio`'s on Windows, with the same
//! calls: `Stream` (TCP, `Read` and `Write`, so TLS runs over it too),
//! `Listener` (`AcceptEx`) and `Udp`. A call that can't finish yet says
//! `WouldBlock` only while its operation is in flight, so its completion
//! always wakes the task that waits.
//!
//! `unsafe` is allowed in this folder only, for the calls decision 0159
//! lists; each use says why it is sound.

#![allow(unsafe_code)]

mod listener;
mod op;
pub(super) mod port;
mod stream;
mod udp;

pub use listener::Listener;
pub use stream::Stream;
pub use udp::Udp;

#[cfg(test)]
mod tests;
