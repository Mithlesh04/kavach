// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x.text(places:, thousands:)` (spec 14.2): a number as text for people,
//! with the places asked for and its thousands parted. A number that
//! comes out as zero has no minus sign, and `NaN` and the infinities are
//! as `print` writes them.

use crate::big_decimal::AnyDecimal;

/// The most places `text` writes, as `pad_left`'s widest width.
pub const MOST_PLACES: i64 = 1_000_000;

/// `places` in range, or the panic's message.
fn checked(places: i64) -> Result<usize, String> {
    match usize::try_from(places) {
        Ok(n) if places <= MOST_PLACES => Ok(n),
        _ => Err(format!(
            "`text` takes places from 0 to {MOST_PLACES}, and this is {places}"
        )),
    }
}

/// A whole number or `Decimal`, given as `print` writes it, with `places`
/// digits after the point: rounded a half away from zero, as
/// `Decimal.round` rounds, or with zeros added.
pub fn decimal_places(shown: &str, places: i64) -> Result<String, String> {
    let places = checked(places)?;
    let given = shown.split_once('.').map_or(0, |(_, digits)| digits.len());
    let mut out = match AnyDecimal::parse(shown) {
        Some(d) if given > places => d.round(places as u32, false).to_string(),
        _ => shown.to_string(),
    };
    let has = out.split_once('.').map_or(0, |(_, digits)| digits.len());
    if has < places {
        if has == 0 {
            out.push('.');
        }
        out.extend(std::iter::repeat_n('0', places - has));
    }
    Ok(unsigned_zero(out))
}

/// A float (a `Float32` widens exactly) with `places` digits after the
/// point: the exact value it holds, rounded a half away from zero, as
/// `math.round(x, places)` rounds. Every digit is written, with no
/// exponent.
pub fn float_places(x: f64, places: i64) -> Result<String, String> {
    let places = checked(places)?;
    if !x.is_finite() {
        return Ok(crate::format_float(x));
    }
    // `format!` rounds the exact value too, but a half to even. `x` is an
    // odd number over `2^k`, which has `k` digits after the point, the
    // last a 5: so it is a half exactly when `k` is one more than `places`.
    let bits = x.to_bits();
    let fraction = bits & ((1 << 52) - 1);
    let (m, e) = match (bits >> 52) & 0x7ff {
        0 => (fraction, -1074),
        exponent => (fraction | 1 << 52, exponent as i64 - 1075),
    };
    let digits = -(e + i64::from(m.trailing_zeros()));
    if m != 0 && digits == places as i64 + 1 {
        return decimal_places(&format!("{x:.0$}", places + 1), places as i64);
    }
    // No float has more than 1074 digits after the point: past them it is
    // zeros, more of them than `format!` takes.
    let written = places.min(1074);
    let mut out = format!("{x:.written$}");
    out.extend(std::iter::repeat_n('0', places - written));
    Ok(unsigned_zero(out))
}

/// `shown`, a number as `print` or the functions above write it, with
/// `mark` between each three digits before the point. One written with an
/// exponent has no thousands to part.
pub fn thousands(shown: &str, mark: &str) -> String {
    let shown = unsigned_zero(shown.to_string());
    let (sign, rest) = match shown.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", shown.as_str()),
    };
    let (whole, after) = match rest.find('.') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    if !rest.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return shown;
    }
    let mut out = String::from(sign);
    for (i, digit) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(digit);
    }
    out + after
}

/// `-0.00` as `0.00`.
fn unsigned_zero(text: String) -> String {
    match text.strip_prefix('-') {
        Some(rest) if rest.bytes().all(|b| b == b'0' || b == b'.') => rest.to_string(),
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_and_decimals() {
        let cases = [
            ("4.5", 2, "4.50"),
            ("5", 2, "5.00"),
            ("5", 0, "5"),
            ("2.345", 2, "2.35"),
            ("-2.345", 2, "-2.35"),
            ("9.995", 2, "10.00"),
            ("-0.001", 2, "0.00"),
            ("2.5", 0, "3"),
            (
                "123456789012345678901234567890123456789.125",
                2,
                "123456789012345678901234567890123456789.13",
            ),
        ];
        for (shown, places, want) in cases {
            assert_eq!(decimal_places(shown, places).unwrap(), want, "{shown}");
        }
        assert!(decimal_places("1", -1).is_err());
        assert!(decimal_places("1", MOST_PLACES + 1).is_err());
    }

    #[test]
    fn floats_round_the_value_they_hold() {
        let cases = [
            (4.5, 2, "4.50"),
            (2.675, 2, "2.67"),
            (0.125, 2, "0.13"),
            (-0.125, 2, "-0.13"),
            (0.375, 2, "0.38"),
            (2.5, 0, "3"),
            (0.5, 0, "1"),
            (-0.5, 0, "-1"),
            (-0.001, 2, "0.00"),
            (-0.0, 1, "0.0"),
            (1e21, 2, "1000000000000000000000.00"),
            (1e-7, 3, "0.000"),
            (0.1, 20, "0.10000000000000000555"),
            (5e-324, 2, "0.00"),
            (f64::NAN, 2, "NaN"),
            (f64::NEG_INFINITY, 2, "-inf"),
        ];
        for (x, places, want) in cases {
            assert_eq!(float_places(x, places).unwrap(), want, "{x}");
        }
        assert!(float_places(f64::NAN, -1).is_err());
    }

    /// The digits are those of the number `math.round(x, places)` is the
    /// nearest float to.
    #[test]
    fn floats_agree_with_round() {
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        for i in 0..20_000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            // Every other one ends in few bits, so halves come up.
            let cut = if i % 2 == 0 { 0 } else { 40 };
            let x = ((s >> 11 >> cut) << cut) as f64 / (1u64 << 44) as f64 - 256.0;
            let places = (s % 9) as i64;
            let text = float_places(x, places).unwrap();
            let want = crate::math::round_to(x, places, false, false).unwrap();
            assert_eq!(text.parse::<f64>().unwrap(), want, "{x} to {places}");
        }
    }

    #[test]
    fn parts_the_thousands() {
        let cases = [
            ("1234567", ",", "1,234,567"),
            ("-1234567.125", " ", "-1 234 567.125"),
            ("123", ",", "123"),
            ("-123", ",", "-123"),
            ("1000", "", "1000"),
            ("1.5e21", ",", "1.5e21"),
            ("NaN", ",", "NaN"),
            ("-inf", ",", "-inf"),
            ("-0.0", ",", "0.0"),
        ];
        for (shown, mark, want) in cases {
            assert_eq!(thousands(shown, mark), want, "{shown}");
        }
    }
}
