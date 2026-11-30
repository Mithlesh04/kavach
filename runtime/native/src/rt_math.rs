// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.math`'s functions of floats from `log2` on (spec 14.5), in native
//! code: `kavach_runtime_core::math::FUNCTIONS`, whose order is the order
//! of their ops from `MathLog2`, so the interpreter and native code share
//! one list.

use kavach_kir::RtOp;
use kavach_runtime_core::math;

/// The place of `op` in `math::FUNCTIONS`, or `None` for any other op.
fn place(op: RtOp) -> Option<usize> {
    let i = (op as usize).checked_sub(RtOp::MathLog2 as usize)?;
    (i < math::FUNCTIONS.len()).then_some(i)
}

/// Whether `op` is one of these functions.
pub(crate) fn takes(op: RtOp) -> bool {
    place(op).is_some()
}

/// Function `op` of the `Float`s with bits `a` and `b` (`b` unused by the
/// functions of one), as bits.
pub(crate) fn float_op(op: RtOp, a: i64, b: i64) -> i64 {
    let float = |slot: i64| f64::from_bits(slot as u64);
    let got = place(op).map_or(0.0, |i| (math::FUNCTIONS[i].1)(float(a), float(b)));
    got.to_bits() as i64
}

/// `math.fma(a, b, c)` and `math.round(x, places)` (`c` 1 for a
/// `Float32`), as bits; places below 0 panic. And a whole number's
/// `count_ones` and the others (`IntBitCount`).
pub(crate) fn more(op: RtOp, a: i64, b: i64, c: i64, line: i32) -> i64 {
    let float = |slot: i64| f64::from_bits(slot as u64);
    let got = match op {
        RtOp::IntBitCount => return math::bit_count(a as u64, b as u32, c),
        RtOp::MathFma => math::fma(float(a), float(b), float(c)),
        _ => math::round_to(float(a), b, c == 1)
            .unwrap_or_else(|message| crate::rt::panic_with(&message, line)),
    };
    got.to_bits() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `MathToRadians` is `to_radians`, and so on: each op names its
    /// function, as the NaN watch shows it (spec 5.9).
    #[test]
    fn each_op_is_its_function() {
        for (i, (name, _)) in math::FUNCTIONS.iter().enumerate() {
            let op = RtOp::ALL[RtOp::MathLog2 as usize + i];
            assert_eq!(crate::rt_nan::math_name(op), *name, "op {op:?}");
        }
    }
}
