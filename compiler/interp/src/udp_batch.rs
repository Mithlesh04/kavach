// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! UDP in batches (spec 14.10, decision 0209): `sock.send_all` and
//! `sock.receive_some`, the same as native code
//! (`runtime/native/features/src/rt_net_batch.rs`), waiting as `net.rs` waits.

use crate::interp::Interp;
use crate::value::{Eval, Field, Value};
use kavach_ast::Span;
use kavach_runtime_net::net::{self, NetFail, Shared};
use std::sync::Arc;
use std::time::Instant;

impl<'a> Interp<'a> {
    /// `sock.send_all(datagrams)` or `sock.receive_some()`; `deadline` is
    /// the send's, `open` the receive's.
    pub(crate) fn udp_batch(
        &mut self,
        s: &Arc<Shared>,
        name: &str,
        args: &[Value<'a>],
        (deadline, open): (Option<Instant>, Option<Instant>),
        span: Span,
    ) -> Eval<'a> {
        let address = s.address.clone();
        if name == "receive_some" {
            let got = self.net_wait(open, &address, span, (&**s, s.wants_read()), || {
                s.recv_batch()
            })?;
            let mut items = Vec::with_capacity(got.len());
            for (data, from) in got {
                items.push(self.datagram(data, &from, span)?);
            }
            return Ok(Value::List(std::rc::Rc::new(items.into())));
        }
        // Each address checked against `uses Net(host:, port:)` (spec
        // 8.1) and looked up, before any datagram is sent.
        let mut datagrams = Vec::new();
        if let Some(Value::List(items)) = args.first() {
            for d in items.iter() {
                let Value::Record { fields, .. } = d else {
                    continue;
                };
                let field = |n: &str| fields.iter().find(|f| &*f.name == n).map(|f| &f.value);
                let data = match field("data") {
                    Some(Value::Bytes(b)) => b.to_vec(),
                    _ => Vec::new(),
                };
                let to = match field("from") {
                    Some(Value::Str(t)) => t.to_string(),
                    _ => String::new(),
                };
                if !kavach_runtime_core::fs_scope::may_reach(&self.fs_scopes, &to) {
                    return Err(self.net_error(NetFail::Denied, &to));
                }
                let at = net::udp_address(&to).map_err(|f| self.net_error(f, &to))?;
                datagrams.push((data, at));
            }
        }
        let mut sent = 0;
        self.net_wait(deadline, &address, span, (&**s, s.wants_write()), || {
            s.send_batch(&datagrams, &mut sent)
        })?;
        Ok(Value::Unit)
    }

    /// A `Datagram(data:, from:)` value.
    pub(crate) fn datagram(&self, data: Vec<u8>, from: &str, span: Span) -> Eval<'a> {
        let Some(def) = self.c.resolution.std_type("Datagram") else {
            return Err(self.panic("`Datagram` is missing", span));
        };
        let field = |name: &str, value| Field {
            name: name.into(),
            value,
            secret: false,
        };
        Ok(Value::Record {
            def,
            args: None,
            life: None,
            name: "Datagram".into(),
            fields: vec![
                field("data", Value::Bytes(data.into())),
                field("from", self.str_value(from)),
            ],
        })
    }
}
