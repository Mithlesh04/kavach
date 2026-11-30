// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.time`'s `Date`, `Time` and `DateTime` read by `json.decode` from
//! their ISO 8601 text (spec 2.12), as native code reads them.

use crate::interp::Interp;
use crate::value::{Field, Flow, Value};
use kavach_checker::{Prim, Ty};
use kavach_runtime_core::json::Tree;
use kavach_runtime_core::json::dates::{self, Kind};
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// A `std.time` `Date`, `Time` or `DateTime` (record `def`) from its
    /// ISO 8601 text (spec 2.12).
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
        let int = |v: i64| Value::Int(i128::from(v), Prim::Int);
        let names: &[&str] = match kind {
            Kind::Date => &["year", "month", "day"],
            Kind::Time => &["hour", "minute", "second", "ms"],
            Kind::DateTime => &["date", "time"],
        };
        let part = |name: &str, kind: Kind, n: &[i64]| match self.field_ty(def, name) {
            Some(Ty::Adt(d, _)) => self.date_value(kind, d, n),
            _ => Value::Unit,
        };
        let values: Vec<Value<'a>> = match kind {
            Kind::DateTime => vec![
                part("date", Kind::Date, &n[..3]),
                part("time", Kind::Time, &n[3..]),
            ],
            _ => n.iter().map(|v| int(*v)).collect(),
        };
        Value::Record {
            def,
            name: Rc::from(self.c.resolution.defs[def].name.as_str()),
            fields: names
                .iter()
                .zip(values)
                .map(|(name, value)| Field {
                    name: Rc::from(*name),
                    value,
                    secret: false,
                })
                .collect(),
            args: None,
            life: None,
        }
    }
}
