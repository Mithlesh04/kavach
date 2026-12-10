// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Decimal<digits: 10, places: 2>` (spec 2.1, decision 0137): at most
//! `digits` digits, `places` of them after the point. Its values are
//! held as a `Decimal`'s; each result is rounded to `places` and checked
//! against `digits` while the program runs. Here: the type, the
//! conversion `Decimal<…>(x)`, and literals that must fit it.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

const WRITTEN: &str = "`Decimal<digits: 10, places: 2>`";

impl Checker<'_> {
    /// `Decimal<digits: d, places: p>`, from the numbers written after
    /// `Decimal`; a plain `Decimal` after an error.
    pub(crate) fn decimal_type(&mut self, nums: &[&TypeExpr], span: Span) -> Ty {
        let fallback = Ty::Prim(Prim::Decimal);
        let (mut digits, mut places) = (None, None);
        for n in nums {
            let TypeKind::Num { name, value } = &n.kind else {
                continue;
            };
            let Some(name) = name else {
                self.error(
                    n.span,
                    Code::TypeMismatch,
                    format!("a number in a type has a name: write {WRITTEN} (spec 2.9)"),
                );
                return fallback;
            };
            let Some(v) = self.const_num(value) else {
                self.error(
                    value.span,
                    Code::Check,
                    "`digits` and `places` are whole-number literals or constants known while compiling (spec 2.9)",
                );
                return fallback;
            };
            match name.name.as_str() {
                "digits" => digits = Some(v),
                "places" => places = Some(v),
                other => {
                    self.error(
                        name.span,
                        Code::Arguments,
                        format!("`Decimal` has no number `{other}`: it takes `digits` and `places`, as {WRITTEN} (spec 2.1)"),
                    );
                    return fallback;
                }
            }
        }
        let (Some(d), Some(p)) = (digits, places) else {
            self.error(
                span,
                Code::Arguments,
                format!(
                    "`Decimal` with numbers takes both `digits` and `places`: {WRITTEN} (spec 2.1)"
                ),
            );
            return fallback;
        };
        if !(1..=65_535).contains(&d) {
            self.error(
                span,
                Code::Check,
                format!("`digits` is from 1 to 65,535, not {d} (spec 2.1)"),
            );
            return fallback;
        }
        if !(0..=d).contains(&p) {
            self.error(
                span,
                Code::Check,
                format!("`places` is from 0 to `digits`, which is {d}, not {p} (spec 2.1)"),
            );
            return fallback;
        }
        Ty::Prim(Prim::Places(d as u16, p as u16))
    }

    /// `Decimal<digits: 10, places: 2>(x)`: a conversion, rounding `x` to
    /// the type's places (spec 2.1). `None` for any other call.
    pub(crate) fn decimal_type_call(
        &mut self,
        name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        if name != "Decimal" || generics.is_empty() {
            return None;
        }
        // A type given is the one mistake: no message about the numbers.
        if let Some(g) = generics
            .iter()
            .find(|g| !matches!(g.kind, TypeKind::Num { .. }))
        {
            self.error(
                g.span,
                Code::Arguments,
                format!("`Decimal` takes no type: write {WRITTEN} (spec 2.1)"),
            );
            for a in args {
                self.value(&a.value, None);
            }
            return Some(Ty::Error);
        }
        let nums: Vec<&TypeExpr> = generics.iter().collect();
        match self.decimal_type(&nums, span) {
            Ty::Prim(p) => Some(self.convert(p, args, span)),
            t => Some(t),
        }
    }

    /// `json.decode_texts` into a record with a `Decimal<digits: …,
    /// places: …>` field: not built yet (spec 2.1).
    pub(crate) fn no_places_from_text(&mut self, t: &Ty, span: Span) {
        let Ty::Adt(def, _) = t else {
            return;
        };
        let Some(crate::checker::Shape::Record(fields)) = self.types.get(def).map(|i| &i.shape)
        else {
            return;
        };
        let places = fields.iter().find(|f| match &f.ty {
            Ty::Optional(t) => matches!(**t, Ty::Prim(Prim::Places(..))),
            t => matches!(t, Ty::Prim(Prim::Places(..))),
        });
        if let Some(f) = places {
            let message = format!(
                "field `{}` is a `{}`, and reading one from text is not built yet: make it a `Decimal` (spec 2.1)",
                f.name,
                self.show(&f.ty)
            );
            self.error(span, Code::Check, message);
        }
    }

    /// A literal given as a `Decimal<digits: d, places: p>` must fit it as
    /// written: it is never rounded without a word (spec 2.1).
    pub(crate) fn check_places_literal(&mut self, span: Span, text: &str, d: u16, p: u16) {
        let Some((before, after)) = written_digits(text) else {
            return;
        };
        let name = Prim::Places(d, p).name();
        if after > u64::from(p) {
            self.error(
                span,
                Code::TypeMismatch,
                format!("`{text}` has {after} places, and `{name}` has {p}: write it with {p} or fewer (spec 2.1)"),
            );
        } else if before > u64::from(d - p) {
            let most = d - p;
            self.error(
                span,
                Code::TypeMismatch,
                format!("`{text}` has {before} digits before the point, and `{name}` holds at most {most} (spec 2.1)"),
            );
        }
    }
}

/// How many digits number literal `text` has before the point, leading
/// zeros left out, and how many after it, as written: `2.50` has 1 and
/// 2, `2.5e3` 4 and 0. `None` when it isn't a number.
fn written_digits(text: &str) -> Option<(u64, u64)> {
    let text = text.replace('_', "");
    let (number, exponent) = match text.split_once(['e', 'E']) {
        Some((n, e)) => (n.to_string(), e.parse::<i64>().ok()?),
        None => (text, 0),
    };
    let (int, frac) = number.split_once('.').unwrap_or((&number, ""));
    let digits = format!("{int}{frac}");
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let scale = i64::try_from(frac.len()).ok()? - exponent;
    let significant = digits.trim_start_matches('0').len() as i64;
    let before = (significant - scale).max(0);
    Some((before as u64, scale.max(0) as u64))
}

#[cfg(test)]
mod tests {
    use super::written_digits;

    #[test]
    fn literals_count_their_digits_as_written() {
        let cases = [
            ("19.99", (2, 2)),
            ("1.234", (1, 3)),
            ("2.50", (1, 2)),
            ("0.05", (0, 2)),
            ("123_456.7", (6, 1)),
            ("2.5e3", (4, 0)),
            ("25e-3", (0, 3)),
            ("100", (3, 0)),
            ("0", (0, 0)),
        ];
        for (text, want) in cases {
            assert_eq!(written_digits(text), Some(want), "{text}");
        }
    }
}
