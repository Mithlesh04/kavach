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
    /// the first argument their receiver. Also `math.fma(a, b, c)` and
    /// `math.round(x, places, even)`, of floats, its arguments in their
    /// places (one left out is `Unit`).
    pub(crate) fn math_method(&mut self, name: &str, args: &[Value<'a>], span: Span) -> Eval<'a> {
        let wide = |i: usize| match args.get(i) {
            Some(Value::Float(f)) => *f,
            Some(Value::Float32(f)) => f64::from(*f),
            _ => 0.0,
        };
        let narrow = matches!(args.first(), Some(Value::Float32(_)));
        let float = |v: f64| match narrow {
            true => Value::Float32(v as f32),
            false => Value::Float(v),
        };
        match name {
            // Of `Float32`s, rounded once to a `Float32` (spec 14.5).
            "fma" => {
                let (a, b, c) = (wide(0), wide(1), wide(2));
                let v = match narrow {
                    true => f64::from(math::fma32(a as f32, b as f32, c as f32)),
                    false => math::fma(a, b, c),
                };
                if v.is_nan() {
                    self.watch_nan(math::nan_watch_fma(a, b, c, narrow), span)?;
                }
                return Ok(float(v));
            }
            "round" => {
                let places = match args.get(1) {
                    Some(Value::Int(n, _)) => i64::try_from(*n).unwrap_or(i64::MAX),
                    _ => 0,
                };
                let even = matches!(args.get(2), Some(Value::Bool(true)));
                let v = match math::round_to(wide(0), places, narrow, even) {
                    Ok(v) => v,
                    Err(message) => return Err(self.panic(message, span)),
                };
                if v.is_nan() {
                    self.watch_nan(math::nan_watch_round(wide(0), places), span)?;
                }
                return Ok(float(v));
            }
            _ => {}
        }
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
    match float_fn_of(name) {
        Some(f) => Some(f(x, y)),
        None => math::function(name, x, y),
    }
}

/// The function `float_fn` works out for `name`, found once for a call
/// (`compiled/methods.rs`), when it is one of these; the others are
/// `math::function`'s, by name.
pub(crate) fn float_fn_of(name: &str) -> Option<fn(f64, f64) -> f64> {
    Some(match name {
        "sqrt" => |x, _| x.sqrt(),
        "floor" => |x, _| x.floor(),
        "ceil" => |x, _| x.ceil(),
        "round" => |x, _| x.round(),
        "pow" => math::pow,
        "sin" => |x, _| math::sin(x),
        "cos" => |x, _| math::cos(x),
        "tan" => |x, _| math::tan(x),
        "asin" => |x, _| math::asin(x),
        "acos" => |x, _| math::acos(x),
        "atan" => |x, _| math::atan(x),
        "atan2" => math::atan2,
        "exp" => |x, _| math::exp(x),
        "ln" => |x, _| math::ln(x),
        "log10" => |x, _| math::log10(x),
        "cbrt" => |x, _| math::cbrt(x),
        "hypot" => math::hypot,
        "remainder" => math::remainder,
        "erfc" => |x, _| math::erfc(x),
        "lgamma" => |x, _| math::lgamma(x),
        _ => return None,
    })
}
