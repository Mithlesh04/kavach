// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Net` fake in a native test that `kavach test` gives `with Net =
//! fake` (spec 11.2, 11.8): nothing reaches the network. A `connect` or
//! `connect_tls` fails or reaches the interpreter's fake server
//! (`kavach_runtime_core::fake_net`), decided from the address as there;
//! `listen`, `bind` and `connect_quic` fail. A connection to the fake
//! server is a socket object of its own kind.

use crate::heap::{Data, alloc, release};
use crate::rt::type_of;
use crate::rt_net::fail;
use crate::shapes::{new_text, shape};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::fake_net::{self, Conn, Fail};
use kavach_runtime_net::net::NetFail;
use std::sync::{Arc, Mutex};

crate::opaque::opaque_kind!(FAKE, Mutex<Conn>, wrap, unwrap, |_: &Mutex<Conn>| {
    String::new()
});

/// The seed of a `test` block's fakes in the interpreter (11.8).
const SEED: u64 = 1;

/// A call that would reach the network (`net.connect`, `listen`, …; its
/// operands already taken) under the fake: a connection to the fake
/// server of type `ty`, or 0 with the `NetError` set. `None` when this
/// test has no fake.
pub(crate) fn open(op: RtOp, address: &str, ty: Type) -> Option<i64> {
    if !crate::rt_std::faking("Net") {
        return None;
    }
    let connects = matches!(
        op,
        RtOp::NetConnect | RtOp::NetConnectTls | RtOp::NetConnectUnix
    );
    Some(match fake_net::open(SEED, address, connects) {
        Ok(conn) => alloc(ty, Data::Socket(wrap(Arc::new(Mutex::new(conn))))),
        Err(Fail::Refused) => fail(NetFail::Refused, address),
        Err(Fail::TimedOut) => fail(NetFail::TimedOut, address),
    })
}

/// What an optional result of type `code` holds.
fn inner(code: i64) -> Type {
    match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => Type::Unit,
    }
}

/// An op of socket `a` (operands owned) when it is a connection to the
/// fake server, as the interpreter's: `None`, with nothing taken, when it
/// is a real one.
pub(crate) fn conn_op(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> Option<i64> {
    let shared = match &*crate::heap::data(a).borrow() {
        Data::Socket(s) => unwrap(s)?,
        _ => return None,
    };
    let ty = crate::heap::obj(a).ty();
    release(a);
    let mut conn = shared.lock().unwrap_or_else(|e| e.into_inner());
    let v = match op {
        RtOp::NetWrite => {
            crate::rt_bytes::with_bytes(b, |data| conn.write(data));
            0
        }
        RtOp::NetRead => match conn.read() {
            Some(answer) => crate::rt_bytes::new_bytes(answer, inner(code)),
            None => 0,
        },
        RtOp::NetClose => {
            conn.close();
            0
        }
        RtOp::NetAddress => new_text(conn.address(), type_of(code)),
        // No delay or keepalive to set, no file sent by the system, and
        // no TLS agreed or certificates.
        RtOp::NetSetNoDelay
        | RtOp::NetKeepAlive
        | RtOp::NetPeerUser
        | RtOp::NetSendFile
        | RtOp::NetProtocol
        | RtOp::NetClientCert
        | RtOp::NetPeerCertificate => 0,
        // The same connection, as if TLS had begun on it.
        RtOp::NetStartTls | RtOp::NetAcceptTls => alloc(ty, Data::Socket(wrap(shared.clone()))),
        _ => fail(
            NetFail::Failed("not in a generated test".to_string()),
            conn.address(),
        ),
    };
    drop(conn);
    // The operands this op owns besides the socket.
    let (owns_b, owns_c) = match op {
        RtOp::NetStartTls | RtOp::NetAcceptTls | RtOp::NetSend => (true, true),
        RtOp::NetWriteStream => (false, true),
        RtOp::NetWrite
        | RtOp::NetSendFile
        | RtOp::NetSendAll
        | RtOp::NetJoinMulticast
        | RtOp::NetLeaveMulticast => (true, false),
        _ => (false, false),
    };
    if owns_b {
        release(b);
    }
    if owns_c {
        release(c);
    }
    Some(v)
}
