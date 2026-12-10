// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.math`'s inexact functions (spec 14.5, decision 0122): the same
//! code on every system, from the pure-Rust `libm` crate built without its
//! machine-specific paths, so each gives the same bits everywhere. The
//! interpreter, native code and LLVM builds (`kv_math_*`) all use these.

pub mod exact;
mod places;

pub use places::round_to;

pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

pub fn asin(x: f64) -> f64 {
    libm::asin(x)
}

pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}

pub fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

pub fn hypot(x: f64, y: f64) -> f64 {
    libm::hypot(x, y)
}

/// IEEE's remainder: `x - n * y`, `n` the whole number nearest `x / y`.
pub fn remainder(x: f64, y: f64) -> f64 {
    libm::remainder(x, y)
}

pub fn erfc(x: f64) -> f64 {
    libm::erfc(x)
}

/// The natural logarithm of the absolute value of the gamma function.
pub fn lgamma(x: f64) -> f64 {
    libm::lgamma(x)
}

/// The logarithm to base 2.
pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

/// The logarithm to `base`: base 2 and 10 exactly as `log2` and `log10`,
/// any other as `ln(x) / ln(base)`.
pub fn log(x: f64, base: f64) -> f64 {
    if base == 2.0 {
        libm::log2(x)
    } else if base == 10.0 {
        libm::log10(x)
    } else {
        libm::log(x) / libm::log(base)
    }
}

/// `ln(1 + x)`, exact for an `x` near 0.
pub fn log1p(x: f64) -> f64 {
    libm::log1p(x)
}

/// `exp(x) - 1`, exact for an `x` near 0.
pub fn expm1(x: f64) -> f64 {
    libm::expm1(x)
}

/// 2 to the power `x`.
pub fn exp2(x: f64) -> f64 {
    libm::exp2(x)
}

/// The error function.
pub fn erf(x: f64) -> f64 {
    libm::erf(x)
}

/// The gamma function: `(x - 1)!` for a whole `x`.
pub fn gamma(x: f64) -> f64 {
    libm::tgamma(x)
}

/// The inverse hyperbolic cosine; `NaN` below 1. `libm`'s `acosh` reads
/// only `x`'s size to pick its formula, so for `x` below about -2 it
/// gives a number (`acosh(-1e5)` was `-8.74…`).
pub fn acosh(x: f64) -> f64 {
    if x < 1.0 { f64::NAN } else { libm::acosh(x) }
}

/// A function of one float (the second is not used) or of two.
pub type Function = fn(f64, f64) -> f64;

/// `std.math`'s functions of floats from `log2` on, by name, in the order
/// of their ops from `RtOp::MathLog2` (`runtime/native/src/rt_math.rs`):
/// the interpreter and native code both work them out from this list.
pub const FUNCTIONS: [(&str, Function); 18] = [
    ("log2", |x, _| log2(x)),
    ("log", log),
    ("log1p", |x, _| log1p(x)),
    ("expm1", |x, _| expm1(x)),
    ("exp2", |x, _| exp2(x)),
    ("erf", |x, _| erf(x)),
    ("gamma", |x, _| gamma(x)),
    ("sinh", |x, _| libm::sinh(x)),
    ("cosh", |x, _| libm::cosh(x)),
    ("tanh", |x, _| libm::tanh(x)),
    ("asinh", |x, _| libm::asinh(x)),
    ("acosh", |x, _| acosh(x)),
    ("atanh", |x, _| libm::atanh(x)),
    ("trunc", |x, _| x.trunc()),
    ("sign", |x, _| sign(x)),
    ("copysign", |x, y| x.copysign(y)),
    ("to_radians", |x, _| x.to_radians()),
    ("to_degrees", |x, _| x.to_degrees()),
];

/// -1, 0 or 1, as `x` is below, at or above zero, as WGSL's `sign`: both
/// zeros give `0.0`, and `NaN` gives `NaN`.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else if x == 0.0 {
        0.0
    } else {
        x
    }
}

/// `count_ones` (`which` 0), `leading_zeros` (1) or `trailing_zeros` (2)
/// of the low `width` bits of `x`, a whole number of that width (spec
/// 14.2), in two's complement: the width for 0.
pub fn bit_count(x: u64, width: u32, which: i64) -> i64 {
    let x = if width >= 64 {
        x
    } else {
        x & ((1 << width) - 1)
    };
    i64::from(match which {
        0 => x.count_ones(),
        1 => x.leading_zeros() - (64 - width.min(64)),
        _ => x.trailing_zeros().min(width),
    })
}

/// `a * b + c`, rounded once.
pub fn fma(a: f64, b: f64, c: f64) -> f64 {
    libm::fma(a, b, c)
}

/// `a * b + c` of `Float32`s, rounded once: not worked out as a `Float`
/// and rounded again, which can miss by one unit.
pub fn fma32(a: f32, b: f32, c: f32) -> f32 {
    libm::fmaf(a, b, c)
}

/// Function `name` of `FUNCTIONS` of `x` (and `y`), or `None`.
pub fn function(name: &str, x: f64, y: f64) -> Option<f64> {
    let (_, f) = FUNCTIONS.iter().find(|(n, _)| *n == name)?;
    Some(f(x, y))
}

/// The NaN watch's panic for an operator of `Float`s, or of `Float32`s
/// when `narrow` (spec 5.9): `NaN watch: 0.0 / 0.0 gives NaN`.
pub fn nan_watch_op(x: f64, op: &str, y: f64, narrow: bool) -> String {
    let (x, y) = (shown(x, narrow), shown(y, narrow));
    format!("NaN watch: {x} {op} {y} gives NaN")
}

/// `v` as a `Float32` shows when `narrow`, or else as a `Float`.
fn shown(v: f64, narrow: bool) -> String {
    if narrow {
        crate::format_float32(v as f32)
    } else {
        crate::format_float(v)
    }
}

/// The NaN watch's panic for `math.fma(a, b, c)`, of `Float32`s when
/// `narrow` (spec 5.9).
pub fn nan_watch_fma(a: f64, b: f64, c: f64, narrow: bool) -> String {
    let [a, b, c] = [a, b, c].map(|v| shown(v, narrow));
    format!("NaN watch: math.fma({a}, {b}, {c}) gives NaN")
}

/// The NaN watch's panic for `math.round(x, places)` (spec 5.9).
pub fn nan_watch_round(x: f64, places: i64) -> String {
    let x = crate::format_float(x);
    format!("NaN watch: math.round({x}, {places}) gives NaN")
}

/// The NaN watch's panic for `math.name(x)`, or `(x, y)` for the
/// functions of two (spec 5.9); `pow` shows as `x ** y`.
pub fn nan_watch_call(name: &str, x: f64, y: f64) -> String {
    let show = crate::format_float;
    match name {
        "pow" => nan_watch_op(x, "**", y, false),
        "atan2" | "hypot" | "remainder" | "log" | "copysign" => {
            format!("NaN watch: math.{name}({}, {}) gives NaN", show(x), show(y))
        }
        _ => format!("NaN watch: math.{name}({}) gives NaN", show(x)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nan_watch_names_the_operation_and_its_operands() {
        let cases = [
            (nan_watch_op(0.0, "/", 0.0, false), "0.0 / 0.0"),
            (
                nan_watch_op(f64::INFINITY, "-", f64::INFINITY, false),
                "inf - inf",
            ),
            (
                nan_watch_op(0.1f32 as f64, "*", f64::INFINITY, true),
                "0.1 * inf",
            ),
            (nan_watch_call("sqrt", -1.0, 0.0), "math.sqrt(-1.0)"),
            (nan_watch_call("pow", -8.0, 0.5), "-8.0 ** 0.5"),
            (
                nan_watch_call("remainder", 1.0, 0.0),
                "math.remainder(1.0, 0.0)",
            ),
            (
                nan_watch_fma(f64::INFINITY, 0.0, 1.0, false),
                "math.fma(inf, 0.0, 1.0)",
            ),
            (
                nan_watch_fma(0.1f32 as f64, f64::INFINITY, -f64::INFINITY, true),
                "math.fma(0.1, inf, -inf)",
            ),
            (nan_watch_round(f64::NAN, 2), "math.round(NaN, 2)"),
        ];
        for (got, what) in cases {
            assert_eq!(got, format!("NaN watch: {what} gives NaN"));
        }
    }

    /// A `Float32` `fma` rounds once. Worked out as a `Float`, `a * b + c`
    /// below is `1 + 2^-23 + 2^-24` (a quarter unit dropped), exactly
    /// between two `Float32`s, and rounding again gives the even one,
    /// `1 + 2^-22`; the exact value is a little below that halfway point.
    #[test]
    fn a_float32_fma_rounds_once() {
        let (s, e) = (2f32.powi(-12), 2f32.powi(-15));
        let (a, b) = (s * (1.0 + e), s * (1.0 - e));
        let c = 1.0 + 2f32.powi(-23);
        let twice = fma(f64::from(a), f64::from(b), f64::from(c)) as f32;
        assert_eq!(twice, 1.0 + 2f32.powi(-22));
        assert_eq!(fma32(a, b, c), c);
    }

    /// `acosh` is `NaN` for every number below 1, far out too.
    #[test]
    fn acosh_below_one_is_nan() {
        for x in [0.5, -1.0, -3.0, -1e5, -6e7, -1e300, f64::NEG_INFINITY] {
            assert!(acosh(x).is_nan(), "acosh({x})");
        }
        assert_eq!(acosh(1.0), 0.0);
    }

    /// musl's results, which every system now gives: `sin(1e22)` needs
    /// the full argument reduction some C libraries cut short.
    #[test]
    fn each_function_gives_musls_bits() {
        let cases: [(f64, u64); 6] = [
            (sin(1e22), (-0.852_200_849_767_188_8f64).to_bits()),
            // One unit in the last place above `e`, as musl gives it.
            (exp(1.0), std::f64::consts::E.to_bits() + 1),
            (ln(10.0), std::f64::consts::LN_10.to_bits()),
            (pow(2.0, 0.5), std::f64::consts::SQRT_2.to_bits()),
            (atan2(1.0, 1.0), std::f64::consts::FRAC_PI_4.to_bits()),
            (cos(0.0), 1f64.to_bits()),
        ];
        for (i, (got, want)) in cases.iter().enumerate() {
            assert_eq!(got.to_bits(), *want, "case {i}: {got}");
        }
    }
}
