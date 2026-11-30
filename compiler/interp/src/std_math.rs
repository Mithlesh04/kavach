// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.math`'s functions of floats (spec 14.5), as native code works them
//! out: a `Float32` is widened to a `Float`, worked out, and rounded once.
//! The inexact ones are `kavach_runtime_core::math`'s, the same bits on
//! every system (decision 0122).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use kavach_runtime_core::math;

impl<'a> Interp<'a> {
    /// `math.abs(x)`, `math.min(a, b)`, `math.max(a, b)` and
    /// `math.clamp(x, lo, hi)` (spec 14.5): the number methods of 14.2,
    /// the first argument their receiver.
    pub(crate) fn math_method(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let Some((x, rest)) = args.split_first() else {
            return Err(self.panic(format!("`math.{name}` needs a number"), span));
        };
        match self.number_method(x, name, rest, span)? {
            Some(v) => Ok(v),
            None => Err(self.panic(format!("`math.{name}` takes numbers"), span)),
        }
    }
}

/// `math.name(x)` (or `(x, y)` for `pow`, `atan2`, `hypot` and `remainder`) of `Float`s, or
/// `None` when `name` isn't one of these.
pub(crate) fn float_fn(name: &str, x: f64, y: f64) -> Option<f64> {
    Some(match name {
        "sqrt" => x.sqrt(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "round" => x.round(),
        "pow" => math::pow(x, y),
        "sin" => math::sin(x),
        "cos" => math::cos(x),
        "tan" => math::tan(x),
        "asin" => math::asin(x),
        "acos" => math::acos(x),
        "atan" => math::atan(x),
        "atan2" => math::atan2(x, y),
        "exp" => math::exp(x),
        "ln" => math::ln(x),
        "log10" => math::log10(x),
        "cbrt" => math::cbrt(x),
        "hypot" => math::hypot(x, y),
        "remainder" => math::remainder(x, y),
        "erfc" => math::erfc(x),
        "lgamma" => math::lgamma(x),
        _ => return math::function(name, x, y),
    })
}
