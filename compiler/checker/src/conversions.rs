// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Conversions between built-in types, one form for all: `T(value)`
//! (spec 2.1). Text read as a number, `Bool` or `Char` can fail; a
//! literal is read here, so `Int("2")` can't fail and `Int("abc")` is an
//! error now rather than at run time.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use num_bigint::BigInt;

/// Whether `text`, read whole with spaces around it allowed, is a valid
/// `p`. The run time reads it the same way (`interp`, `rt_numbers.rs`).
pub(crate) fn reads_as(text: &str, p: Prim) -> bool {
    let s = text.trim();
    match p {
        Prim::Float | Prim::Float32 => s.parse::<f64>().is_ok(),
        Prim::Decimal => is_decimal(s),
        Prim::BigInt => s.parse::<BigInt>().is_ok(),
        Prim::Bool => matches!(s, "true" | "false"),
        Prim::Char => text.chars().count() == 1,
        p if p.is_int() => s
            .parse::<BigInt>()
            .is_ok_and(|n| crate::constants::fits(&n, p)),
        _ => false,
    }
}

/// `-12.50`, `1_000`, `2.5e-3`: what `Decimal` reads. An exponent past
/// 10,000 either way isn't (spec 2.1), as `json::exponent_fits` has it.
fn is_decimal(s: &str) -> bool {
    let s = s.replace('_', "");
    let (number, exponent) = match s.split_once(['e', 'E']) {
        Some((n, e)) => (n.to_string(), Some(e)),
        None => (s, None),
    };
    let digits = number.strip_prefix(['-', '+']).unwrap_or(&number);
    let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let all = |t: &str| t.chars().all(|c| c.is_ascii_digit());
    !(int.is_empty() && frac.is_empty())
        && all(int)
        && all(frac)
        && exponent.is_none_or(|e| {
            e.parse::<i32>()
                .is_ok_and(|e| (-10_000..=10_000).contains(&e))
        })
}

/// Whether `e` is a number written with a point whose nearest float is
/// another number.
fn float_loses(e: &Expr) -> bool {
    use crate::always_panics::{compare_exact, exact};
    let Some(text) = crate::number_advice::written_number(e).filter(|t| t.contains('.')) else {
        return false;
    };
    let text = text.trim_start_matches('-');
    let near = (text.replace('_', "").parse::<f64>().ok()).map(|f| format!("{f}"));
    match (exact(text), near.as_deref().and_then(exact)) {
        (Some(a), Some(b)) => compare_exact(&a, &b).is_ne(),
        _ => false,
    }
}

/// The text of a string literal with no `{…}` in it.
fn literal_text(e: &Expr) -> Option<String> {
    let ExprKind::Str(parts) = &e.kind else {
        return None;
    };
    parts
        .iter()
        .map(|p| match p {
            StrPart::Text(t) => Some(t.as_str()),
            StrPart::Expr(_) => None,
        })
        .collect()
}

impl Checker<'_> {
    /// `T(value)` for built-in type `p`.
    pub(crate) fn convert(&mut self, p: Prim, args: &[Arg], span: Span) -> Ty {
        let name = p.name();
        if args.len() != 1 {
            self.error(
                span,
                Code::Arguments,
                format!("`{name}` takes one argument"),
            );
        }
        let Some(arg) = args.first() else {
            return Ty::Error;
        };
        // `Decimal(1234567890123456789.12)`: a written number that a float
        // can't hold is read as the `Decimal` it is, never rounded (2.1).
        let t = self.value(&arg.value, None);
        if p.is_decimal() && float_loses(&arg.value) {
            self.inf.unify(&t, &Ty::Prim(Prim::Decimal));
        }
        let from = self.inf.resolve(&t);
        if p == Prim::String && matches!(from, Ty::Prim(Prim::Bytes)) {
            let b = match &arg.value.kind {
                ExprKind::Name(id) => id.name.as_str(),
                _ => "b",
            };
            self.warn(span, Code::Check, &format!("this is the printed form of the `Bytes`, such as `Bytes(6869)`, not their text: write `{b}.text()` for the text, or `` `{{{b}}}` `` for the printed form (spec 2.13)"));
        }
        let whole = |q: Prim| q.is_int() || q == Prim::BigInt;
        let ok = match (&from, p) {
            (_, Prim::String) => true,
            // Text is read as a `Decimal` first (spec 2.1).
            (Ty::Prim(Prim::String) | Ty::Builtin("StrView", _), Prim::Places(..)) => {
                self.error(
                    span,
                    Code::TypeMismatch,
                    format!("text is not read straight into a `{name}`: read it as a `Decimal`, then convert, as `{name}(try Decimal(text))` (spec 2.1)"),
                );
                return Ty::Prim(p);
            }
            (Ty::Prim(Prim::String), q)
                if q.is_numeric() || matches!(q, Prim::Bool | Prim::Char) =>
            {
                return self.convert_text(&arg.value, p);
            }
            // A view is read as its text, with nothing copied (spec 2.18).
            (Ty::Builtin("StrView", _), q)
                if q.is_numeric() || matches!(q, Prim::Bool | Prim::Char) =>
            {
                return self.convert_text(&arg.value, p);
            }
            (Ty::Prim(Prim::Char), q) => whole(q),
            (Ty::Prim(q), Prim::Char) => whole(*q),
            (Ty::Prim(q), to) => q.is_numeric() && to.is_numeric(),
            // A `T: Number` converts to any number type (spec 2.9).
            (Ty::Param(_), to) => to.is_numeric() && self.number_param(&from, false),
            (Ty::Var(_) | Ty::Error | Ty::Never, _) => true,
            _ => false,
        };
        if !ok {
            let shown = self.show(&t);
            let then = format!("{name}($)");
            let mut help = self.unknown_help(&from, &arg.value, "Float", &then);
            // A `Bool` has no number: say how to choose one (spec 2.1).
            if matches!(from, Ty::Prim(Prim::Bool)) && p.is_numeric() {
                let b = match &arg.value.kind {
                    ExprKind::Name(id) => id.name.as_str(),
                    _ => "b",
                };
                let (one, zero) = match p {
                    Prim::Float | Prim::Float32 => ("1.0", "0.0"),
                    _ => ("1", "0"),
                };
                help = format!(": write `if {b} {{ {one} }} else {{ {zero} }}` (spec 2.1)");
            }
            self.error(
                span,
                Code::TypeMismatch,
                format!("can't convert `{shown}` to `{name}`{help}"),
            );
        }
        Ty::Prim(p)
    }

    /// `T(text)`: a failing call, or for a literal the value it reads.
    fn convert_text(&mut self, text: &Expr, p: Prim) -> Ty {
        let name = p.name();
        if let Some(literal) = literal_text(text) {
            if !reads_as(&literal, p) {
                self.error(
                    text.span,
                    Code::TypeMismatch, format!("`{literal}` is not a valid {name}, so `{name}(\"{literal}\")` would always fail. Text in a `let` is read while the program runs: `let text = \"{literal}\"`, then `{name}(text) catch …` (spec 2.1)"),
                );
                return Ty::Error;
            }
            return Ty::Prim(p);
        }
        Ty::Result(
            Box::new(Ty::Prim(p)),
            Box::new(Ty::Builtin("ParseError", Vec::new())),
        )
    }
}
