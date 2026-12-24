// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The methods of numbers by a name found once (`numbers.rs` finds it at
//! each call, compiled code once for a call site), and `min`, `max` and
//! `clamp` of `Float`s and integers worked out with no copies made.

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::Span;
use std::cmp::Ordering;

/// The methods of numbers found by name alone, whatever the number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Named {
    Abs,
    IsEven,
    IsOdd,
    /// `count_ones`, `leading_zeros` and `trailing_zeros`.
    Bits,
    Fract,
    IsNan,
    IsFinite,
    IsInfinite,
    DivFloor,
    Mod,
    Min,
    Max,
    Clamp,
}

impl Named {
    pub(crate) fn of(name: &str) -> Option<Named> {
        Some(match name {
            "abs" => Named::Abs,
            "is_even" => Named::IsEven,
            "is_odd" => Named::IsOdd,
            "count_ones" | "leading_zeros" | "trailing_zeros" => Named::Bits,
            "fract" => Named::Fract,
            "is_nan" => Named::IsNan,
            "is_finite" => Named::IsFinite,
            "is_infinite" => Named::IsInfinite,
            "div_floor" => Named::DivFloor,
            "mod" => Named::Mod,
            "min" => Named::Min,
            "max" => Named::Max,
            "clamp" => Named::Clamp,
            _ => return None,
        })
    }
}

/// Two `Float`s in order, as `ops::compare` orders them: `-0.0` and
/// `0.0` are equal. Neither is `NaN`.
fn order(a: &f64, b: &f64) -> Ordering {
    a.partial_cmp(b).unwrap_or(Ordering::Equal)
}

impl<'a> Interp<'a> {
    /// `min`, `max` and `clamp` of `Float`s or of integers, as the
    /// general case of `number_named` works them out, with no copies.
    pub(crate) fn plain_bounds(
        &self,
        recv: &Value<'a>,
        which: Named,
        args: &[Value<'a>],
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        // Which of `a` and `b` the general case keeps: `a` when it is
        // `<=` (`min`) or `>=` (`max`).
        let keep_a = |o: Ordering, which| match which {
            Named::Min => o.is_le(),
            _ => o.is_ge(),
        };
        let clamp = |lo: Ordering| match lo.is_gt() {
            true => Err(self.panic("contract failed: `clamp` needs `lo <= hi`", span)),
            false => Ok(()),
        };
        Ok(Some(match (recv, which, args) {
            (Value::Float(a), Named::Min | Named::Max, [Value::Float(b)]) => {
                let a_kept = a.is_nan() || !b.is_nan() && keep_a(order(a, b), which);
                Value::Float(if a_kept { *a } else { *b })
            }
            (Value::Float(a), Named::Clamp, [Value::Float(lo), Value::Float(hi)]) => {
                if let Some(nan) = [a, lo, hi].into_iter().find(|x| x.is_nan()) {
                    return Ok(Some(Value::Float(*nan)));
                }
                clamp(order(lo, hi))?;
                let up = match keep_a(order(a, lo), Named::Max) {
                    true => a,
                    false => lo,
                };
                match keep_a(order(up, hi), Named::Min) {
                    true => Value::Float(*up),
                    false => Value::Float(*hi),
                }
            }
            (Value::Int(a, p), Named::Min | Named::Max, [Value::Int(b, q)]) => {
                match keep_a(a.cmp(b), which) {
                    true => Value::Int(*a, *p),
                    false => Value::Int(*b, *q),
                }
            }
            (Value::Int(a, p), Named::Clamp, [Value::Int(lo, lp), Value::Int(hi, hp)]) => {
                clamp(lo.cmp(hi))?;
                let up = match keep_a(a.cmp(lo), Named::Max) {
                    true => (a, p),
                    false => (lo, lp),
                };
                match keep_a(up.0.cmp(hi), Named::Min) {
                    true => Value::Int(*up.0, *up.1),
                    false => Value::Int(*hi, *hp),
                }
            }
            _ => return Ok(None),
        }))
    }
}
