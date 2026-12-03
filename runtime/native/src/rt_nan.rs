// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The NaN watch (spec 5.9): a float operation of a program built with it
//! is worked out here, and panics when it gives `NaN`. An entry of its
//! own, so a program without the watch doesn't link it (decision 0024).

use crate::rt::panic_with;
use kavach_kir::RtOp;
use kavach_runtime_core::math;

crate::rt_data::entry!(kv_rt_nan, |_op, a, b, c, what, line| {
    watched(a, b, c, what, line)
});

/// Operation `what` of `a`, `b` and `c` (bits;
/// `compiler/passes/src/nan_watch.rs` says how `what` names it), the same
/// as native code works it out.
fn watched(a: i64, b: i64, c: i64, what: i64, line: i32) -> i64 {
    if what >= 0 {
        // `1 << 16` added: a `Float32` `fma`.
        let narrow = what >= 1 << 16;
        let op = RtOp::ALL[(what % (1 << 16)) as usize];
        let got = match op {
            RtOp::MathFma | RtOp::FloatRoundTo => {
                crate::rt_math::more(op, a, b, c, i64::from(narrow), line)
            }
            _ => crate::rt_math::float_op(op, a, b),
        };
        if float(got).is_nan() {
            let message = match op {
                RtOp::MathFma => math::nan_watch_fma(float(a), float(b), float(c), narrow),
                RtOp::FloatRoundTo => math::nan_watch_round(float(a), b),
                _ => math::nan_watch_call(&math_name(op), float(a), float(b)),
            };
            panic_with(&message, line);
        }
        return got;
    }
    let (narrow, place) = (
        what <= -11,
        if what <= -11 { -11 - what } else { -1 - what },
    );
    let symbol = ["+", "-", "*", "/", "%"][place as usize];
    let (got, x, y) = if narrow {
        let (x, y) = (f32::from_bits(a as u32), f32::from_bits(b as u32));
        let got = match place {
            0 => x + y,
            1 => x - y,
            2 => x * y,
            3 => x / y,
            _ => x % y,
        };
        (f64::from(got), f64::from(x), f64::from(y))
    } else {
        let (x, y) = (float(a), float(b));
        let got = match place {
            0 => x + y,
            1 => x - y,
            2 => x * y,
            3 => x / y,
            _ => x % y,
        };
        (got, x, y)
    };
    if got.is_nan() {
        panic_with(&math::nan_watch_op(x, symbol, y, narrow), line);
    }
    if narrow {
        i64::from((got as f32).to_bits())
    } else {
        got.to_bits() as i64
    }
}

/// The name in `std.math` of a `Math…` op: `MathToRadians` is
/// `to_radians`, `MathLog1p` is `log1p`.
pub(crate) fn math_name(op: RtOp) -> String {
    let mut name = String::new();
    for (i, c) in format!("{op:?}")["Math".len()..].chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            name.push('_');
        }
        name.push(c.to_ascii_lowercase());
    }
    name
}

fn float(slot: i64) -> f64 {
    f64::from_bits(slot as u64)
}
