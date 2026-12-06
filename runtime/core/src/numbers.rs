// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Number operations both engines share: whole-number powers (spec 1.8),
//! whether two floats are near (spec 14.2) and the bytes of a LEB128
//! number (spec 2.13).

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

/// `b.push_varint(n)` (spec 2.13): `n` in unsigned LEB128 onto `out`,
/// in as few bytes as it needs.
pub fn push_varint(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// `b.push_svarint(n)` (spec 2.13): `n` in signed LEB128 onto `out`, in
/// as few bytes as it needs: the last byte's bit 6 is the sign.
pub fn push_svarint(out: &mut Vec<u8>, mut n: i64) {
    loop {
        let low = (n & 0x7f) as u8;
        n >>= 7;
        if (n == 0 && low & 0x40 == 0) || (n == -1 && low & 0x40 != 0) {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leb128_bytes() {
        let unsigned: [(u64, &[u8]); 5] = [
            (0, &[0]),
            (127, &[0x7f]),
            (128, &[0x80, 1]),
            (150, &[0x96, 1]),
            (
                u64::MAX,
                &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 1],
            ),
        ];
        for (n, want) in unsigned {
            let mut out = Vec::new();
            push_varint(&mut out, n);
            assert_eq!(out, want, "{n}");
        }
        let signed: [(i64, &[u8]); 8] = [
            (0, &[0]),
            (-1, &[0x7f]),
            (63, &[0x3f]),
            (-64, &[0x40]),
            (64, &[0xc0, 0]),
            (-65, &[0xbf, 0x7f]),
            (
                i64::MAX,
                &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0],
            ),
            (
                i64::MIN,
                &[0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x7f],
            ),
        ];
        for (n, want) in signed {
            let mut out = Vec::new();
            push_svarint(&mut out, n);
            assert_eq!(out, want, "{n}");
        }
    }
}
