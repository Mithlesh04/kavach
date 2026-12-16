// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The arguments of a built-in method in its parameters' order: those
//! given by name in place, and those with a default filled in.

use crate::calls::Args;
use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::Span;

impl<'a> Interp<'a> {
    pub(crate) fn method_args(
        &mut self,
        receiver: &Value<'a>,
        name: &str,
        args: Args<'a>,
        span: Span,
    ) -> Result<Vec<Value<'a>>, Flow<'a>> {
        Ok(match (receiver, name) {
            (Value::Socket(_), "start_tls" | "accept_tls") => self.tls_args(name, args),
            // `xs.map(f, on: device)` (spec 15.6).
            (Value::List(_), "map") => self
                .map_on(args, span)?
                .into_iter()
                .map(|(_, v)| v)
                .collect(),
            // A regex's `text` and `new`, by position or by name (14.8).
            (Value::Regex(_), m) if !kavach_checker::regex_params(m).is_empty() => {
                crate::json::in_order(args, kavach_checker::regex_params(m))
            }
            // A connection's, such as `stream` and `done` (14.10).
            (Value::Socket(_) | Value::FakeConn(_), m)
                if !kavach_checker::net_params(m).is_empty() =>
            {
                crate::json::in_order(args, kavach_checker::net_params(m))
            }
            // `b.text(start, end)`, by position or by name (spec 2.13).
            (Value::Bytes(_), "text") if !args.is_empty() => {
                let int = |n: i128| Value::Int(n, kavach_checker::Prim::Int);
                let mut a = crate::json::arrange(args, &["start", "end"]).into_iter();
                let start = a.next().flatten().unwrap_or(int(0));
                vec![start, a.next().flatten().unwrap_or(int(i128::MAX))]
            }
            // `x.text(places:, thousands:)` (spec 14.2): nothing for one
            // not given.
            (n, "text") if crate::numbers::is_number(n) => {
                let given = crate::json::arrange(args, &["places", "thousands"]);
                (given.into_iter())
                    .map(|v| v.unwrap_or(Value::Unit))
                    .collect()
            }
            _ => args.into_iter().map(|(_, v)| v).collect(),
        })
    }
}
