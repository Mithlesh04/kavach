// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! UDP in batches in native code (spec 14.10, decision 0209), as the
//! interpreter's `compiler/interp/src/udp_batch.rs`: `sock.send_all`
//! and `sock.receive_some`, waiting the way `rt_net.rs` waits.

use crate::heap::release;
use crate::rt::type_of;
use crate::rt_net::{datagram, fail, wait};
use crate::shapes::{items_of, shape, str_of};
use kavach_kir::{RtOp, Shape};
use kavach_runtime_net::net::{self, NetFail, Shared};
use std::time::Instant;

/// `NetSendAll` (list `b`, owned) or `NetReceiveSome` on socket `s`.
/// `deadline` is the send's, `open` the receive's.
pub(crate) fn op(
    op: RtOp,
    s: &Shared,
    b: i64,
    code: i64,
    (deadline, open): (Option<Instant>, Option<Instant>),
    line: i32,
) -> i64 {
    if op == RtOp::NetReceiveSome {
        let list = type_of(code);
        let item = match shape(list) {
            Shape::List(t) => *t,
            _ => list,
        };
        return match wait(open, &s.address, line, (s, s.wants_read()), || {
            s.recv_batch()
        }) {
            Ok(got) => {
                let items = (got.into_iter())
                    .map(|(data, from)| datagram(data, &from, item) as u64)
                    .collect();
                crate::heap::alloc_slots(list, 0, items)
            }
            Err(()) => 0,
        };
    }
    // Each `Datagram(data:, from:)`, its address checked against
    // `uses Net(host:, port:)` (spec 8.1) and looked up, before any is
    // sent.
    let mut datagrams = Vec::new();
    for r in &items_of(b) {
        let fields = crate::heap::slots(*r as i64);
        let data = crate::rt_bytes::with_bytes(fields[0] as i64, <[u8]>::to_vec);
        let to = str_of(fields[1] as i64);
        if !crate::rt_scopes::may_reach(&to) {
            release(b);
            return fail(NetFail::Denied, &to);
        }
        match net::udp_address(&to) {
            Ok(a) => datagrams.push((data, a)),
            Err(f) => {
                release(b);
                return fail(f, &to);
            }
        }
    }
    release(b);
    let mut sent = 0;
    let _ = wait(deadline, &s.address, line, (s, s.wants_write()), || {
        s.send_batch(&datagrams, &mut sent)
    });
    0
}
