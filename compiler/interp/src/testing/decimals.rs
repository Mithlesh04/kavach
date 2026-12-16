// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generated decimals (spec 11.3): a `Decimal`, or one of the digits and
//! places its type gives (2.1), which a generated value always fits.

use super::rng::Rng;
use crate::decimal_places::fit;
use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{ExprKind, TypeExpr, TypeKind};
use kavach_checker::Prim;
use kavach_runtime_core::Decimal;

/// The whole part of a random decimal goes up to this, either side of 0.
const MOST: i128 = 1_000_000;

impl Interp<'_> {
    /// The type of `digits: 8, places: 2` in a `Decimal`'s `<…>`, each a
    /// number or a constant's name.
    pub(super) fn places_in(&self, numbers: &[TypeExpr]) -> Option<Prim> {
        let number = |want: &str| {
            let value = numbers.iter().find_map(|t| match &t.kind {
                TypeKind::Num {
                    name: Some(n),
                    value,
                } if n.name == want => Some(value),
                _ => None,
            })?;
            match &value.kind {
                ExprKind::Int(n) => u16::try_from(*n).ok(),
                ExprKind::Name(id) => {
                    let def = self.c.resolution.uses.get(&id.span.start)?;
                    u16::try_from(*self.c.numbers.consts.get(def)?).ok()
                }
                _ => None,
            }
        };
        Some(Prim::Places(number("digits")?, number("places")?))
    }
}

/// The `at`th value always tried first, with the numbers `near` a rule
/// and those beside them, or a random one.
pub(super) fn generate<'a>(p: Prim, at: Option<usize>, near: &[i128], rng: &mut Rng) -> Value<'a> {
    let held = |text: &str| fit(&Value::Decimal(Decimal::parse(text)?), p);
    let zero = Value::Decimal(Decimal::from_int(0));
    let Some(at) = at else {
        let most = match p {
            Prim::Places(d, places) => (10_i128.checked_pow(u32::from(d.saturating_sub(places))))
                .map_or(MOST, |n| MOST.min(n - 1)),
            _ => MOST,
        };
        let text = format!("{}.{:02}", rng.range(-most, most), rng.below(100));
        return held(&text).unwrap_or(zero);
    };
    let mut edges: Vec<String> = ["0", "1", "-1", "0.01", "0.1", "123.456", "999999999999.99"]
        .map(String::from)
        .to_vec();
    // The largest and the smallest its type holds: `999999.99`.
    if let Prim::Places(d, places) = p {
        let (d, places) = (usize::from(d), usize::from(places));
        let whole = "9".repeat(d.saturating_sub(places));
        let largest = format!("0{whole}.{}0", "9".repeat(places));
        edges.extend([format!("-{largest}"), largest]);
    }
    let beside = near.iter().flat_map(|n| [n - 1, *n, n.saturating_add(1)]);
    edges.extend(beside.map(|n| n.to_string()));
    let mut values: Vec<Value> = edges.iter().filter_map(|e| held(e)).collect();
    match values.len() {
        0 => zero,
        n => values.swap_remove(at % n),
    }
}
