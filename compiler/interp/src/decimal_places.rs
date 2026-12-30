// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Decimal<digits: d, places: p>` while the program runs (spec 2.1). Its
//! values are plain decimals: the checker's type says where one is made,
//! and each result there is rounded to `p` places, a half away from zero,
//! and checked against `d` digits. A conversion into one is in
//! `conversions.rs`.

use crate::bigint::{any_decimal, decimal_value};
use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{BinaryOp, Span};
use kavach_checker::{Prim, Ty};

impl<'a> Interp<'a> {
    /// The `Decimal<digits: d, places: p>` the checker gave `span`, if it
    /// gave one.
    pub(crate) fn places_at(&self, span: Span) -> Option<Prim> {
        let p = match self.type_at(&(span.start, span.end))? {
            Ty::Prim(p) => *p,
            // In a generic function, the running call's `T` (spec 2.9).
            t @ Ty::Param(_) => match self.concrete(t) {
                Ty::Prim(p) => p,
                _ => return None,
            },
            // Or the one `m[k] op= x` changes under its key.
            Ty::Result(ok, _) | Ty::Optional(ok) => match **ok {
                Ty::Prim(p) => p,
                _ => return None,
            },
            _ => return None,
        };
        matches!(p, Prim::Places(..)).then_some(p)
    }

    /// The `Decimal<digits: d, places: p>` at `span` when operand `v` is
    /// a decimal; asked at every operator, so an operand of another kind
    /// costs no lookup.
    #[inline]
    pub(crate) fn places_of(&self, v: &Value<'a>, span: Span) -> Option<Prim> {
        match v {
            Value::Decimal(_) | Value::BigDecimal(_) => self.places_at(span),
            _ => None,
        }
    }

    /// `x op y` in type `p`: the result rounded to its places; one with
    /// more digits than it holds panics, as overflow does (spec 5.6).
    pub(crate) fn places_arith(
        &mut self,
        op: BinaryOp,
        x: Value<'a>,
        y: Value<'a>,
        p: Prim,
        span: Span,
    ) -> Eval<'a> {
        let made = self.arith(op, x.clone(), y.clone(), span)?;
        match fit(&made, p) {
            Some(v) => Ok(v),
            None => Err(self.panic(
                format!(
                    "decimal overflow: {} {} {} doesn't fit in {}",
                    x.display(),
                    op.as_str(),
                    y.display(),
                    p.name()
                ),
                span,
            )),
        }
    }

    /// A call's result `v` in type `p`: `d.round(n)` and `xs.sum(f)` can
    /// give one with more digits than it holds, which panics, as overflow
    /// does (spec 2.1, 5.6).
    pub(crate) fn places_held(&mut self, v: Value<'a>, p: Prim, span: Span) -> Eval<'a> {
        match fit(&v, p) {
            Some(v) => Ok(v),
            None => {
                let why = format!(
                    "decimal overflow: {} doesn't fit in {}",
                    v.display(),
                    p.name()
                );
                Err(self.panic(why, span))
            }
        }
    }
}

/// Decimal `v` as type `p` holds it, rounded; `None` when it doesn't fit.
pub(crate) fn fit<'a>(v: &Value<'a>, p: Prim) -> Option<Value<'a>> {
    let Prim::Places(digits, places) = p else {
        return Some(v.clone());
    };
    let d = any_decimal(v)?;
    d.fit(u32::from(digits), u32::from(places))
        .map(decimal_value)
}

/// Decimal `v` as type `p`, when it fits with no rounding, as JSON gives
/// it (spec 2.12).
pub(crate) fn held<'a>(v: &Value<'a>, p: Prim) -> Option<Value<'a>> {
    let Prim::Places(digits, places) = p else {
        return Some(v.clone());
    };
    let d = any_decimal(v)?;
    d.holds(u32::from(digits), u32::from(places))
        .map(decimal_value)
}
