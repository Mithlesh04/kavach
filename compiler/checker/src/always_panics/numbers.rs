// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Known numbers that always panic beyond `Int` arithmetic (spec 2.1): a
//! conversion of a known value into a type it doesn't fit (`Int8(300)`),
//! a `Decimal` or `BigInt` `/` or `%` by a known `0`, and arithmetic on
//! known `Decimal<digits: d, places: p>` values whose result doesn't fit.
//! And `clamp` with known bounds the wrong way round (14.2, 7.7), and a
//! `Duration` unit of a known number too large for it (`n.days`, 14.4).

use super::{DIVIDE_BY_ZERO, Holds, Known};
use crate::constants::fits;
use crate::ty::{Prim, Ty};
use kavach_ast::*;
use kavach_resolver::DefKind;
use num_bigint::{BigInt, Sign};

/// A known decimal: `mantissa × 10^-scale`, as a `Decimal` holds it.
pub(crate) type Exact = (BigInt, u32);

/// Number literal `text` as an exact decimal: `99.99` is (9999, 2).
pub(crate) fn parse(text: &str) -> Option<Exact> {
    let text = text.replace('_', "");
    let (number, exponent) = match text.split_once(['e', 'E']) {
        Some((n, e)) => (n.to_string(), e.parse::<i64>().ok()?),
        None => (text, 0),
    };
    let (int, frac) = number.split_once('.').unwrap_or((&number, ""));
    let mantissa: BigInt = format!("{int}{frac}").parse().ok()?;
    let scale = i64::try_from(frac.len()).ok()? - exponent;
    match u32::try_from(scale) {
        Ok(scale) => Some((mantissa, scale)),
        Err(_) => Some((mantissa * ten(u32::try_from(-scale).ok()?), 0)),
    }
}

fn ten(n: u32) -> BigInt {
    BigInt::from(10).pow(n)
}

/// Which of `a` and `b` is larger, exactly.
pub(crate) fn compare(a: &Exact, b: &Exact) -> std::cmp::Ordering {
    (&a.0 * ten(b.1)).cmp(&(&b.0 * ten(a.1)))
}

/// `d` as a `Decimal` prints it: `1.50`, `-3`.
pub(super) fn show((m, s): &Exact) -> String {
    let digits = m.magnitude().to_string();
    let sign = if m.sign() == Sign::Minus { "-" } else { "" };
    if *s == 0 {
        return format!("{sign}{digits}");
    }
    let digits = format!("{digits:0>width$}", width = *s as usize + 1);
    let (int, frac) = digits.split_at(digits.len() - *s as usize);
    format!("{sign}{int}.{frac}")
}

/// `d` written as a float literal at `span`.
pub(super) fn written(d: &Exact, span: Span) -> Expr {
    let mut text = show(&(d.0.magnitude().clone().into(), d.1));
    if d.1 == 0 {
        text.push_str(".0");
    }
    let number = Expr {
        kind: ExprKind::Float(text),
        span,
    };
    match d.0.sign() {
        Sign::Minus => Expr {
            kind: ExprKind::Unary(UnaryOp::Neg, Box::new(number)),
            span,
        },
        _ => number,
    }
}

/// `(m, s)` rounded half away from zero to `places`.
fn round((m, s): &Exact, places: u32) -> Exact {
    if *s <= places {
        return (m.clone(), *s);
    }
    let drop = ten(s - places);
    let (q, r) = (m / &drop, m % &drop);
    let up = r.magnitude() * 2u32 >= *drop.magnitude();
    let q = match (up, m.sign() == Sign::Minus) {
        (true, true) => q - 1,
        (true, false) => q + 1,
        (false, _) => q,
    };
    (q, places)
}

/// `infinity` or `-infinity`, as it prints.
fn infinite(e: &Expr) -> Option<&'static str> {
    match &e.kind {
        ExprKind::Infinity => Some("inf"),
        ExprKind::Unary(UnaryOp::Neg, x) if matches!(x.kind, ExprKind::Infinity) => Some("-inf"),
        _ => None,
    }
}

/// Whether `d` fits `Decimal<digits: digits, places: places>`, rounded
/// to its places as the run does.
fn fits_places(d: &Exact, digits: u16, places: u16) -> bool {
    let (m, s) = round(d, u32::from(places));
    let limit = ten(u32::from(digits.saturating_sub(places)) + s);
    *m.magnitude() < *limit.magnitude()
}

impl Known<'_, '_> {
    /// The exact value of `e` when the compiler knows it: a number literal,
    /// a known whole number, or a `const` set to a decimal literal.
    pub(super) fn exact(&self, e: &Expr) -> Option<Exact> {
        if let Some(v) = self.value(e) {
            return Some((v, 0));
        }
        match &e.kind {
            ExprKind::Float(text) => parse(text),
            ExprKind::Unary(UnaryOp::Neg, x) => self.exact(x).map(|(m, s)| (-m, s)),
            ExprKind::Name(id) => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                match self.consts.get(d).or_else(|| self.lets.get(d))? {
                    Holds::Exact(x) => Some(x.clone()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Whether `e` is a float: the 2 of `x * 2` may be one (spec 2.1),
    /// and then no whole-number rule is about it.
    pub(super) fn is_float(&self, e: &Expr) -> bool {
        let ty = self.types.get(&(e.span.start, e.span.end));
        matches!(ty, Some(Ty::Prim(Prim::Float | Prim::Float32)))
    }

    /// A known float literal kept as written, for `holds`.
    pub(super) fn decimal_literal(&self, e: &Expr) -> Option<Holds> {
        match &e.kind {
            ExprKind::Float(_) | ExprKind::Unary(UnaryOp::Neg, _) => {
                self.exact(e).map(Holds::Exact)
            }
            _ => None,
        }
    }

    /// `x /= 0` or `x %= 0`, as `x / 0` is (spec 1.8), whatever place `x`
    /// is; a dict's entry is read as an optional.
    pub(super) fn zero_assigned(&mut self, s: &Stmt, x: &Expr, value: &Expr) {
        let exact = match self.types.get(&(x.span.start, x.span.end)) {
            Some(Ty::Prim(p)) => *p,
            Some(Ty::Optional(t)) => match **t {
                Ty::Prim(p) => p,
                _ => return,
            },
            _ => return,
        };
        let zero = match exact.is_int() {
            true => self.value(value).is_some_and(|b| b.sign() == Sign::NoSign),
            false if exact.is_decimal() || exact == Prim::BigInt => {
                (self.exact(value)).is_some_and(|(m, _)| m.sign() == Sign::NoSign)
            }
            false => false,
        };
        if zero {
            self.errors.push((s.span, DIVIDE_BY_ZERO.to_string()));
        }
    }

    /// `a / b`, `a % b` or `a op b` on `Decimal`s and `BigInt`s; true when
    /// `e` is one, so the whole-number rules don't look at it.
    pub(super) fn decimal_binary(&mut self, e: &Expr, op: BinaryOp, l: &Expr, r: &Expr) -> bool {
        let p = match self.types.get(&(e.span.start, e.span.end)) {
            Some(Ty::Prim(p)) if p.is_decimal() || *p == Prim::BigInt => *p,
            _ => return false,
        };
        if matches!(op, BinaryOp::Div | BinaryOp::Rem) {
            if self.exact(r).is_some_and(|(m, _)| m.sign() == Sign::NoSign) {
                self.errors.push((e.span, DIVIDE_BY_ZERO.to_string()));
            } else if op == BinaryOp::Div && p == Prim::BigInt {
                self.uneven(e, l, r);
            }
            return true;
        }
        let Prim::Places(digits, places) = p else {
            return true;
        };
        // A step of a constant worked out exactly never runs (2.1).
        if self.checker.in_fitted(e.span) {
            return true;
        }
        let (Some(a), Some(b)) = (self.exact(l), self.exact(r)) else {
            return true;
        };
        // A side that doesn't fit the type has its own error (2.1): one
        // mistake, one message (13.6).
        if !fits_places(&a, digits, places) || !fits_places(&b, digits, places) {
            return true;
        }
        let scale = a.1.max(b.1);
        let up = |(m, s): &Exact| m * ten(scale - s);
        let (v, sign) = match op {
            BinaryOp::Add => ((up(&a) + up(&b), scale), "+"),
            BinaryOp::Sub => ((up(&a) - up(&b), scale), "-"),
            BinaryOp::Mul => ((&a.0 * &b.0, a.1 + b.1), "*"),
            _ => return true,
        };
        if !fits_places(&v, digits, places) {
            let message = format!(
                "this always panics: decimal overflow: {} {sign} {} doesn't fit in {} (spec 2.1)",
                show(&a),
                show(&b),
                p.name()
            );
            self.errors.push((e.span, message));
        }
        true
    }

    /// `Int8(300)`, `UInt8(-1)`, `Int8('é')`, `Decimal<digits: 4,
    /// places: 2>(100)`: a known value converted into a number type it
    /// doesn't fit. Under `try` it fails instead, so it isn't one.
    pub(super) fn conversion(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let (ExprKind::Name(id), [arg]) = (&callee.kind, args) else {
            return;
        };
        let Some(def) = self.checker.res.uses.get(&id.span.start) else {
            return;
        };
        let def = &self.checker.res.defs[*def];
        let named =
            Prim::from_name(&def.name).is_some() || matches!(def.name.as_str(), "UInt" | "Decimal");
        if !matches!(def.kind, DefKind::Builtin) || !named || arg.name.is_some() {
            return;
        }
        let Some(Ty::Prim(p)) = self.types.get(&(e.span.start, e.span.end)) else {
            return;
        };
        let p = *p;
        let v = &arg.value;
        // `Char(n)`: a code point that isn't a character's.
        if p == Prim::Char {
            let point = self.value(v);
            let char_of = |n: &BigInt| u32::try_from(n).ok().and_then(char::from_u32);
            if let Some(n) = point.filter(|n| char_of(n).is_none()) {
                let message =
                    format!("this always panics: {n} is not a character's code point (spec 2.1)");
                self.errors.push((e.span, message));
            }
            return;
        }
        let shown = match &v.kind {
            ExprKind::Char(c) => c.to_string(),
            // `Int(infinity)`: no whole number is.
            _ if infinite(v).is_some() && (p.is_int() || p == Prim::BigInt || p.is_decimal()) => {
                infinite(v).unwrap_or_default().to_string()
            }
            _ => match self.exact(v) {
                Some(x) => show(&x),
                None => return,
            },
        };
        let fit = match (&v.kind, p) {
            _ if infinite(v).is_some() => false,
            (ExprKind::Char(c), p) if p.is_int() => fits(&BigInt::from(u32::from(*c)), p),
            (_, Prim::Places(digits, places)) => match self.exact(v) {
                Some(x) => fits_places(&x, digits, places),
                None => true,
            },
            (ExprKind::Char(_), _) => true,
            (_, p) if p.is_int() => match self.exact(v) {
                Some((m, s)) => fits(&(m / ten(s)), p),
                None => true,
            },
            _ => true,
        };
        if !fit {
            let message = format!(
                "this always panics: {shown} doesn't fit in {} (spec 2.1)",
                p.name()
            );
            self.errors.push((e.span, message));
        }
    }

    /// `x.clamp(lo, hi)` with known bounds, `lo` above `hi` (spec 14.2).
    pub(super) fn clamp(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        let number = match self.types.get(&(base.span.start, base.span.end)) {
            Some(Ty::Prim(p)) => p.is_numeric(),
            _ => false,
        };
        let [lo, hi] = args else { return };
        if name.name != "clamp" || !number || lo.name.is_some() || hi.name.is_some() {
            return;
        }
        let (Some(lo), Some(hi)) = (self.exact(&lo.value), self.exact(&hi.value)) else {
            return;
        };
        let scale = lo.1.max(hi.1);
        if lo.0 * ten(scale - lo.1) > hi.0 * ten(scale - hi.1) {
            let message =
                "this always panics: contract failed: `clamp` needs `lo <= hi` (spec 14.2)";
            self.errors.push((e.span, message.to_string()));
        }
    }

    /// `n.days` with a known `n` whose milliseconds don't fit in an `Int`
    /// (spec 14.4): the run's overflow panic.
    pub(super) fn unit(&mut self, e: &Expr, base: &Expr, name: &Ident) {
        let Some((_, per)) = crate::DURATION_UNITS.iter().find(|(u, _)| *u == name.name) else {
            return;
        };
        if self.whole(base) != Some(Prim::Int) {
            return;
        }
        let Some(n) = self.value(base).filter(|n| fits(n, Prim::Int)) else {
            return;
        };
        if !fits(&(&n * BigInt::from(*per)), Prim::Int) {
            let message = format!(
                "this always panics: integer overflow: {n} * {per} doesn't fit in Int: a `Duration` is a whole number of milliseconds (spec 14.4)"
            );
            self.errors.push((e.span, message));
        }
    }
}
