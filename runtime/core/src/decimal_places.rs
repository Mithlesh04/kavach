// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Decimal<digits: d, places: p>` (spec 2.1): a `Decimal` of at most `d`
//! digits, `p` of them after the point. Its values are plain decimals;
//! these say whether one fits, for the interpreter and native code.

use crate::big_decimal::AnyDecimal;
use crate::decimal::Decimal;
use std::cmp::Ordering;

impl AnyDecimal {
    /// This value as a `Decimal<digits, places>` holds it: rounded to
    /// `places` places, a half away from zero; `None` when it then has
    /// more than `digits - places` digits before the point.
    pub fn fit(&self, digits: u32, places: u32) -> Option<AnyDecimal> {
        let rounded = self.round(places, false);
        let limit = AnyDecimal::parse(&format!("1e{}", digits.saturating_sub(places)))?;
        let zero = AnyDecimal::Small(Decimal::from_int(0));
        let size = match rounded.compare(&zero) {
            Ordering::Less => rounded.neg(),
            _ => rounded.clone(),
        };
        (size.compare(&limit) == Ordering::Less).then_some(rounded)
    }

    /// This value as a `Decimal<digits, places>`, when it fits with no
    /// rounding (spec 2.12): `1.50` is `1.5` in one place, `1.25` fits
    /// none.
    pub fn holds(&self, digits: u32, places: u32) -> Option<AnyDecimal> {
        let fitted = self.fit(digits, places)?;
        (fitted.compare(self) == Ordering::Equal).then_some(fitted)
    }
}

#[cfg(test)]
mod tests {
    use crate::AnyDecimal;

    fn fit(text: &str, digits: u32, places: u32) -> Option<String> {
        let d = AnyDecimal::parse(text).unwrap();
        d.fit(digits, places).map(|d| d.to_string())
    }

    #[test]
    fn values_round_a_half_away_from_zero_and_keep_their_size() {
        let cases = [
            ("3.5982", 10, 2, Some("3.60")),
            ("2.345", 10, 2, Some("2.35")),
            ("-2.345", 10, 2, Some("-2.35")),
            ("1.5", 10, 2, Some("1.5")),
            ("99999999.99", 10, 2, Some("99999999.99")),
            ("-99999999.99", 10, 2, Some("-99999999.99")),
            ("99999999.995", 10, 2, None),
            ("100000000", 10, 2, None),
            ("0.5", 2, 2, Some("0.5")),
            ("1", 2, 2, None),
            ("12.5", 2, 0, Some("13")),
            ("99.5", 2, 0, None),
            ("123456789012345678901234567890123456789.5", 38, 0, None),
            (
                "123456789012345678901234567890123456789.5",
                39,
                0,
                Some("123456789012345678901234567890123456790"),
            ),
        ];
        for (text, digits, places, want) in cases {
            assert_eq!(fit(text, digits, places).as_deref(), want, "{text}");
        }
    }

    #[test]
    fn holds_takes_only_values_that_need_no_rounding() {
        let holds = |text: &str| {
            let d = AnyDecimal::parse(text).unwrap();
            d.holds(10, 2).map(|d| d.to_string())
        };
        assert_eq!(holds("19.99").as_deref(), Some("19.99"));
        assert_eq!(holds("1.500").as_deref(), Some("1.50"));
        assert_eq!(holds("1.234"), None);
        assert_eq!(holds("123456789"), None);
    }
}
