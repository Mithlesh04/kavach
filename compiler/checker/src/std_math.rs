// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of `std.math`'s built-in functions (spec 14.5): the
//! functions of floats, and `math.abs(x)`, `min`, `max` and `clamp`,
//! which are a number's methods (14.2) written as functions.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Arg, Span};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
    /// The parameters and result of `math.<name>`, a function of floats,
    /// or `None`. `real` is a `Float` or a `Float32`, settled by the
    /// first argument.
    pub(crate) fn math_signature(&mut self, name: &str, real: &Ty) -> Option<Signature> {
        let p = |n: &str| (n.to_string(), real.clone(), false);
        let params = match name {
            "sqrt" | "floor" | "ceil" | "round" => vec![p("x")],
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "exp" | "ln" => vec![p("x")],
            "log10" | "cbrt" | "erfc" | "lgamma" => vec![p("x")],
            "log2" | "log1p" | "expm1" | "exp2" | "erf" | "gamma" => vec![p("x")],
            "log" => vec![p("x"), p("base")],
            "sinh" | "cosh" | "tanh" | "asinh" | "acosh" | "atanh" => vec![p("x")],
            "atan2" => vec![p("y"), p("x")],
            "pow" | "hypot" | "remainder" => vec![p("x"), p("y")],
            _ => return None,
        };
        Some((params, real.clone()))
    }

    /// `math.abs(x)`, `math.min(a, b)`, `math.max(a, b)` and
    /// `math.clamp(x, lo, hi)` (spec 14.5): the methods `x.abs()` and the
    /// others of 14.2, for every number type they take. `None` for any
    /// other name.
    pub(crate) fn math_method(&mut self, name: &str, args: &[Arg], span: Span) -> Option<Ty> {
        let names: &[&str] = match name {
            "abs" => &["x"],
            "min" | "max" => &["a", "b"],
            "clamp" => &["x", "lo", "hi"],
            _ => return None,
        };
        let t = self.fresh();
        let params: Vec<_> = (names.iter())
            .map(|n| (n.to_string(), t.clone(), false))
            .collect();
        self.args(args, &params, span, &format!("`math.{name}`"), "argument");
        let resolved = self.inf.resolve(&t);
        let literal = matches!(resolved, Ty::Var(_));
        if !literal && !crate::stdlib::number(&resolved) && resolved != Ty::Error {
            self.error(
                span,
                format!("`math.{name}` takes numbers, as the method `{name}` does (spec 14.2)"),
            );
            return Some(Ty::Error);
        }
        Some(t)
    }
}
