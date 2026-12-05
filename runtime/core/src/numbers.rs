// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Number operations both engines share: whole-number powers (spec 1.8)
//! and whether two floats are near (spec 14.2).

use num_bigint::BigInt;

/// `x ** y` for whole numbers, `y` not negative (spec 1.8): `None` when
/// the result needs more than 128 bits. Bases 0, 1 and -1 give their
/// value for any `y`, however large.
pub fn int_pow(x: i128, y: i128) -> Option<i128> {
    match x {
        0 => Some(i128::from(y == 0)),
        1 => Some(1),
        -1 => Some(if y % 2 == 0 { 1 } else { -1 }),
        _ => x.checked_pow(u32::try_from(y).ok()?),
    }
}

/// `a ** b` for `BigInt`s (spec 1.8), or the panic message: a negative
/// power, or one too big to work out.
pub fn big_pow(a: &BigInt, b: &BigInt) -> Result<BigInt, String> {
    if b.sign() == num_bigint::Sign::Minus {
        return Err(format!(
            "{a} ** {b}: a whole number to a negative power isn't whole; use floats"
        ));
    }
    let one = BigInt::from(1);
    if *a == one || a.sign() == num_bigint::Sign::NoSign {
        return Ok(if b.sign() == num_bigint::Sign::NoSign {
            one
        } else {
            a.clone()
        });
    }
    match u32::try_from(b) {
        Ok(e) => Ok(a.pow(e)),
        Err(_) if *a == -&one => Ok(if b.bit(0) { a.clone() } else { one }),
        Err(_) => Err(format!("{a} ** {b}: the power is too big to work out")),
    }
}

/// `a.near(b)` (spec 14.2): whether two floats are equal but for
/// rounding: the same, within one billionth of the larger, or both within
/// 1e-12 of each other near zero. `NaN` is near nothing.
pub fn float_near(a: f64, b: f64) -> bool {
    if a == b {
        return true;
    }
    // An infinity is near only itself: the tolerance of the larger would
    // be infinite too (14.2).
    if a.is_infinite() || b.is_infinite() {
        return false;
    }
    let gap = (a - b).abs();
    gap <= 1e-12 || gap <= 1e-9 * a.abs().max(b.abs())
}

/// `a.near(b)` for `Float32`s (spec 14.2): as [`float_near`], with room
/// for single precision: within one hundred-thousandth of the larger, or
/// within 1e-6 near zero.
pub fn float32_near(a: f32, b: f32) -> bool {
    if a == b {
        return true;
    }
    if a.is_infinite() || b.is_infinite() {
        return false;
    }
    let gap = (a - b).abs();
    gap <= 1e-6 || gap <= 1e-5 * a.abs().max(b.abs())
}
