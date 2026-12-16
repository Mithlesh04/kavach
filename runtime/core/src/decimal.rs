// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Exact base-10 numbers for money (spec 2.1): `0.1 + 0.2 == 0.3`.

use std::cmp::Ordering;
use std::fmt;

/// `mantissa × 10^-scale`. `499.00` is (49900, 2) and keeps printing as
/// `499.00` (spec 1.11).
#[derive(Clone, Copy, Debug)]
pub struct Decimal {
    pub mantissa: i128,
    pub scale: u32,
}

/// Digits kept after the point when a division doesn't end.
pub(crate) const DIVISION_SCALE: u32 = 18;

// `add`, `sub`… return `None` on overflow, so they are not the `std::ops` traits.
#[allow(clippy::should_implement_trait)]
impl Decimal {
    pub fn from_int(n: i128) -> Decimal {
        Decimal {
            mantissa: n,
            scale: 0,
        }
    }

    /// Parses literal text such as `499.00`, `1_000` or `2.5e-3`.
    pub fn parse(text: &str) -> Option<Decimal> {
        let text = text.replace('_', "");
        let (number, exponent) = match text.split_once(['e', 'E']) {
            Some((n, e)) => (n.to_string(), e.parse::<i32>().ok()?),
            None => (text, 0),
        };
        let (int, frac) = number.split_once('.').unwrap_or((&number, ""));
        let mantissa: i128 = format!("{int}{frac}").parse().ok()?;
        let scale = i32::try_from(frac.len()).ok()?.checked_sub(exponent)?;
        Some(if scale >= 0 {
            Decimal {
                mantissa,
                scale: scale as u32,
            }
        } else {
            Decimal {
                mantissa: mantissa.checked_mul(10i128.checked_pow((-scale) as u32)?)?,
                scale: 0,
            }
        })
    }

    fn rescale(self, scale: u32) -> Option<i128> {
        self.mantissa
            .checked_mul(10i128.checked_pow(scale - self.scale)?)
    }

    fn aligned(self, other: Decimal) -> Option<(i128, i128, u32)> {
        let scale = self.scale.max(other.scale);
        Some((self.rescale(scale)?, other.rescale(scale)?, scale))
    }

    pub fn add(self, other: Decimal) -> Option<Decimal> {
        let (a, b, scale) = self.aligned(other)?;
        Some(Decimal {
            mantissa: a.checked_add(b)?,
            scale,
        })
    }

    pub fn sub(self, other: Decimal) -> Option<Decimal> {
        let (a, b, scale) = self.aligned(other)?;
        Some(Decimal {
            mantissa: a.checked_sub(b)?,
            scale,
        })
    }

    pub fn mul(self, other: Decimal) -> Option<Decimal> {
        Some(Decimal {
            mantissa: self.mantissa.checked_mul(other.mantissa)?,
            scale: self.scale + other.scale,
        })
    }

    /// `None` on division by zero or overflow. It keeps 18 places, or its
    /// operands' when they have more, and cuts the rest off (spec 2.1).
    pub fn div(self, other: Decimal) -> Option<Decimal> {
        if other.mantissa == 0 {
            return None;
        }
        let scale = self.scale.max(other.scale).max(DIVISION_SCALE);
        let a = self.rescale(scale + other.scale)?;
        let q = a / other.mantissa;
        // One that ends within them keeps the fewest that hold it.
        let keep = match a % other.mantissa {
            0 => 0,
            _ => self.scale.max(other.scale),
        };
        Some(Decimal { mantissa: q, scale }.trimmed(keep))
    }

    /// Removes trailing zeros beyond `keep` digits after the point.
    fn trimmed(mut self, keep: u32) -> Decimal {
        while self.scale > keep && self.mantissa % 10 == 0 {
            self.mantissa /= 10;
            self.scale -= 1;
        }
        self
    }

    /// Rounded to `places` digits after the point, as
    /// [`AnyDecimal::round`](crate::AnyDecimal::round). It always fits:
    /// rounding drops digits, so the result is never larger.
    pub fn round(self, places: u32, even: bool) -> Decimal {
        if self.scale <= places {
            return self;
        }
        // Dropping more digits than an `i128` holds leaves less than half
        // of the last place kept: 0.
        let Some(drop) = 10i128.checked_pow(self.scale - places) else {
            return Decimal {
                mantissa: 0,
                scale: places,
            };
        };
        let (q, r) = (self.mantissa / drop, self.mantissa % drop);
        let up = match (r.unsigned_abs() * 2).cmp(&drop.unsigned_abs()) {
            Ordering::Greater => true,
            Ordering::Less => false,
            Ordering::Equal => !even || q % 2 != 0,
        };
        // `q` is at most a tenth of the mantissa, so one more fits.
        let q = match (up, self.mantissa < 0) {
            (true, true) => q - 1,
            (true, false) => q + 1,
            (false, _) => q,
        };
        Decimal {
            mantissa: q,
            scale: places,
        }
    }

    pub fn neg(self) -> Decimal {
        Decimal {
            mantissa: -self.mantissa,
            scale: self.scale,
        }
    }

    pub fn to_f64(self) -> f64 {
        self.mantissa as f64 / 10f64.powi(self.scale as i32)
    }

    /// The whole-number part, rounded toward zero.
    pub fn trunc(self) -> i128 {
        self.mantissa / 10i128.pow(self.scale)
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other) == Some(Ordering::Equal)
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(match self.aligned(*other) {
            Some((a, b, _)) => a.cmp(&b),
            None => order_apart(*self, *other),
        })
    }
}

/// The order of `x` and `y` when lining up their points doesn't fit in
/// 128 bits (a 39-digit whole number and `100.5`): by sign, then the
/// whole part, then the digits after the point.
fn order_apart(x: Decimal, y: Decimal) -> Ordering {
    let (sx, sy) = (x.mantissa.signum(), y.mantissa.signum());
    if sx != sy {
        return sx.cmp(&sy);
    }
    let parts = |d: Decimal| {
        let m = d.mantissa.unsigned_abs();
        match 10u128.checked_pow(d.scale) {
            Some(p) => (m / p, m % p),
            None => (0, m),
        }
    };
    let ((wx, fx), (wy, fy)) = (parts(x), parts(y));
    let width = x.scale.max(y.scale) as usize;
    let after = |f: u128, scale: u32| {
        let digits = format!("{f:0>w$}", w = scale as usize);
        format!("{digits:0<width$}")
    };
    let order = wx
        .cmp(&wy)
        .then_with(|| after(fx, x.scale).cmp(&after(fy, y.scale)));
    if sx < 0 { order.reverse() } else { order }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.mantissa < 0 { "-" } else { "" };
        let digits = self.mantissa.unsigned_abs().to_string();
        if self.scale == 0 {
            return write!(f, "{sign}{digits}");
        }
        let digits = format!("{digits:0>width$}", width = self.scale as usize + 1);
        let (int, frac) = digits.split_at(digits.len() - self.scale as usize);
        write!(f, "{sign}{int}.{frac}")
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;
    use std::cmp::Ordering;

    /// Decimals whose points don't line up in 128 bits still compare
    /// (spec 2.1): a 39-digit whole number against `100.5`.
    #[test]
    fn decimals_too_far_apart_to_line_up_compare() {
        let d = |t: &str| Decimal::parse(t).unwrap();
        let big = "123456789012345678901234567890123456789";
        let negative = format!("-{big}");
        let table = [
            (big, "100.5", Ordering::Greater),
            ("100.5", big, Ordering::Less),
            (negative.as_str(), "-100.5", Ordering::Less),
            (
                "2.5",
                "100000000000000000000000000000000000000",
                Ordering::Less,
            ),
            (
                "-2.5",
                "-100000000000000000000000000000000000000",
                Ordering::Greater,
            ),
            (
                "2.5",
                "-100000000000000000000000000000000000000",
                Ordering::Greater,
            ),
            ("100", "100.0", Ordering::Equal),
        ];
        for (a, b, want) in table {
            assert_eq!(d(a).partial_cmp(&d(b)), Some(want), "{a} vs {b}");
        }
    }
}
