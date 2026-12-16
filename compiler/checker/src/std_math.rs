// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.math`'s built-in functions (spec 14.5): which a `gpu fn` may
//! call, and `math.abs(x)`, `min`, `max` and `clamp`, which are a
//! number's methods (14.2) written as functions. All are typed from the
//! catalog (decision 0168); here `abs` and the others are held to numbers.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, Span};
use kavach_resolver::DefId;

/// The functions of `std.math` a `gpu fn` may call (spec 15.1). Its
/// `smoothstep`, `mix` and `fwidth` are `gpu fn`s written in Kavach,
/// called as any other.
pub(crate) const GPU_MATH: [&str; 31] = [
    "sqrt",
    "floor",
    "ceil",
    "round",
    "pow",
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "exp",
    "ln",
    "abs",
    "min",
    "max",
    "clamp",
    "log2",
    "exp2",
    "sinh",
    "cosh",
    "tanh",
    "asinh",
    "acosh",
    "atanh",
    "trunc",
    "sign",
    "fma",
    "to_radians",
    "to_degrees",
];

/// The functions of floats of `std.math` that WGSL has no form of, so a
/// `gpu fn` can't call them (spec 14.5).
pub(crate) const CPU_ONLY: [&str; 12] = [
    "log10",
    "cbrt",
    "hypot",
    "remainder",
    "erfc",
    "lgamma",
    "log",
    "log1p",
    "expm1",
    "erf",
    "gamma",
    "copysign",
];

impl Checker<'_> {
    /// `math.abs(x)`, `math.min(a, b)`, `math.max(a, b)` and
    /// `math.clamp(x, lo, hi)` (spec 14.5): the methods `x.abs()` and the
    /// others of 14.2, for every number type they take. The catalog gives
    /// each parameter and the result one type, `N`. `None` for any other
    /// name.
    pub(crate) fn math_method(&mut self, name: &str, args: &[Arg], span: Span) -> Option<Ty> {
        if !matches!(name, "abs" | "min" | "max" | "clamp") {
            return None;
        }
        let (params, t) = self.catalog_function("math", name)?;
        self.args(args, &params, span, &format!("`math.{name}`"), "argument");
        let resolved = self.inf.resolve(&t);
        let literal = matches!(resolved, Ty::Var(_));
        // On a `T: Floating` too (spec 2.9).
        let number = crate::stdlib::number(&resolved) || self.number_param(&resolved, true);
        if !literal && !number && resolved != Ty::Error {
            self.error(
                span,
                Code::TypeMismatch,
                format!("`math.{name}` takes numbers, as the method `{name}` does (spec 14.2)"),
            );
            return Some(Ty::Error);
        }
        Some(t)
    }

    /// `module.name` for a constant, such as `math.pi`: a `Float`, from
    /// the catalog's constants.
    pub(crate) fn std_constant(&mut self, module_def: DefId, name: &str) -> Option<Ty> {
        let module = self.std_modules.get(&module_def)?;
        kavach_kir::catalog::constant(module, name).map(|_| Ty::Prim(Prim::Float))
    }
}
