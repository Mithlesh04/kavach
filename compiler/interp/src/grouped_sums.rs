// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs.group_by(key).map_values(g => g.sum(f))` (spec 14.2, decision
//! 0135): one pass over the items, a running sum for each key, with no
//! groups made, as native code runs it (`compiler/lower/src/grouped_sums.rs`).
//! The checker's `grouped_sum` says which calls are one. And what every
//! `sum` adds: its numbers in the type of the total, from its zero.

use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Eval, Field, Value};
use kavach_ast::{BinaryOp, Expr, Span};
use kavach_checker::{Prim, Ty};
use kavach_runtime_core::math::exact::ExactSum;
use std::rc::Rc;

/// One key's sum so far.
enum Running<'a> {
    Exact(Box<ExactSum>),
    Total(Value<'a>),
}

impl<'a> Interp<'a> {
    /// `e` worked out as a sum per key, or `None` when it isn't one.
    pub(crate) fn grouped_sum(&mut self, e: &'a Expr) -> Option<Eval<'a>> {
        let parts = kavach_checker::grouped_sum(e, &self.c.expr_types, &self.c.resolution)?;
        let sum_span = parts.sum.span;
        let float = (self.sum_type(sum_span)).filter(|p| matches!(p, Prim::Float | Prim::Float32));
        Some(self.sum_per_key(parts.items, parts.key, parts.value, float, sum_span))
    }

    fn sum_per_key(
        &mut self,
        items: &'a Expr,
        key: &'a Expr,
        value: &'a Expr,
        float: Option<Prim>,
        span: Span,
    ) -> Eval<'a> {
        let items = self.eval(items)?;
        let (key, value) = (self.eval(key)?, self.eval(value)?);
        // A table's rows are its field `kept` (`stdlib/table/table.kav`).
        let items = match items {
            Value::Record { fields, .. } => (fields.into_list().into_iter())
                .find(|f| &*f.name == "kept")
                .map_or(Value::Unit, Field::into_value),
            v => v,
        };
        let Value::List(items) = items else {
            return Err(self.panic("`group_by` here needs a list", span));
        };
        // Each key's place in `sums`, in the order first seen.
        let mut places = MapValue::default();
        let mut sums: Vec<Running<'a>> = Vec::new();
        for item in items.iter() {
            let k = self.call_value(key.clone(), vec![item.clone()], span)?;
            let v = self.call_value(value.clone(), vec![item.clone()], span)?;
            let place = places.slot(k);
            let at = match place {
                Value::Int(i, _) => *i as usize,
                _ => {
                    *place = Value::Int(sums.len() as i128, Prim::Int);
                    sums.push(match float {
                        Some(_) => Running::Exact(Box::new(ExactSum::compact())),
                        None => Running::Total(Value::Unit),
                    });
                    sums.len() - 1
                }
            };
            match (&mut sums[at], v) {
                (Running::Exact(s), Value::Float(x)) => s.add(x),
                (Running::Exact(s), Value::Float32(x)) => s.add(f64::from(x)),
                (Running::Total(total), v) => {
                    *total = match std::mem::replace(total, Value::Unit) {
                        Value::Unit => self.summed(v, span),
                        before => self.arith(BinaryOp::Add, before, v, span)?,
                    };
                }
                _ => {}
            }
        }
        let mut out = MapValue::default();
        for ((k, _), sum) in places.into_entries().zip(sums) {
            let v = match (sum, float) {
                (Running::Exact(s), Some(Prim::Float32)) => Value::Float32(s.value32()),
                (Running::Exact(s), _) => Value::Float(s.value()),
                // Checked once, at its end, as `sum` alone is (spec 2.1).
                (Running::Total(v), _) => match self.places_of(&v, span) {
                    Some(p) => self.places_held(v, p, span)?,
                    None => v,
                },
            };
            out.insert(k, v);
        }
        Ok(Value::Map(Rc::new(out)))
    }
}

impl<'a> Interp<'a> {
    /// The number type sum `span` gives; in generic code, the one its `T`
    /// is in the running call.
    pub(crate) fn sum_type(&self, span: Span) -> Option<Prim> {
        let ty = self.type_at(&(span.start, span.end))?;
        match self.concrete(ty) {
            Ty::Prim(p) => Some(p),
            // A function that can fail passes its error on (spec 5.2).
            Ty::Result(ok, _) => match *ok {
                Ty::Prim(p) => Some(p),
                _ => None,
            },
            _ => None,
        }
    }

    /// `v`, one of the numbers sum `span` adds, in the sum's type: an
    /// `Int8` is added as the `Int` its total is (spec 14.2).
    pub(crate) fn summed(&self, v: Value<'a>, span: Span) -> Value<'a> {
        match (v, self.sum_type(span)) {
            (Value::Int(n, _), Some(Prim::Int)) => Value::Int(n, Prim::Int),
            (v, _) => v,
        }
    }

    /// An empty sum, call `span`'s: the zero of the call's type, `0.0` for
    /// a `Float` lambda, as native code gives.
    pub(crate) fn sum_zero(&self, span: Span) -> Value<'a> {
        match self.sum_type(span) {
            Some(Prim::Float) => Value::Float(0.0),
            Some(Prim::Float32) => Value::Float32(0.0),
            Some(p) if p.is_decimal() => crate::bigint::decimal_value(
                kavach_runtime_core::AnyDecimal::parse("0").expect("0 is a number"),
            ),
            Some(Prim::BigInt) => Value::BigInt(Rc::new(0.into())),
            Some(p) if p.is_wide() => Value::Wide(Rc::new(0.into()), p),
            Some(p) if p.is_int() => Value::Int(0, p),
            _ => Value::Int(0, Prim::Int),
        }
    }
}
