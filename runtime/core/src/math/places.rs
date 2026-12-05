// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `math.round(x, places)` and `math.round(x, even: true)` (spec 14.5):
//! a float rounded to some digits after the point, from the exact value
//! it holds, so the result is the same on every system and in every mode.

use num_bigint::BigInt;

/// `x` rounded to `places` digits after the point, a half away from
/// zero, or to the even neighbour when `even`, as the exact binary value
/// `x` holds is: `2.675` is held as a little less, so it rounds to
/// `2.67`. The rounded decimal is then read as a float, rounded once: to
/// a `Float32` when `narrow` (`x` is then a `Float32`'s value). `places`
/// below 0 is the panic's message.
pub fn round_to(x: f64, places: i64, narrow: bool, even: bool) -> Result<f64, String> {
    if places < 0 {
        return Err(format!("can't round to {places} places: give 0 or more"));
    }
    if !x.is_finite() {
        return Ok(x);
    }
    // `x` is `m / 2^k`, which has `k` digits after the point.
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i64;
    let fraction = bits & ((1 << 52) - 1);
    let (m, e) = match exponent {
        0 => (fraction, -1074),
        _ => (fraction | 1 << 52, exponent - 1075),
    };
    if e >= 0 || m == 0 || places >= -e {
        return Ok(x);
    }
    let (k, p) = ((-e) as usize, places as u32);
    // `m * 10^p / 2^k`, rounded a half away from zero, or to even.
    let scaled = BigInt::from(m) * BigInt::from(10u32).pow(p);
    let whole: BigInt = &scaled >> k;
    let rest = &scaled - (&whole << k);
    let half = BigInt::from(1u32) << (k - 1);
    let tie_to_even = even && rest == half && !whole.bit(0);
    let n = if rest >= half && !tie_to_even {
        whole + 1u32
    } else {
        whole
    };
    let sign = if x.is_sign_negative() { "-" } else { "" };
    let text = format!("{sign}{n}e-{p}");
    Ok(if narrow {
        f64::from(text.parse::<f32>().unwrap_or(f32::NAN))
    } else {
        text.parse::<f64>().unwrap_or(f64::NAN)
    })
}

#[cfg(test)]
mod tests {
    use super::round_to;

    #[test]
    fn rounds_the_exact_value_a_half_away_from_zero() {
        let cases: [(f64, i64, f64); 12] = [
            (2.567, 2, 2.57),
            (2.675, 2, 2.67),
            (-2.567, 2, -2.57),
            (0.125, 2, 0.13),
            (-0.125, 2, -0.13),
            (2.5, 0, 3.0),
            (-2.5, 0, -3.0),
            (1e300, 2, 1e300),
            (0.1, 30, 0.1),
            (5e-324, 2, 0.0),
            (123.456, 1, 123.5),
            (0.0049, 2, 0.0),
        ];
        for (x, places, want) in cases {
            let got = round_to(x, places, false, false).unwrap();
            assert_eq!(got.to_bits(), want.to_bits(), "{x} to {places}");
        }
        assert!(
            round_to(-0.001, 2, false, false)
                .unwrap()
                .is_sign_negative()
        );
        assert!(round_to(f64::NAN, 2, false, false).unwrap().is_nan());
        assert!(round_to(1.0, -1, false, false).is_err());
    }

    /// `even` rounds an exact half to the even neighbour, of negatives
    /// too, and leaves the rest as a half away from zero does.
    #[test]
    fn even_rounds_a_tie_to_the_even_neighbour() {
        let cases: [(f64, i64, f64); 9] = [
            (2.5, 0, 2.0),
            (3.5, 0, 4.0),
            (-2.5, 0, -2.0),
            (-3.5, 0, -4.0),
            (0.5, 0, 0.0),
            (2.6, 0, 3.0),
            (0.125, 2, 0.12),
            (0.375, 2, 0.38),
            (2.675, 2, 2.67),
        ];
        for (x, places, want) in cases {
            let got = round_to(x, places, false, true).unwrap();
            assert_eq!(got.to_bits(), want.to_bits(), "{x} to {places}");
        }
        assert!(round_to(-0.5, 0, false, true).unwrap().is_sign_negative());
        assert_eq!(round_to(2.5, 0, true, true).unwrap(), 2.0);
    }

    /// A `Float32` is rounded once, from the decimal, to a `Float32`:
    /// the one nearest `2.68`, not a `Float` rounded again.
    #[test]
    fn a_float32_is_rounded_once() {
        let got = round_to(f64::from(2.6789f32), 2, true, false).unwrap();
        assert_eq!(got, f64::from(2.68f32));
        assert_eq!(
            round_to(f64::from(2.675f32), 2, true, false).unwrap(),
            f64::from(2.67f32)
        );
    }

    /// Whatever the places, the result is the float nearest the decimal
    /// that `format!` prints for the exact value, when no tie is near.
    #[test]
    fn agrees_with_exact_formatting() {
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..20_000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let x = (s >> 11) as f64 / (1u64 << 40) as f64 - 4096.0;
            let places = (s % 9) as usize;
            let printed = format!("{x:.places$}");
            let longer = format!("{x:.0$}", places + 3);
            if longer.ends_with("500") || longer.ends_with("499") {
                continue;
            }
            let want: f64 = printed.parse().unwrap();
            let got = round_to(x, places as i64, false, false).unwrap();
            assert_eq!(got.to_bits(), want.to_bits(), "{x} to {places}");
        }
    }
}
