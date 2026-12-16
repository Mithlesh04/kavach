// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A whole number written alone where a float goes (spec 2.1, decision
//! 0268): `const f: Float = 2`, `area(2)`, `x * 2`, `1 + 1.50`. Nothing
//! else turns a whole number into a float with no conversion written, so
//! each place that allows it calls `whole_as_float` itself; anywhere
//! else, the two types stay apart (`infer.rs`).

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use crate::written_numbers::Op;
use kavach_ast::*;
use num_bigint::{BigInt, Sign};

/// A whole number taken as a float, checked once every type is known.
#[derive(Clone, Debug)]
pub(crate) struct WholeFloat {
    pub(crate) span: Span,
    value: BigInt,
    /// `-0`, which a whole number has no sign for.
    minus_zero: bool,
    ty: Ty,
}

/// The literal and the value of a whole number written alone, with or
/// without a minus and parentheses: `2`, `-1_000`, `(2)`. Arithmetic is
/// not one, even on literals: `7 / 2` is the `Int` 3 (spec 1.8).
fn written_whole(e: &Expr) -> Option<(&Expr, BigInt)> {
    match &e.kind {
        ExprKind::Int(n) => Some((e, BigInt::from(*n))),
        ExprKind::BigInt(digits) => Some((e, digits.parse().ok()?)),
        ExprKind::Unary(UnaryOp::Neg, x) if !matches!(x.kind, ExprKind::Unary(..)) => {
            written_whole(x).map(|(literal, v)| (literal, -v))
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// `e` as the float it is given to: `want` is `Float` or `Float32`
    /// itself, as a declaration or the receiver says it. A type the call
    /// works out is a variable here, whatever it holds by now, so
    /// `add(x, 2)` for a `<T>` and `[2.5, 1]` stay errors, as a union is.
    /// A `Float?` is filled with a `Float`.
    pub(crate) fn whole_given(&mut self, e: &Expr, want: &Ty) -> Option<Ty> {
        match want {
            Ty::Prim(Prim::Float | Prim::Float32) => self.whole_as_float(e, want),
            Ty::Optional(inner) => match &**inner {
                t @ Ty::Prim(Prim::Float | Prim::Float32) => self.whole_as_float(e, t),
                _ => None,
            },
            _ => None,
        }
    }

    /// `whole_as_float` for an `l` already checked as a whole number, as
    /// the left side of `2 * x` is before `x`'s type is known: what that
    /// noted is taken back.
    pub(crate) fn whole_checked(&mut self, l: &Expr, float: &Ty) -> Option<Ty> {
        let float = self.inf.resolve(float);
        if !self.is_float(&float) {
            return None;
        }
        let (literal, _) = written_whole(l)?;
        let at = literal.span.start;
        if let Some(i) = self.literals.iter().rposition(|(start, _)| *start == at) {
            self.literals.remove(i);
        }
        if let Some(i) = self.float_texts.iter().rposition(|(s, _)| s.start == at) {
            self.float_texts.remove(i);
        }
        self.whole_as_float(l, &float)
    }

    /// The written whole number `e` as a float of type `float`: the type
    /// it is given to, or that of the operand beside it.
    pub(crate) fn whole_as_float(&mut self, e: &Expr, float: &Ty) -> Option<Ty> {
        if !self.is_float(float) {
            return None;
        }
        let (literal, value) = written_whole(e)?;
        let at = literal.span.start;
        for x in [literal, e] {
            self.expr_types.push((x.span, float.clone()));
        }
        self.literals.push((at, float.clone()));
        self.sizes.written.floats.push(WholeFloat {
            span: e.span,
            minus_zero: !std::ptr::eq(literal, e) && value.sign() == Sign::NoSign,
            value,
            ty: float.clone(),
        });
        Some(float.clone())
    }

    /// Whether `t` is `Float` or `Float32`, or a float literal's type.
    pub(crate) fn is_float(&self, t: &Ty) -> bool {
        match self.inf.resolve(t) {
            Ty::Prim(p) => matches!(p, Prim::Float | Prim::Float32),
            Ty::Var(v) => self.inf.kind(v) == VarKind::FloatLiteral,
            _ => false,
        }
    }

    /// `t` as the type of a value that isn't given a number type itself,
    /// but worked out beside one or by a call: no whole number inside it
    /// is taken as a float, nor a range's value as an `Int`. So the 1 of
    /// `x * (if c { 1 } else { 2 })`, of `xs + [1]` and of
    /// `add<Float>(1, x)` stays an `Int` (spec 2.1).
    pub(crate) fn beside(&mut self, t: &Ty) -> Ty {
        self.inf.hide_numbers(t)
    }

    /// What the right side of an operator is told of `l`, its left, of
    /// type `lt`: nothing of a whole number written alone, whose type the
    /// right side may decide, as in `2 * (if c { 1.5 } else { x })`.
    pub(crate) fn beside_left(&mut self, l: &Expr, lt: &Ty) -> Option<Ty> {
        match written_whole(l) {
            Some(_) => None,
            None => Some(self.beside(lt)),
        }
    }

    /// `want`, where a value goes: `beside` when the call or the literal
    /// around it is still working part of it out.
    pub(crate) fn worked_out(&mut self, want: &Ty) -> Ty {
        match self.inf.has_var(want) {
            true => self.inf.hide_numbers(want),
            false => want.clone(),
        }
    }

    /// Notes that the number taken as a float last is a side of `l op r`,
    /// of type `float`: a `**` is checked against that (`Op::Power`).
    pub(crate) fn note_power(&mut self, op: BinaryOp, l: &Expr, float: &Ty) {
        if op == BinaryOp::Pow {
            self.note_op(l.span, Op::Power, float);
        }
    }

    /// Each written whole number taken as a float is one that float holds
    /// exactly (spec 2.1). Beside a written number that turned out to be
    /// a `Decimal` or a `T`, it isn't a float, so it stays an error.
    pub(crate) fn check_whole_floats(&mut self, floats: Vec<WholeFloat>) {
        for w in floats {
            let value = &w.value;
            let p = match self.inf.resolve(&w.ty) {
                Ty::Prim(p @ (Prim::Float | Prim::Float32)) => p,
                Ty::Var(_) => Prim::Float,
                Ty::Error => continue,
                // `const d: Decimal = 1 + 1.50`: a `Decimal` holds every
                // whole number. `price * 1.05 ** 3`: the `**` is the
                // error (1.8).
                Ty::Prim(p) if p.is_decimal() => continue,
                _ => {
                    let shown = self.show(&w.ty);
                    let message = format!(
                        "`{value}` is beside a number with a fraction, which is {} here: write it with a point too, `{value}.0` (spec 2.1)",
                        crate::op_impls::a_shown(&shown)
                    );
                    self.error(w.span, Code::TypeMismatch, message);
                    continue;
                }
            };
            let name = p.name();
            if w.minus_zero {
                let message = format!(
                    "a whole number has no minus zero, and a `{name}` has one: write `0`, or `-0.0` when its sign is meant (spec 2.1)"
                );
                self.error(w.span, Code::TypeMismatch, message);
            } else if !holds(p, value) {
                let message = format!(
                    "a `{name}` can't hold `{value}` exactly: write `{value}.0` to take the nearest `{name}`, or keep every digit in a `Decimal` or a `BigInt` (spec 2.1)"
                );
                self.error(w.span, Code::TypeMismatch, message);
            }
        }
    }
}

/// Whether float type `p` holds `v` exactly: its digits in base 2, without
/// the zeros at their end, fit the type's, and it isn't too large.
pub(crate) fn holds(p: Prim, v: &BigInt) -> bool {
    let (digits, largest) = match p {
        Prim::Float32 => (f32::MANTISSA_DIGITS, f32::MAX_EXP),
        _ => (f64::MANTISSA_DIGITS, f64::MAX_EXP),
    };
    let zeros = v.trailing_zeros().unwrap_or(0);
    v.bits() - zeros <= u64::from(digits) && v.bits() <= u64::from(largest.unsigned_abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_holds_a_whole_number_exactly_or_not() {
        let two = BigInt::from(2);
        let cases = [
            (Prim::Float, BigInt::from(0), true),
            (Prim::Float, two.pow(53), true),
            (Prim::Float, two.pow(53) + 1, false),
            (Prim::Float, -two.pow(53) - 1, false),
            (Prim::Float, two.pow(53) + 2, true),
            (Prim::Float, two.pow(1023), true),
            (Prim::Float, two.pow(1024), false),
            (Prim::Float, BigInt::from(10).pow(22), true),
            (Prim::Float, BigInt::from(10).pow(23), false),
            (Prim::Float32, two.pow(24), true),
            (Prim::Float32, two.pow(24) + 1, false),
            (Prim::Float32, two.pow(127), true),
            (Prim::Float32, two.pow(128), false),
        ];
        for (p, v, want) in cases {
            assert_eq!(holds(p, &v), want, "{v} in {}", p.name());
            // The nearest float, read back, is the number itself or not.
            let text = v.to_string();
            let back = match p {
                Prim::Float32 => text.parse::<f32>().map(f64::from),
                _ => text.parse::<f64>(),
            };
            let back = back.expect("a number");
            let same = back.is_finite() && format!("{back:.0}") == text;
            assert_eq!(same, want, "{v} read back");
        }
    }
}
