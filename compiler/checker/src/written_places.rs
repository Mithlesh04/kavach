// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A constant worked out from number literals in a `Decimal<digits: …,
//! places: …>` (spec 2.1): `62 / 1000` is 0.062, and a type of 2 places
//! would round it to 0.06 before it is used. A literal is never rounded
//! without a word, and neither is a constant: one that needs more places
//! than its type has is an error. One that fits, though a step of it
//! doesn't (`1 / 8 * 8`), is worked out here, exactly.

use crate::checker::Checker;
use crate::constants::Exact;
use crate::number_mismatch::fits_places;
use crate::ty::Prim;
use crate::written_numbers::one_number;
use kavach_ast::Code;
use kavach_ast::*;
use num_bigint::{BigInt, Sign};

/// The places a `Decimal` division that doesn't end keeps (spec 2.1).
const ENDLESS: u32 = 18;

/// A constant's exact value, and the places a `Decimal` would keep.
struct Worked {
    value: Exact,
    scale: u32,
    /// Whether every step of it fits the type.
    steps_fit: bool,
}

impl Checker<'_> {
    /// Constant `e` in a `Decimal<digits: digits, places: places>`, where
    /// `factor` is what it is multiplied with, if it is. One literal alone
    /// is checked as written (`decimal_places.rs`).
    pub(crate) fn places_in_type(
        &mut self,
        e: &Expr,
        digits: u16,
        places: u16,
        factor: Option<&str>,
    ) {
        if one_number(e) {
            return;
        }
        let Some(w) = worked(e, digits, places) else {
            return;
        };
        let name = Prim::Places(digits, places).name();
        let needs = places_of(&w.value);
        if needs.is_none_or(|n| n > u32::from(places)) {
            let what = match needs {
                Some(n) => format!(
                    "this constant is {}, which has {n} places, and `{name}` has {places}",
                    shown(&w.value, n)
                ),
                None => format!(
                    "this constant is {}…, which never ends, and `{name}` has {places} places",
                    shown(&w.value, u32::from(places) + 3)
                ),
            };
            let instead = match (factor, quotient(e, &w.value, needs)) {
                (Some(x), Some((n, d))) => {
                    format!("multiply first, then divide, as `{x} * {n} / {d}`")
                }
                _ => match needs {
                    Some(n) => format!("use a type with {n} places, or a plain `Decimal`"),
                    None => "use a plain `Decimal`, or write the digits you mean".to_string(),
                },
            };
            let message = format!(
                "{what}: a constant is never rounded without a word, so {instead} (spec 2.1)"
            );
            return self.error(e.span, Code::TypeMismatch, message);
        }
        let Some(scale) = needs.map(|n| w.scale.min(u32::from(places)).max(n)) else {
            return;
        };
        if !digits_fit(&w.value, digits, places) {
            // One operator on two numbers has the run's message (1.8),
            // which is for those of 64 bits (`always_panics/numbers.rs`).
            fn simple(x: &Expr) -> bool {
                match &x.kind {
                    ExprKind::Int(_) | ExprKind::Float(_) => true,
                    ExprKind::Unary(UnaryOp::Neg, x) => simple(x),
                    _ => false,
                }
            }
            if !matches!(&e.kind, ExprKind::Binary(_, l, r) if simple(l) && simple(r)) {
                let message = format!(
                    "this constant is {}, which doesn't fit in `{name}` (spec 2.1)",
                    shown(&w.value, scale)
                );
                self.error(e.span, Code::AlwaysFails, message);
            }
        } else if !w.steps_fit {
            let made = (Prim::Places(digits, places), shown(&w.value, scale));
            (self.sizes.written.fitted).insert((e.span.start, e.span.end), made);
        }
    }
}

/// Constant `e` of generic code, shown, when `p`, a `Decimal<digits: …,
/// places: …>` the code is given, doesn't hold it, or a step of it, with
/// no rounding (spec 2.9).
pub(crate) fn unheld(e: &Expr, p: Prim) -> Option<String> {
    let Prim::Places(digits, places) = p else {
        return None;
    };
    let w = worked(e, digits, places)?;
    let needs = places_of(&w.value);
    let held = match one_number(e) {
        true => fits_places(e, p),
        false => {
            w.steps_fit
                && needs.is_some_and(|n| n <= u32::from(places))
                && digits_fit(&w.value, digits, places)
        }
    };
    (!held).then(|| match needs {
        Some(n) => shown(&w.value, n.max(w.scale.min(ENDLESS))),
        None => format!("{}…", shown(&w.value, u32::from(places) + 3)),
    })
}

/// Constant `e` worked out exactly; `None` for one with no value, or with
/// a `**`, which is an error of its own.
fn worked(e: &Expr, digits: u16, places: u16) -> Option<Worked> {
    let mut w = match &e.kind {
        ExprKind::Int(n) => Worked {
            value: Exact::whole(BigInt::from(*n)),
            scale: 0,
            steps_fit: true,
        },
        ExprKind::BigInt(text) => Worked {
            value: Exact::whole(text.parse().ok()?),
            scale: 0,
            steps_fit: true,
        },
        ExprKind::Float(text) => Worked {
            value: Exact::of_text(text)?,
            scale: crate::decimal_places::written_digits(text)?
                .1
                .try_into()
                .ok()?,
            steps_fit: true,
        },
        ExprKind::Unary(UnaryOp::Neg, x) => {
            let w = worked(x, digits, places)?;
            let value = Exact {
                num: -w.value.num,
                den: w.value.den,
            };
            Worked { value, ..w }
        }
        ExprKind::Binary(op, l, r) => {
            let (a, b) = (worked(l, digits, places)?, worked(r, digits, places)?);
            let steps_fit = a.steps_fit && b.steps_fit;
            let (wide, sum) = (a.scale.max(b.scale), a.scale.checked_add(b.scale)?);
            let value = match op {
                BinaryOp::Rem => remainder(a.value, b.value)?,
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                    Exact::combine(a.value, *op, b.value)?
                }
                _ => return None,
            };
            let scale = match op {
                BinaryOp::Mul => sum,
                BinaryOp::Div => places_of(&value).unwrap_or(ENDLESS),
                _ => wide,
            };
            Worked {
                value,
                scale,
                steps_fit,
            }
        }
        _ => return None,
    };
    w.steps_fit &= places_of(&w.value).is_some_and(|n| n <= u32::from(places))
        && digits_fit(&w.value, digits, places);
    Some(w)
}

/// `a % b`, with the sign of `a` (spec 1.8).
fn remainder(a: Exact, b: Exact) -> Option<Exact> {
    let times = Exact::combine(a.clone(), BinaryOp::Div, b.clone())?;
    let whole = Exact::whole(times.num / times.den);
    let taken = Exact::combine(whole, BinaryOp::Mul, b)?;
    Exact::combine(a, BinaryOp::Sub, taken)
}

/// `v` as a fraction in its lowest terms.
fn lowest(v: &Exact) -> (BigInt, BigInt) {
    let (mut a, mut b) = (v.num.clone(), v.den.clone());
    while b.sign() != Sign::NoSign {
        (a, b) = (b.clone(), a % b);
    }
    // Never 0, as `den` is above 0.
    let common = BigInt::from(a.magnitude().clone());
    (&v.num / &common, &v.den / &common)
}

/// How many places after the point hold `v` exactly; `None` when it has
/// no end, as 1/3.
pub(crate) fn places_of(v: &Exact) -> Option<u32> {
    let (_, mut den) = lowest(v);
    let mut count = |n: u32| {
        let mut times = 0;
        while (&den % n).sign() == Sign::NoSign {
            den /= n;
            times += 1;
        }
        times
    };
    let (twos, fives) = (count(2), count(5));
    (den == BigInt::from(1)).then_some(twos.max(fives))
}

fn ten(n: u32) -> BigInt {
    BigInt::from(10).pow(n)
}

/// Whether `v`, which has no more than `places` places, fits the digits
/// before the point.
fn digits_fit(v: &Exact, digits: u16, places: u16) -> bool {
    let most = ten(u32::from(digits.saturating_sub(places)));
    *v.num.magnitude() < *(most * &v.den).magnitude()
}

/// `v` with `places` digits after the point, the rest cut off.
pub(crate) fn shown(v: &Exact, places: u32) -> String {
    let cut = &v.num * ten(places) / &v.den;
    let digits = cut.magnitude().to_string();
    let minus = if v.num.sign() == Sign::Minus { "-" } else { "" };
    if places == 0 {
        return format!("{minus}{digits}");
    }
    let digits = format!("{digits:0>width$}", width = places as usize + 1);
    let (whole, rest) = digits.split_at(digits.len() - places as usize);
    format!("{minus}{whole}.{rest}")
}

/// Constant `e`, of value `v`, as one number divided by another, for `x *
/// n / d`: as written when it is a division of two whole numbers, else
/// `985 / 1000` for 0.985. `None` for a negative one, which would need
/// brackets.
fn quotient(e: &Expr, v: &Exact, needs: Option<u32>) -> Option<(String, String)> {
    if let ExprKind::Binary(BinaryOp::Div, l, r) = &e.kind
        && let (ExprKind::Int(n), ExprKind::Int(d)) = (&l.kind, &r.kind)
    {
        return Some((n.to_string(), d.to_string()));
    }
    let (n, d) = match needs {
        Some(places) => (&v.num * ten(places) / &v.den, ten(places)),
        None => lowest(v),
    };
    (n.sign() == Sign::Plus).then(|| (n.to_string(), d.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(num: i64, den: i64) -> Exact {
        Exact {
            num: num.into(),
            den: den.into(),
        }
    }

    #[test]
    fn a_fraction_ends_after_its_twos_and_fives() {
        let cases = [
            ((62, 1000), Some(3), "0.062"),
            ((1, 8), Some(3), "0.125"),
            ((-5, 4), Some(2), "-1.25"),
            ((6, 3), Some(0), "2"),
            ((0, 7), Some(0), "0"),
            ((300, 100), Some(0), "3"),
            ((1, 3), None, "0.33333"),
            ((5, 1200), None, "0.00416"),
        ];
        for ((n, d), places, text) in cases {
            let v = exact(n, d);
            assert_eq!(places_of(&v), places, "{n} / {d}");
            assert_eq!(shown(&v, places.unwrap_or(5)), text, "{n} / {d}");
        }
    }

    #[test]
    fn a_remainder_keeps_the_sign_of_its_left_side() {
        for ((a, b), want) in [((75, 2), 1), ((-7, 2), -1), ((7, -2), 1)] {
            let got = remainder(exact(a, 1), exact(b, 1)).expect("a value");
            assert_eq!(lowest(&got), (want.into(), 1.into()), "{a} % {b}");
        }
    }
}
