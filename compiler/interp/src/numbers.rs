// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods of numbers (spec 14.2): `abs`, `min`, `max`, `clamp`, and
//! `div_floor` and `mod` (decision 0051); and by op from the catalog,
//! `near`, `bits`, `round` and `round_even`.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use kavach_checker::Prim;
use kavach_kir::RtOp;

pub(crate) use crate::named_numbers::Named;

impl<'a> Interp<'a> {
    /// A method of a number, or `None` if `recv` and `name` aren't one.
    pub(crate) fn number_method(
        &mut self,
        recv: &Value<'a>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Unit);
        let order = |a: &Value<'a>, b: &Value<'a>| {
            crate::ops::compare(a, b).unwrap_or(std::cmp::Ordering::Equal)
        };
        // The operator interfaces' methods (spec 2.16): `a.add(b)` is `a + b`.
        let number = is_number(recv);
        use kavach_ast::{BinaryOp, UnaryOp};
        let op = match name {
            "add" => Some(BinaryOp::Add),
            "sub" => Some(BinaryOp::Sub),
            "mul" => Some(BinaryOp::Mul),
            "div" => Some(BinaryOp::Div),
            "rem" => Some(BinaryOp::Rem),
            // For whole numbers, `x.pow(n)` is `x ** n` (14.2).
            "pow" => Some(BinaryOp::Pow),
            "bit_and" => Some(BinaryOp::BitAnd),
            "bit_or" => Some(BinaryOp::BitOr),
            _ => None,
        };
        // `Bool` meets `BitAnd`, `BitOr` and `BitNot` as `and`, `or` and
        // `not`, both sides worked out (spec 2.16).
        if let Value::Bool(a) = recv {
            let b = matches!(arg(0), Value::Bool(true));
            return Ok(match name {
                "bit_and" => Some(Value::Bool(*a && b)),
                "bit_or" => Some(Value::Bool(*a || b)),
                "bit_not" => Some(Value::Bool(!*a)),
                _ => None,
            });
        }
        match (number, op, name) {
            (true, Some(op), _) => {
                // In a `Decimal<digits: …, places: …>` (spec 2.1).
                return match self.places_of(recv, span) {
                    Some(p) => self.places_arith(op, recv.clone(), arg(0), p, span),
                    None => self.arith(op, recv.clone(), arg(0), span),
                }
                .map(Some);
            }
            (true, None, "neg") => return self.unary(UnaryOp::Neg, recv.clone(), span).map(Some),
            (true, None, "bit_not") => {
                return self.unary(UnaryOp::BitNot, recv.clone(), span).map(Some);
            }
            (true, None, "text") => return self.number_text(recv, args, span).map(Some),
            (true, None, "compare") => {
                let n = order(recv, &arg(0)) as i8;
                return Ok(Some(Value::Int(i128::from(n), Prim::Int)));
            }
            _ => {}
        }
        let Some(which) = Named::of(name) else {
            return Ok(None);
        };
        self.number_named(recv, which, name, args, span)
    }

    /// Method `which` of number `recv`, named `name`, or `None` if `recv`
    /// has none: `number_method` past the methods of the operators, for
    /// a call that found `which` once (`compiled/methods.rs`).
    pub(crate) fn number_named(
        &mut self,
        recv: &Value<'a>,
        which: Named,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Unit);
        let order = |a: &Value<'a>, b: &Value<'a>| {
            crate::ops::compare(a, b).unwrap_or(std::cmp::Ordering::Equal)
        };
        if let Some(v) = self.plain_bounds(recv, which, args, span)? {
            return Ok(Some(v));
        }
        Ok(Some(match (recv, which) {
            (Value::Int(n, p), Named::Abs) => {
                match n.checked_abs().and_then(|a| crate::ops::fits(a, *p)) {
                    Some(a) => Value::Int(a, *p),
                    None => {
                        return Err(self.panic(
                            format!("integer overflow: -({n}) doesn't fit in {}", p.name()),
                            span,
                        ));
                    }
                }
            }
            (Value::Float(f), Named::Abs) => Value::Float(f.abs()),
            (Value::Int(n, _), Named::IsEven | Named::IsOdd) => {
                Value::Bool((n % 2 != 0) == (which == Named::IsOdd))
            }
            (Value::Int(n, p), Named::Bits) => {
                let which = ["count_ones", "leading_zeros"]
                    .iter()
                    .position(|w| *w == name);
                let width = match p {
                    Prim::Int8 | Prim::UInt8 => 8,
                    Prim::Int16 | Prim::UInt16 => 16,
                    Prim::Int32 | Prim::UInt32 => 32,
                    Prim::Bits(n, _) => u32::from(*n),
                    _ => 64,
                };
                let count = kavach_runtime_core::math::bit_count(
                    *n as u64,
                    width,
                    which.unwrap_or(2) as i64,
                );
                Value::Int(i128::from(count), Prim::Int)
            }
            // `x - floor(x)`, as WGSL's `fract` (spec 14.2).
            (Value::Float(f), Named::Fract) => Value::Float(f - f.floor()),
            (Value::Float32(f), Named::Fract) => Value::Float32(f - f.floor()),
            (Value::Float32(f), Named::Abs) => Value::Float32(f.abs()),
            (Value::Float(f), Named::IsNan) => Value::Bool(f.is_nan()),
            (Value::Float(f), Named::IsFinite) => Value::Bool(f.is_finite()),
            (Value::Float(f), Named::IsInfinite) => Value::Bool(f.is_infinite()),
            (Value::Float32(f), Named::IsNan) => Value::Bool(f.is_nan()),
            (Value::Float32(f), Named::IsFinite) => Value::Bool(f.is_finite()),
            (Value::Float32(f), Named::IsInfinite) => Value::Bool(f.is_infinite()),
            // Rounded down, through `/` and `%`, so a 0 or an overflow
            // panics as they do (decision 0051).
            (Value::Int(..), Named::DivFloor | Named::Mod) => {
                use kavach_ast::BinaryOp::{Div, Rem};
                // `mod` needs no quotient: `Int.MIN.mod(-1)` is 0, as `%`.
                let q = match which {
                    Named::DivFloor => self.arith(Div, recv.clone(), arg(0), span)?,
                    _ => Value::Int(0, Prim::Int),
                };
                // The quotient's remainder may be out of a range the
                // quotient is in: `6.div_floor(2)` in `1..=6`.
                let r = match (which, recv, arg(0)) {
                    (Named::DivFloor, Value::Int(a, p), Value::Int(b, _)) => Value::Int(a % b, *p),
                    _ => self.arith(Rem, recv.clone(), arg(0), span)?,
                };
                let (Value::Int(q, _), Value::Int(r, p), Value::Int(n, _)) = (q, r, arg(0)) else {
                    return Ok(None);
                };
                let adjust = r != 0 && (r < 0) != (n < 0);
                match (which, adjust) {
                    (Named::DivFloor, true) => Value::Int(q - 1, p),
                    (Named::DivFloor, false) => Value::Int(q, p),
                    (_, true) => Value::Int(r + n, p),
                    (_, false) => Value::Int(r, p),
                }
            }
            (Value::Wide(a, p), Named::DivFloor | Named::Mod) => {
                let Value::Wide(b, _) = arg(0) else {
                    return Ok(None);
                };
                let floor = which == Named::DivFloor;
                // The quotient first, as its panic names `/`.
                let q = floor.then(|| self.wide_op("/", a, &b, *p, span));
                let q = q.transpose()?;
                let Value::Wide(r, _) = self.wide_op("%", a, &b, *p, span)? else {
                    return Ok(None);
                };
                let zero = kavach_runtime_core::BigInt::from(0);
                let adjust = *r != zero && (*r < zero) != (*b < zero);
                let n = match q {
                    Some(Value::Wide(q, _)) => &*q - i32::from(adjust),
                    _ if adjust => &*r + &*b,
                    _ => (*r).clone(),
                };
                Value::Wide(std::rc::Rc::new(n), *p)
            }
            (Value::Decimal(d), Named::Abs) => {
                Value::Decimal(if d.mantissa < 0 { d.neg() } else { *d })
            }
            // Past the 128-bit form: a `Decimal` has no smallest value (14.2).
            (Value::BigDecimal(d), Named::Abs)
                if order(
                    recv,
                    &Value::Decimal(kavach_runtime_core::Decimal::from_int(0)),
                )
                .is_lt() =>
            {
                crate::bigint::decimal_value(
                    kavach_runtime_core::AnyDecimal::Big((**d).clone()).neg(),
                )
            }
            (Value::BigDecimal(_), Named::Abs) => recv.clone(),
            (Value::BigInt(n), Named::Abs) if **n < kavach_runtime_core::BigInt::from(0) => {
                Value::BigInt(std::rc::Rc::new(-(**n).clone()))
            }
            (Value::BigInt(_), Named::Abs) => recv.clone(),
            // Wider than 64 bits: `-x` at the width, so the smallest panics.
            (Value::Wide(n, p), Named::Abs) if **n < kavach_runtime_core::BigInt::from(0) => {
                return self.wide_op("neg", n, n, *p, span).map(Some);
            }
            (Value::Wide(..), Named::Abs) => recv.clone(),
            (
                Value::Int(..)
                | Value::Float(_)
                | Value::Float32(_)
                | Value::Decimal(_)
                | Value::BigDecimal(_)
                | Value::BigInt(_)
                | Value::Wide(..),
                Named::Min | Named::Max | Named::Clamp,
            ) => {
                // `NaN` in, `NaN` out (14.2).
                let given = [
                    Some(recv.clone()),
                    args.first().cloned(),
                    args.get(1).cloned(),
                ];
                if let Some(nan) = given.into_iter().flatten().find(crate::ops::is_nan) {
                    return Ok(Some(nan));
                }
                if which == Named::Clamp && order(&arg(0), &arg(1)).is_gt() {
                    return Err(self.panic("contract failed: `clamp` needs `lo <= hi`", span));
                }
                let lower = |a: &Value<'a>, b: &Value<'a>| {
                    if order(a, b).is_le() {
                        a.clone()
                    } else {
                        b.clone()
                    }
                };
                let upper = |a: &Value<'a>, b: &Value<'a>| {
                    if order(a, b).is_ge() {
                        a.clone()
                    } else {
                        b.clone()
                    }
                };
                match which {
                    Named::Min => lower(recv, &arg(0)),
                    Named::Max => upper(recv, &arg(0)),
                    _ => lower(&upper(recv, &arg(0)), &arg(1)),
                }
            }
            _ => return Ok(None),
        }))
    }

    /// `x.text(places:, thousands:)` (spec 14.2), `args` both or `Unit`.
    fn number_text(&mut self, x: &Value<'a>, args: &[Value<'a>], span: Span) -> Eval<'a> {
        use kavach_runtime_core::number_text as nt;
        let text = match (x, args.first()) {
            (Value::Float(f), Some(Value::Int(p, _))) => nt::float_places(*f, *p as i64),
            (Value::Float32(f), Some(Value::Int(p, _))) => {
                nt::float_places(f64::from(*f), *p as i64)
            }
            (_, Some(Value::Int(p, _))) => nt::decimal_places(&x.display(), *p as i64),
            _ => Ok(x.display()),
        };
        let text = text.map_err(|message| self.panic(message, span))?;
        let mark = match args.get(1) {
            Some(Value::Str(m)) => m.to_string(),
            _ => String::new(),
        };
        Ok(self.str_value(&nt::thousands(&text, &mark)))
    }

    /// A number's method the catalog gives op `op` (spec 14.2).
    pub(crate) fn number_op(
        &mut self,
        op: RtOp,
        recv: &Value<'a>,
        name: &str,
        args: &[Value<'a>],
        span: Span,
    ) -> Eval<'a> {
        let arg = args.first().cloned().unwrap_or(Value::Unit);
        Ok(match (op, recv) {
            (RtOp::FloatNear, Value::Float32(f)) => match arg {
                Value::Float32(g) => Value::Bool(kavach_runtime_core::float32_near(*f, g)),
                _ => Value::Bool(false),
            },
            (RtOp::FloatNear, Value::Float(f)) => match arg {
                Value::Float(g) => Value::Bool(kavach_runtime_core::float_near(*f, g)),
                _ => Value::Bool(false),
            },
            (RtOp::FloatBits, Value::Float(f)) => Value::Int(i128::from(f.to_bits()), Prim::UInt64),
            (RtOp::DecRound, _) => {
                let places = match arg {
                    Value::Int(n, _) => n,
                    _ => 0,
                };
                if places < 0 {
                    return Err(self.panic(
                        format!("can't round to {places} places: give 0 or more"),
                        span,
                    ));
                }
                let d = crate::bigint::any_decimal(recv).expect("a decimal");
                let places = u32::try_from(places).unwrap_or(u32::MAX);
                crate::bigint::decimal_value(d.round(places, name == "round_even"))
            }
            _ => return Err(self.panic(format!("{} has no method `{name}`", recv.display()), span)),
        })
    }
}

/// Whether `v` is a number of any type.
pub(crate) fn is_number(v: &Value<'_>) -> bool {
    matches!(
        v,
        Value::Int(..)
            | Value::Float(_)
            | Value::Float32(_)
            | Value::Decimal(_)
            | Value::BigDecimal(_)
            | Value::BigInt(_)
            | Value::Wide(..)
    )
}

/// The exact sum of `values`, floats, rounded once to `p`, `Float` or
/// `Float32` (spec 14.2): the same bits in any order.
pub(crate) fn exact_sum<'a>(values: &[Value<'a>], p: Prim) -> Value<'a> {
    let mut sum = kavach_runtime_core::math::exact::ExactSum::new();
    for v in values {
        match v {
            Value::Float(x) => sum.add(*x),
            Value::Float32(x) => sum.add(f64::from(*x)),
            _ => {}
        }
    }
    match p {
        Prim::Float32 => Value::Float32(sum.value32()),
        _ => Value::Float(sum.value()),
    }
}
