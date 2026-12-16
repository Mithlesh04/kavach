// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Constants of whole-number literals (spec 2.1, decision 0041), worked
//! out exactly: one that doesn't fit `Int` is a `BigInt` when no type is
//! written, and one that doesn't fit the written type is an error.

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use num_bigint::{BigInt, Sign};

/// The most bits a constant power may have, so `2 ** 2 ** 40` doesn't
/// fill the compiler's memory: such a power is left to run time.
const MAX_BITS: u64 = 1 << 20;

/// The exact value of `e` when it is whole-number literals joined by
/// `+ - * / % **` and a minus; `None` otherwise, or when it can't be
/// worked out (a division by zero, a negative or huge exponent).
pub(crate) fn const_int(e: &Expr) -> Option<BigInt> {
    match &e.kind {
        ExprKind::Int(n) => Some(BigInt::from(*n)),
        ExprKind::BigInt(digits) => digits.parse().ok(),
        ExprKind::Unary(UnaryOp::Neg, x) => Some(-const_int(x)?),
        ExprKind::Binary(op, l, r) => {
            let (a, b) = (const_int(l)?, const_int(r)?);
            let zero = b.sign() == Sign::NoSign;
            Some(match op {
                BinaryOp::Add => a + b,
                BinaryOp::Sub => a - b,
                BinaryOp::Mul => a * b,
                BinaryOp::Div | BinaryOp::Rem if zero => return None,
                BinaryOp::Div => a / b,
                BinaryOp::Rem => a % b,
                BinaryOp::Pow => {
                    let exp = u32::try_from(&b).ok()?;
                    if a.bits().saturating_mul(u64::from(exp)) > MAX_BITS {
                        return None;
                    }
                    a.pow(exp)
                }
                _ => return None,
            })
        }
        _ => None,
    }
}

/// The smallest and largest value of whole-number type `p`; a `bits`
/// type wider than 64 has limits past `i128` (spec 2.1).
fn range(p: Prim) -> (BigInt, BigInt) {
    if let Prim::Bits(n, signed) = p
        && p.is_wide()
    {
        let n = usize::from(n);
        let one = BigInt::from(1);
        return match signed {
            true => (-(&one << (n - 1)), (&one << (n - 1)) - 1),
            false => (BigInt::from(0), (one << n) - 1),
        };
    }
    let (lo, hi) = p.int_range().unwrap_or((i64::MIN.into(), i64::MAX.into()));
    (lo.into(), hi.into())
}

/// Whether `v` fits whole-number type `p`.
pub(crate) fn fits(v: &BigInt, p: Prim) -> bool {
    let (lo, hi) = range(p);
    *v >= lo && *v <= hi
}

/// The smallest and largest value of `p`, as `-128 to 127`.
pub(crate) fn holds_text(p: Prim) -> String {
    let (lo, hi) = range(p);
    format!("{lo} to {hi}")
}

/// What to write instead when `v` doesn't fit `p`: the smallest bigger
/// type of the same kind (signed or not) that holds it, else `BigInt`.
pub(crate) fn suggestion(v: &BigInt, p: Prim) -> String {
    let signed = [Prim::Int8, Prim::Int16, Prim::Int32, Prim::Int];
    let unsigned = [Prim::UInt8, Prim::UInt16, Prim::UInt32, Prim::UInt64];
    let order = if (unsigned.contains(&p) || matches!(p, Prim::Bits(_, false)))
        && v.sign() != Sign::Minus
    {
        &unsigned
    } else {
        &signed
    };
    match order.iter().find(|q| fits(v, **q)) {
        Some(q) => format!("use `{}`", q.name()),
        None => "use `BigInt`, which holds a whole number of any size".to_string(),
    }
}

impl Checker<'_> {
    /// `-n`, a literal with a minus, whose value fits `p`: one literal of
    /// type `p`, so `-128` is an `Int8` though `128` alone isn't. `None`
    /// for anything else, which the usual rules type.
    fn negative_literal(&mut self, e: &Expr, p: Prim) -> Option<Ty> {
        let ExprKind::Unary(UnaryOp::Neg, inner) = &e.kind else {
            return None;
        };
        // The smallest `Int<bits: 128>`: digits too long for any literal
        // but a long one (spec 2.1).
        if matches!(inner.kind, ExprKind::BigInt(_)) && p.is_wide() {
            self.literals.push((inner.span.start, Ty::Prim(p)));
            return Some(Ty::Prim(p));
        }
        let ExprKind::Int(n) = inner.kind else {
            return None;
        };
        if n <= i64::MAX as u64
            && !matches!(
                p,
                Prim::Int8 | Prim::Int16 | Prim::Int32 | Prim::Bits(..) | Prim::Ranged(..)
            )
        {
            return None;
        }
        self.literals.push((inner.span.start, Ty::Prim(p)));
        Some(Ty::Prim(p))
    }

    /// Whether `x`, after a minus, takes the type `expected` of its place:
    /// `infinity` (spec 1.7), and a long whole literal where a `Decimal`
    /// or a float is expected (2.1), as `-123456789012345678901234567890`.
    pub(crate) fn typed_by_place(&self, x: &Expr, expected: Option<&Ty>) -> bool {
        match x.kind {
            ExprKind::Infinity => true,
            ExprKind::BigInt(_) => expected.is_some_and(|t| {
                matches!(self.inf.resolve(t), Ty::Prim(p)
                    if p.is_decimal() || matches!(p, Prim::Float | Prim::Float32))
            }),
            _ => false,
        }
    }

    /// The type of `e` when it is a constant of whole-number literals the
    /// usual rules can't type: a `BigInt`, or an error for a value that
    /// doesn't fit the type `expected`. `None` leaves `e` to them.
    pub(crate) fn big_constant(&mut self, e: &Expr, expected: Option<&Ty>) -> Option<Ty> {
        let candidate = matches!(
            e.kind,
            ExprKind::Int(_)
                | ExprKind::BigInt(_)
                | ExprKind::Binary(..)
                | ExprKind::Unary(UnaryOp::Neg, _)
        );
        if !candidate {
            return None;
        }
        self.note_decimal_place(e, expected);
        let v = const_int(e)?;
        match expected.map(|t| self.inf.resolve(t)) {
            Some(Ty::Prim(Prim::BigInt)) => {}
            Some(Ty::Prim(p)) if p.is_int() => {
                if fits(&v, p) || (self.range_operand && fits(&v, Prim::Int)) {
                    // A long literal in a type wider than 64 bits is one.
                    if p.is_wide() && matches!(e.kind, ExprKind::BigInt(_)) {
                        self.literals.push((e.span.start, Ty::Prim(p)));
                        return Some(Ty::Prim(p));
                    }
                    return self.negative_literal(e, p);
                }
                let (name, (lo, hi)) = (p.name(), range(p));
                if let Prim::Ranged(..) = p {
                    self.error(
                        e.span,
                        Code::TypeMismatch,
                        format!("`{v}` is not in `{name}`, which holds {lo} to {hi} (spec 2.1)"),
                    );
                    return Some(Ty::Prim(p));
                }
                let fix = suggestion(&v, p);
                // Worked out while compiling, it always overflows (13.6).
                let code = match e.kind {
                    ExprKind::Binary(..) => Code::AlwaysFails,
                    _ => Code::TypeMismatch,
                };
                self.error(
                    e.span,
                    code,
                    format!("`{v}` doesn't fit in `{name}`, which holds {lo} to {hi}: {fix}"),
                );
                return Some(Ty::Prim(p));
            }
            // A long literal where a `Decimal` or a float is expected is
            // one of those.
            Some(Ty::Prim(p)) if matches!(e.kind, ExprKind::BigInt(_)) => {
                self.literals.push((e.span.start, Ty::Prim(p)));
                // A `Decimal<digits: …, places: …>` checks it (2.1).
                if let ExprKind::BigInt(digits) = &e.kind {
                    self.float_texts.push((e.span, digits.clone()));
                }
                return Some(Ty::Prim(p));
            }
            Some(Ty::Prim(_)) => return None,
            // `-9223372036854775808`: the smallest `Int`, whose digits alone
            // don't fit. One literal, which its place may still type.
            _ if fits(&v, Prim::Int) => {
                let ExprKind::Unary(UnaryOp::Neg, x) = &e.kind else {
                    return None;
                };
                let ExprKind::Int(n) = x.kind else {
                    return None;
                };
                if i64::try_from(n).is_ok() {
                    return None;
                }
                let t = self.inf.fresh(VarKind::IntLiteral);
                self.literals.push((x.span.start, t.clone()));
                self.float_texts.push((x.span, n.to_string()));
                self.expr_types.push((x.span, t.clone()));
                return Some(t);
            }
            // Its place may give it a type later (`written_numbers.rs`).
            _ => return None,
        }
        self.big_constants
            .insert((e.span.start, e.span.end), v.to_string());
        Some(Ty::Prim(Prim::BigInt))
    }
}

/// A number as an exact fraction `num / den`, `den` above 0.
#[derive(Clone)]
pub(crate) struct Exact {
    pub(crate) num: BigInt,
    pub(crate) den: BigInt,
}

impl Exact {
    pub(crate) fn whole(n: BigInt) -> Exact {
        Exact {
            num: n,
            den: BigInt::from(1),
        }
    }

    /// A float literal's text (`2.5`, `1_000.0`, `2.5e-3`), exactly.
    pub(crate) fn of_text(text: &str) -> Option<Exact> {
        let text = text.replace('_', "");
        let (number, exponent) = match text.split_once(['e', 'E']) {
            Some((n, e)) => (n.to_string(), e.parse::<i32>().ok()?),
            None => (text, 0),
        };
        let (int, frac) = number.split_once('.').unwrap_or((&number, ""));
        let digits: BigInt = format!("{int}{frac}").parse().ok()?;
        let shift = exponent - frac.len() as i32;
        let ten = BigInt::from(10).pow(shift.unsigned_abs());
        Some(if shift >= 0 {
            Exact::whole(digits * ten)
        } else {
            Exact {
                num: digits,
                den: ten,
            }
        })
    }

    pub(crate) fn combine(a: Exact, op: BinaryOp, b: Exact) -> Option<Exact> {
        let (num, den) = match op {
            BinaryOp::Add => (&a.num * &b.den + &b.num * &a.den, &a.den * &b.den),
            BinaryOp::Sub => (&a.num * &b.den - &b.num * &a.den, &a.den * &b.den),
            BinaryOp::Mul => (&a.num * &b.num, &a.den * &b.den),
            BinaryOp::Div if b.num.sign() == Sign::NoSign => return None,
            BinaryOp::Div => (&a.num * &b.den, &a.den * &b.num),
            BinaryOp::Pow if b.den == BigInt::from(1) => {
                let e = u32::try_from(&b.num).ok()?;
                if a.num.bits().max(a.den.bits()).saturating_mul(u64::from(e)) > MAX_BITS {
                    return None;
                }
                (a.num.pow(e), a.den.pow(e))
            }
            _ => return None,
        };
        let (num, den) = if den.sign() == Sign::Minus {
            (-num, -den)
        } else {
            (num, den)
        };
        Some(Exact { num, den })
    }

    /// The `Float` nearest this value: its first 40 digits and one more
    /// that says whether anything follows, read by Rust's correctly
    /// rounded parser.
    pub(crate) fn to_f64(&self) -> f64 {
        let digits = |n: &BigInt| n.magnitude().to_string().len() as i64;
        let k = 41 + digits(&self.den) - digits(&self.num);
        let (scaled, den) = if k >= 0 {
            (
                self.num.magnitude() * BigInt::from(10).pow(k as u32).magnitude(),
                self.den.magnitude().clone(),
            )
        } else {
            (
                self.num.magnitude().clone(),
                self.den.magnitude() * BigInt::from(10).pow((-k) as u32).magnitude(),
            )
        };
        let (q, r) = (&scaled / &den, &scaled % &den);
        let sticky = u8::from(r != num_bigint::BigUint::default());
        let sign = if self.num.sign() == Sign::Minus {
            "-"
        } else {
            ""
        };
        format!("{sign}{q}{sticky}e{}", -k - 1)
            .parse()
            .unwrap_or(f64::NAN)
    }
}

/// `e` exactly, when it is number literals (whole or not) joined by
/// `+ - * /`, a minus, and `**` with a whole exponent.
pub(crate) fn const_exact(e: &Expr) -> Option<Exact> {
    match &e.kind {
        ExprKind::Int(n) => Some(Exact::whole(BigInt::from(*n))),
        ExprKind::BigInt(digits) => Some(Exact::whole(digits.parse().ok()?)),
        ExprKind::Float(text) => Exact::of_text(text),
        ExprKind::Unary(UnaryOp::Neg, x) => {
            let v = const_exact(x)?;
            Some(Exact { num: -v.num, ..v })
        }
        ExprKind::Binary(op, l, r) => Exact::combine(const_exact(l)?, *op, const_exact(r)?),
        _ => None,
    }
}

impl Checker<'_> {
    /// Notes `e` when it is a constant with an operator: if its type turns
    /// out to be a float, it is rounded once from its exact value
    /// (decision 0043).
    pub(crate) fn note_exact_constant(&mut self, e: &Expr) {
        if !matches!(
            e.kind,
            ExprKind::Binary(..) | ExprKind::Unary(UnaryOp::Neg, _)
        ) {
            return;
        }
        // A zero is left to the float arithmetic, which keeps its sign:
        // `-0.0` is negative zero, as IEEE 754 says, where the exact
        // value has no sign (2.1).
        if let Some(v) = const_exact(e)
            && v.num != BigInt::ZERO
        {
            self.exact_constants.push(((e.span.start, e.span.end), v));
        }
    }

    /// Notes `const name = value` when `value` is a constant of number
    /// literals, or another such constant's name (spec 1.8, 2.1).
    pub(crate) fn note_exact_name(&mut self, pattern: &Pattern, value: &Expr, mutable: bool) {
        if let (false, PatternKind::Binding(id)) = (mutable, &pattern.kind)
            && self.is_exact(value)
            && let Some(&def) = self.decl.get(&id.span.start)
        {
            self.sizes.exact.insert(def);
        }
    }

    /// Whether `e` is a constant worked out exactly: number literals, or
    /// the name of a `const` set to them.
    pub(crate) fn is_exact(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Name(id) => {
                (self.res.uses.get(&id.span.start)).is_some_and(|d| self.sizes.exact.contains(d))
            }
            _ => const_exact(e).is_some(),
        }
    }
}
