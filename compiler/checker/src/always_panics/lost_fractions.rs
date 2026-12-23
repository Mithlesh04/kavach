// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Warnings about a fraction that a division loses before it is used
//! (spec 1.8, decision 0268): `Float(a / b)` of two whole numbers, which
//! converts what is left, and `net * (vat / 100)` in a `Decimal` with
//! places, which rounds the rate before it multiplies: also in
//! `net * (1 + vat / 100)`, `net.mul(vat / 100)`, and through a `const`.

use super::Known;
use crate::constants::Exact;
use crate::number_advice::{cast, operation, text};
use crate::ty::{Prim, Ty};
use crate::written_places::places_of;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};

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

    /// `l * r`, with a side that is a rate divided in a `Decimal` with
    /// places: `net * (vat / 100)`, `net * (1 + vat / 100)`.
    pub(super) fn rounded_rate(&mut self, l: &Expr, r: &Expr) {
        let (l, r) = (&divided(l), &divided(r));
        for (x, rate, first) in [(l, r, false), (r, l, true)] {
            if let Some(rounded) = self.rate(rate) {
                let amount = match (first, rounded.whole) {
                    (false, true) => after(&exactly(x), &exactly(rate)),
                    (true, true) => after(&exactly(rate), &exactly(x)),
                    (false, _) => multiplied(&exactly(x), &exactly(rate)),
                    (true, _) => multiplied(&exactly(rate), &exactly(x)),
                };
                let fix = written_out(&cast(&amount, rounded.kind.name()));
                return self.warn_rounded(&rounded, &fix);
            }
        }
        for x in [l, r] {
            self.rate_used(x);
        }
    }

    /// `x *= vat / 100`.
    pub(super) fn rounded_rate_assigned(&mut self, x: &Expr, value: &Expr) {
        let value = &divided(value);
        let Some(rounded) = self.rate(value) else {
            return self.rate_used(value);
        };
        let amount = match rounded.whole {
            true => after(&exactly(x), &exactly(value)),
            false => multiplied(&exactly(x), &exactly(value)),
        };
        let fix = written_out(&cast(&amount, rounded.kind.name()));
        self.warn_rounded(&rounded, &format!("{} = {fix}", text(x)));
    }

    /// The rounded rate `e` is: a division, or one with a written number
    /// added or taken away (`1 + vat / 100`, `1 - off / 100`): 1, or any
    /// beside a percentage. Its callers write `vat.div(100)` as
    /// `vat / 100` first (`divided`).
    fn rate(&self, e: &Expr) -> Option<Rate> {
        if let Some(kind) = self.rounded_division(e) {
            return Some(Rate {
                division: e.clone(),
                kind,
                whole: true,
            });
        }
        let ExprKind::Binary(BinaryOp::Add | BinaryOp::Sub, a, b) = &e.kind else {
            return None;
        };
        let (division, beside) = match (written(a), written(b)) {
            (true, false) => (b, a),
            (false, true) => (a, b),
            _ => return None,
        };
        // `5 + tip / 3` is an amount.
        let one = crate::constants::const_int(beside).is_some_and(|n| n == 1.into());
        if !one && !percent(division) {
            return None;
        }
        Some(Rate {
            kind: self.rounded_division(division)?,
            division: (**division).clone(),
            whole: false,
        })
    }

    /// `const rate = vat / 100`, or `let`: a rate, if each use of it
    /// multiplies; a `let` set again has a use that doesn't. A plain
    /// division is one only by 100, 1000, …: `total / 3` is an amount,
    /// rounded on purpose.
    pub(super) fn rate_named(&mut self, name: &Ident, def: DefId, value: &Expr, mutable: bool) {
        let value = &divided(value);
        let Some(rounded) = self.rate(value) else {
            return;
        };
        if rounded.whole && !percent(&rounded.division) {
            return;
        }
        let uses = self.checker.res.uses.iter().filter(|(_, d)| **d == def);
        let keyword = if mutable { "let" } else { "const" };
        let fix = format!("{keyword} {} = {}", name.name, written_out(&exactly(value)));
        let left = uses.map(|(at, _)| *at).collect();
        self.rates.insert(def, NamedRate { rounded, fix, left });
    }

    /// A side of a `*`: the last use of a named rate warns.
    fn rate_used(&mut self, x: &Expr) {
        let ExprKind::Name(id) = &x.kind else { return };
        let Some(&def) = self.checker.res.uses.get(&id.span.start) else {
            return;
        };
        let Some(named) = self.rates.get_mut(&def) else {
            return;
        };
        // By its place, so a use walked twice counts once.
        named.left.remove(&id.span.start);
        if !named.left.is_empty() {
            return;
        }
        if let Some(NamedRate { rounded, fix, .. }) = self.rates.remove(&def) {
            let kind = rounded.kind.name();
            self.warn_rounded(
                &rounded,
                &format!("{fix}`, and `{kind}(Decimal(x) * {})", id.name),
            );
        }
    }

    /// The type of division `e`, a `Decimal` with places, when it may be
    /// rounded. Known numbers may come out with no
    /// more places, and a constant of written numbers is exact or an error
    /// (`written_places.rs`).
    fn rounded_division(&self, e: &Expr) -> Option<Prim> {
        let ExprKind::Binary(BinaryOp::Div, n, d) = &e.kind else {
            return None;
        };
        let Some(Ty::Prim(kind @ Prim::Places(_, places))) =
            self.types.get(&(e.span.start, e.span.end))
        else {
            return None;
        };
        let fits = match (self.exact(n), self.exact(d)) {
            (Some(n), Some(d)) => Exact::combine(fraction(n), BinaryOp::Div, fraction(d))
                .and_then(|v| places_of(&v))
                .is_some_and(|needs| needs <= u32::from(*places)),
            _ => false,
        };
        (!fits && !written(e)).then_some(*kind)
    }

    fn warn_rounded(&mut self, rate: &Rate, fix: &str) {
        let Prim::Places(_, places) = rate.kind else {
            return;
        };
        let message = format!(
            "`{}` is rounded to {places} places before it is multiplied, so the amount may change. Work it out in `Decimal`s, then round once: `{fix}` (spec 2.1)",
            text(&rate.division)
        );
        self.warnings.push((rate.division.span, message));
    }
}

/// A rate rounded before it multiplies: the division that rounds it, its
/// type, and whether it is the `whole` rate.
pub(super) struct Rate {
    division: Expr,
    kind: Prim,
    whole: bool,
}

/// A rate a `const` names, what to write there, and its uses that
/// haven't been seen to multiply.
pub(super) struct NamedRate {
    rounded: Rate,
    fix: String,
    left: std::collections::HashSet<u32>,
}

/// The code to write, whole: each part of it is short already (`cast`),
/// so only one that can't be written at all is `…`.
fn written_out(e: &Expr) -> String {
    super::help::code(e).unwrap_or_else(|| text(e))
}

/// `e` with each `a.div(b)` written `a / b` (2.16), in the arithmetic
/// around it.
fn divided(e: &Expr) -> Expr {
    let kind = match &e.kind {
        ExprKind::Call { callee, args, .. } => match (&callee.kind, &args[..]) {
            (ExprKind::Field { base, name, .. }, [by])
                if name.name == "div" && by.name.is_none() =>
            {
                ExprKind::Binary(
                    BinaryOp::Div,
                    Box::new(divided(base)),
                    Box::new(divided(&by.value)),
                )
            }
            _ => return e.clone(),
        },
        ExprKind::Binary(op @ (BinaryOp::Add | BinaryOp::Sub | BinaryOp::Div), l, r) => {
            ExprKind::Binary(*op, Box::new(divided(l)), Box::new(divided(r)))
        }
        _ => return e.clone(),
    };
    Expr { span: e.span, kind }
}

/// Whether `division` is by 100, 1000 or 10000, as a rate's is.
fn percent(division: &Expr) -> bool {
    let ExprKind::Binary(BinaryOp::Div, _, d) = &division.kind else {
        return false;
    };
    crate::constants::const_int(d)
        .is_some_and(|d| [100, 1000, 10_000].into_iter().any(|p: i64| d == p.into()))
}

/// Whether `e` is worked out from written numbers alone.
fn written(e: &Expr) -> bool {
    crate::constants::const_exact(e).is_some()
}

/// `e` worked out in plain `Decimal`s: each number in it converted, but
/// for the written ones.
fn exactly(e: &Expr) -> Expr {
    match &e.kind {
        _ if written(e) => e.clone(),
        ExprKind::Binary(
            op @ (BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div),
            l,
            r,
        ) => Expr {
            span: e.span,
            kind: ExprKind::Binary(*op, Box::new(exactly(l)), Box::new(exactly(r))),
        },
        _ => cast(e, "Decimal"),
    }
}

/// `l * r`, the sides of a division multiplied first: `n * x / d`.
fn after(l: &Expr, r: &Expr) -> Expr {
    let (n, d) = match (&l.kind, &r.kind) {
        (_, ExprKind::Binary(BinaryOp::Div, n, d)) => (multiplied(l, n), d),
        (ExprKind::Binary(BinaryOp::Div, n, d), _) => (multiplied(n, r), d),
        _ => return multiplied(l, r),
    };
    Expr {
        span: n.span,
        kind: ExprKind::Binary(BinaryOp::Div, Box::new(n), d.clone()),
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
