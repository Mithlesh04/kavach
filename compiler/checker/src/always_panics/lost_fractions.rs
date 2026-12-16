// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Warnings about a fraction that a division loses before it is used
//! (spec 1.8, decision 0268): `Float(a / b)` of two whole numbers, which
//! converts what is left, and `net * (vat / 100)` in a `Decimal` with
//! places, which rounds the rate before it multiplies.

use super::Known;
use crate::constants::Exact;
use crate::number_advice::{cast, operation, text};
use crate::ty::{Prim, Ty};
use crate::written_places::places_of;
use kavach_ast::*;
use kavach_resolver::DefKind;

impl Known<'_, '_> {
    /// `Float(a / b)`, and `Float32` and `Decimal`, where a whole number is
    /// divided by another. Two written ones have a warning of their own
    /// (`uneven`).
    pub(super) fn converted_division(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let (ExprKind::Name(id), [arg]) = (&callee.kind, args) else {
            return;
        };
        let ExprKind::Binary(BinaryOp::Div, a, b) = &arg.value.kind else {
            return;
        };
        let builtin = (self.checker.res.uses.get(&id.span.start))
            .is_some_and(|d| self.checker.res.defs[*d].kind == DefKind::Builtin);
        let to = id.name.as_str();
        let fraction = matches!(to, "Float" | "Float32" | "Decimal");
        let written = |x: &Expr| crate::constants::const_int(x).is_some();
        if !builtin || !fraction || self.whole(&arg.value).is_none() || written(a) && written(b) {
            return;
        }
        // `100` beside a converted number is one of its type (2.1).
        let side = |x: &Expr| match written(x) {
            true => x.clone(),
            false => cast(x, to),
        };
        let fix = operation(&side(a), BinaryOp::Div, &side(b));
        let whole = format!("{}.div_floor({})", text(a), text(b));
        let meant = match a.kind {
            ExprKind::Name(_) | ExprKind::Field { .. } | ExprKind::Call { .. } => {
                format!(", or `{to}({whole})` when the whole part is meant")
            }
            _ => String::new(),
        };
        let message = format!(
            "`{}` divides whole numbers, so its fraction is gone before `{to}(…)` converts it: write `{fix}`{meant} (spec 1.8)",
            text(&arg.value)
        );
        self.warnings.push((e.span, message));
    }

    /// `l * r`, with a side that divides in a `Decimal` with places.
    pub(super) fn rounded_rate(&mut self, l: &Expr, r: &Expr) {
        if let Some((n, d, places)) = self.rounded_division(r) {
            let first = multiplied(l, n);
            self.warn_rounded(r, &operation(&first, BinaryOp::Div, d), places);
        } else if let Some((n, d, places)) = self.rounded_division(l) {
            let first = multiplied(n, r);
            self.warn_rounded(l, &operation(&first, BinaryOp::Div, d), places);
        }
    }

    /// `x *= vat / 100`.
    pub(super) fn rounded_rate_assigned(&mut self, x: &Expr, value: &Expr) {
        if let Some((n, d, places)) = self.rounded_division(value) {
            let fix = operation(&multiplied(x, n), BinaryOp::Div, d);
            self.warn_rounded(value, &format!("{} = {fix}", text(x)), places);
        }
    }

    /// The sides of division `e` in a `Decimal` with places, and how many
    /// it has: one that may be rounded. Known numbers may come out with no
    /// more places, and a constant of written numbers is exact or an error
    /// (`written_places.rs`).
    fn rounded_division<'e>(&self, e: &'e Expr) -> Option<(&'e Expr, &'e Expr, u16)> {
        let ExprKind::Binary(BinaryOp::Div, n, d) = &e.kind else {
            return None;
        };
        let Some(Ty::Prim(Prim::Places(_, places))) = self.types.get(&(e.span.start, e.span.end))
        else {
            return None;
        };
        let fits = match (self.exact(n), self.exact(d)) {
            (Some(n), Some(d)) => Exact::combine(fraction(n), BinaryOp::Div, fraction(d))
                .and_then(|v| places_of(&v))
                .is_some_and(|needs| needs <= u32::from(*places)),
            _ => false,
        };
        let written = crate::constants::const_exact(e).is_some();
        (!fits && !written).then_some((&**n, &**d, *places))
    }

    fn warn_rounded(&mut self, division: &Expr, fix: &str, places: u16) {
        let message = format!(
            "`{}` is rounded to {places} places before it is multiplied, so the amount may change. Multiply first, then divide: `{fix}` (spec 2.1)",
            text(division)
        );
        self.warnings.push((division.span, message));
    }
}

/// `digits / 10^scale`, as a fraction.
fn fraction((digits, scale): super::numbers::Exact) -> Exact {
    Exact {
        num: digits,
        den: num_bigint::BigInt::from(10).pow(scale),
    }
}

/// `l * r`.
fn multiplied(l: &Expr, r: &Expr) -> Expr {
    Expr {
        span: l.span,
        kind: ExprKind::Binary(BinaryOp::Mul, Box::new(l.clone()), Box::new(r.clone())),
    }
}
