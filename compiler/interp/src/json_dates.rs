// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.time`'s `Date`, `Time`, `DateTime` and `Period` read by
//! `json.decode` from their ISO 8601 text (spec 2.12), and `std.net`'s
//! `IpAddress` and `Cidr` (14.10) and `std.uuid`'s `Uuid` (14.36) from
//! theirs, as native code reads them.

use crate::interp::Interp;
use crate::value::{Field, Flow, Value};
use kavach_checker::{Prim, Ty};
use kavach_runtime_core::json::Tree;
use kavach_runtime_core::json::dates::{self, Kind};
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// A record JSON holds as text (record `def`), from that text (spec
    /// 2.12).
    pub(crate) fn decode_date(
        &mut self,
        t: &Tree,
        kind: Kind,
        def: usize,
        path: &str,
    ) -> Result<Value<'a>, Flow<'a>> {
        let numbers = match t {
            Tree::Text(s) => dates::read(kind, s),
            _ => None,
        };
        let Some(n) = numbers else {
            return self.problem(path, kind.expected());
        };
        Ok(self.date_value(kind, def, &n))
    }

    /// Record `def` of `kind` holding numbers `n` in order.
    fn date_value(&self, kind: Kind, def: usize, n: &[i64]) -> Value<'a> {
        let mut at = 0;
        let mut values = Vec::new();
        for (name, part) in kind.fields() {
            let width = part.map_or(1, Kind::width);
            let numbers = n.get(at..at + width).unwrap_or(&[]);
            values.push(match (part, self.field_ty(def, name)) {
                (Some(k), Some(Ty::Adt(d, _))) => self.date_value(*k, d, numbers),
                (None, _) => {
                    Value::Int(i128::from(numbers.first().copied().unwrap_or(0)), Prim::Int)
                }
                _ => Value::Unit,
            });
            at += width;
        }
        let names = kind.fields().iter().map(|(name, _)| *name);
        Value::Record {
            def,
            name: Rc::from(self.c.resolution.defs[def].name.as_str()),
            fields: names
                .zip(values)
                .map(|(name, value)| Field {
                    name: Rc::from(name),
                    value,
                    secret: false,
                })
                .collect(),
            args: None,
            life: None,
        }
    }
}
