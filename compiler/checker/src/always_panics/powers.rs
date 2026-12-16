// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The other operations on known values that always panic (spec 1.8): a
//! unary `-` whose result doesn't fit (`-low` with `low: Int8 = -128`),
//! `**` past the type's largest value or to a negative power, and a shift by a negative amount,
//! by the type's width or more, or whose result doesn't fit (`1 << 64`).
//! Each gets the message the run would give.

use super::Known;
use crate::constants::{const_int, fits};
use crate::ty::Prim;
use kavach_ast::*;
use num_bigint::{BigInt, Sign};

impl Known<'_, '_> {
    /// `-x` of a known `x` whose negative doesn't fit the type, as
    /// `-(-128)` in `Int8`. A minus before literals alone is checked as
    /// a constant (`constants.rs`).
    pub(super) fn negate(&mut self, e: &Expr, x: &Expr) {
        if const_int(x).is_none() {
            self.negated(e, x);
        }
    }

    /// `x.neg()`, or `x.abs()` of a negative `x`, a literal's too: -x,
    /// where `x` is known and is its type's smallest value.
    fn negated(&mut self, e: &Expr, x: &Expr) {
        let Some(p) = self.whole(e) else { return };
        let Some(a) = self.value(x) else { return };
        if fits(&a, p) && !fits(&-&a, p) {
            let message = format!(
                "this always panics: integer overflow: -({a}) doesn't fit in {} (spec 1.8)",
                p.name()
            );
            self.errors.push((e.span, message));
        }
    }

    /// A whole number's method that is an operator (14.2), on known values:
    /// `x.add(1)` as `x + 1`, `x.pow(7)` as `x ** 7`, `x.neg()` as `-x`,
    /// and `x.abs()`, which doesn't fit as `-x` doesn't when `x` is negative.
    pub(super) fn int_method(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        if self.whole(base).is_none() || args.iter().any(|a| a.name.is_some()) {
            return;
        }
        let op = match name.name.as_str() {
            "add" => BinaryOp::Add,
            "sub" => BinaryOp::Sub,
            "mul" => BinaryOp::Mul,
            "pow" => BinaryOp::Pow,
            "neg" if args.is_empty() => return self.negated(e, base),
            "abs" if args.is_empty() => {
                if self.value(base).is_some_and(|a| a.sign() == Sign::Minus) {
                    self.negated(e, base);
                }
                return;
            }
            _ => return,
        };
        if let [arg] = args {
            self.binary(e, op, base, &arg.value);
        }
    }

    /// `a ** b`, `a << b` or `a >> b` of known values, of type `p`, that
    /// always panics. `**` of literals alone is checked as a constant.
    pub(super) fn power_or_shift(&mut self, e: &Expr, p: Prim, op: BinaryOp, l: &Expr, r: &Expr) {
        if const_int(e).is_some() {
            return;
        }
        let (Some(a), Some(b)) = (self.value(l), self.value(r)) else {
            return;
        };
        if !fits(&a, p) {
            return;
        }
        if op == BinaryOp::Pow && b.sign() == Sign::Minus {
            let message = format!(
                "this always panics: {a} ** {b}: a whole number to a negative power isn't whole; use floats (spec 1.8)"
            );
            self.errors.push((e.span, message));
            return;
        }
        let fine = match op {
            BinaryOp::Pow => match power(&a, &b) {
                Some(v) => v.is_some_and(|v| fits(&v, p)),
                None => true,
            },
            _ => match (width(p), u32::try_from(&b)) {
                (None, _) => true,
                (Some(w), Ok(s)) if s < w => op == BinaryOp::Shr || fits(&(&a << s), p),
                (Some(_), _) => false,
            },
        };
        if !fine {
            let message = format!(
                "this always panics: integer overflow: {a} {} {b} doesn't fit in {} (spec 1.8)",
                op.as_str(),
                p.name()
            );
            self.errors.push((e.span, message));
        }
    }
}

/// `a ** b`: `None` when it surely fits, `Some(None)` when it is surely
/// too big for any type. `b` is not negative.
fn power(a: &BigInt, b: &BigInt) -> Option<Option<BigInt>> {
    match u32::try_from(b) {
        Ok(exp) if exp <= 128 => Some(Some(a.pow(exp))),
        // 0, 1 and -1 stay small to any power.
        _ if a.bits() <= 1 => None,
        _ => Some(None),
    }
}

/// The width in bits of whole-number type `p`, which a shift must stay
/// under; `None` for a type with other limits (`Int<range: …>`).
fn width(p: Prim) -> Option<u32> {
    if matches!(p, Prim::Ranged(..)) {
        return None;
    }
    let (lo, hi) = p.int_range()?;
    let size = u128::try_from(hi).ok()? + 1;
    if !size.is_power_of_two() {
        return None;
    }
    Some(size.trailing_zeros() + u32::from(lo < 0))
}
