// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fake network of generated tests (spec 11.5): nothing goes on the
//! network. A connection fails with a generated `NetError`, or reaches a
//! fake server that takes what the case writes and answers once
//! (`kavach_runtime_core::fake_net`, native code's too). Which one is
//! decided from the case's seed and the address, so a case meets the same
//! network again when it is shrunk or replayed.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_runtime_core::fake_net::Conn;
use std::cell::RefCell;
use std::rc::Rc;

pub(crate) type SharedConn = Rc<RefCell<Conn>>;

impl<'a> Interp<'a> {
    /// `net.connect` and the others in a generated test: an error, or a
    /// connection to the fake server.
    #[cfg(feature = "system")]
    pub(crate) fn fake_net(&mut self, name: &str, address: &str) -> Eval<'a> {
        use kavach_runtime_core::fake_net::{Fail, open};
        let seed = self.fake.as_ref().map_or(0, |w| w.borrow().seed());
        let connects = matches!(name, "connect" | "connect_tls" | "connect_unix");
        let variant = match open(seed, address, connects) {
            Ok(conn) => return Ok(Value::FakeConn(Rc::new(RefCell::new(conn)))),
            Err(Fail::Refused) => "Refused",
            Err(Fail::TimedOut) => "TimedOut",
        };
        let at = ("address", self.str_value(address));
        Err(Flow::Fail(self.builtin_variant(
            "NetError",
            variant,
            vec![at],
        )))
    }

    /// A method of a connection to the fake server.
    pub(crate) fn fake_conn_method(
        &mut self,
        c: &SharedConn,
        name: &str,
        args: &[Value<'a>],
    ) -> Eval<'a> {
        let mut conn = c.borrow_mut();
        Ok(match name {
            "write" => {
                if let Some(Value::Bytes(b)) = args.first() {
                    conn.write(b);
                }
                Value::Unit
            }
            "read" => match conn.read() {
                Some(answer) => Value::Bytes(answer.into()),
                None => Value::None,
            },
            "close" => {
                conn.close();
                Value::Unit
            }
            "set_no_delay" => Value::Unit,
            "address" | "peer" => self.str_value(conn.address()),
            "protocol" | "client_cert" | "peer_certificate" | "peer_user" => Value::None,
            // The case's connection, as if TLS had begun on it.
            "start_tls" | "accept_tls" => {
                drop(conn);
                return Ok(Value::FakeConn(c.clone()));
            }
            _ => {
                let at = ("address", self.str_value(conn.address()));
                let why = ("reason", self.str_value("not in a generated test"));
                let error = self.builtin_variant("NetError", "Failed", vec![at, why]);
                return Err(Flow::Fail(error));
            }
        })
    }
}
