// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `18 / 100` beside a `Decimal`, or in generic code (spec 1.8, decision
//! 0268): two written whole numbers that don't divide evenly. The same
//! text is 0 where it is an `Int`, so there it is an error that shows the
//! number meant.

use crate::checker::Checker;
use crate::constants::{Exact, const_int};
use crate::number_advice::{cast, operation, text};
use crate::written_places::{places_of, shown};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use num_bigint::{BigInt, Sign};

/// A division of written whole numbers with something left over.
struct Uneven<'e> {
    whole: &'e Expr,
    /// The two numbers, and what they give as whole numbers.
    sides: (&'e Expr, &'e Expr),
    quotient: BigInt,
    exact: Exact,
}

/// The first such division in constant `e`.
fn uneven(e: &Expr) -> Option<Uneven<'_>> {
    match &e.kind {
        ExprKind::Unary(_, x) => uneven(x),
        ExprKind::Binary(op, l, r) => uneven(l).or_else(|| uneven(r)).or_else(|| {
            if *op != BinaryOp::Div {
                return None;
            }
            let (a, b) = (const_int(l)?, const_int(r)?);
            let none = |n: &BigInt| n.sign() == Sign::NoSign;
            if none(&b) || none(&(&a % &b)) {
                return None;
            }
            let (whole, by) = (Exact::whole(a.clone()), Exact::whole(b.clone()));
            Some(Uneven {
                whole: e,
                sides: (&**l, &**r),
                quotient: a / b,
                exact: Exact::combine(whole, BinaryOp::Div, by)?,
            })
        }),
        _ => None,
    }
}

impl Uneven<'_> {
    /// The exact number, when it has an end: `0.18`.
    fn number(&self) -> Option<String> {
        places_of(&self.exact).map(|n| shown(&self.exact, n))
    }

    /// `to(1) / 3`.
    fn converted(&self, to: &str) -> String {
        let (l, r) = self.sides;
        operation(&cast(l, to), BinaryOp::Div, r)
    }

    /// `price * 18 / 100`, with `factor` the `price` it is multiplied
    /// with, when `e`, all of the constant, is this division.
    fn multiplied(&self, e: &Expr, factor: Option<&str>) -> Option<String> {
        let alone = std::ptr::eq(self.whole, e);
        let x = factor.filter(|_| alone)?;
        Some(format!("{x} * {}", text(self.whole)))
    }
}

impl Checker<'_> {
    /// Constant `e` in a `Decimal`, where `factor` is what it is
    /// multiplied with, if it is.
    pub(crate) fn divided_in_decimal(&mut self, e: &Expr, factor: Option<&str>) {
        let Some(d) = uneven(e) else { return };
        let instead = match (d.number(), d.multiplied(e, factor)) {
            (Some(n), _) => format!("write the number you mean, `{n}`"),
            (None, Some(code)) => format!("multiply first, then divide: `{code}`"),
            (None, None) => format!("write `{}`", d.converted("Decimal")),
        };
        self.two_meanings(&d, "`Decimal`", &instead);
    }

    /// The message where `d`'s type holds a fraction, as `kind` does.
    fn two_meanings(&mut self, d: &Uneven, kind: &str, instead: &str) {
        let message = format!(
            "`{}` divides whole numbers, which gives `{}` where no {kind} is, so it could mean two numbers here: {instead} (spec 1.8)",
            text(d.whole),
            d.quotient
        );
        self.error(d.whole.span, Code::TypeMismatch, message);
    }

    /// Constant `e` as a `t`, in generic code.
    pub(crate) fn divided_in_generic(&mut self, e: &Expr, t: DefId, factor: Option<&str>) {
        let Some(d) = uneven(e) else { return };
        let name = self.def_name(t).to_string();
        if self.inf.numbers.get(&t) == Some(&true) {
            let instead = match d.number() {
                Some(n) => format!("write the number you mean, `{n}`"),
                None => format!("write `{}`", d.converted(&name)),
            };
            return self.two_meanings(&d, "float", &instead);
        }
        let instead = match d.multiplied(e, factor) {
            Some(code) => format!("multiply first, then divide: `{code}`"),
            None => format!(
                "write `{}`, which divides as a `{name}` does",
                d.converted(&name)
            ),
        };
        let exact = d
            .number()
            .unwrap_or_else(|| format!("{}…", shown(&d.exact, 3)));
        let message = format!(
            "`{}` is `{}` for an `Int` and `{exact}` for a `Decimal`, and a `{name}` may be either: {instead} (spec 1.8)",
            text(d.whole),
            d.quotient
        );
        self.error(d.whole.span, Code::TypeMismatch, message);
    }
}

#[cfg(test)]
mod tests {
    use super::uneven;
    use kavach_ast::{BinaryOp, Expr, ExprKind, Span};

    fn number(kind: ExprKind) -> Expr {
        Expr {
            kind,
            span: Span::new(0, 0),
        }
    }

    #[test]
    fn only_whole_numbers_that_leave_a_rest_are_uneven() {
        let int = |n| number(ExprKind::Int(n));
        let float = |t: &str| number(ExprKind::Float(t.into()));
        let cases = [
            (int(18), int(100), Some("0.18")),
            (int(7), int(2), Some("3.5")),
            (int(100), int(4), None),
            (float("18.0"), int(100), None),
            (int(18), float("100.0"), None),
            (int(1), int(0), None),
        ];
        for (l, r, want) in cases {
            let e = number(ExprKind::Binary(BinaryOp::Div, Box::new(l), Box::new(r)));
            let got = uneven(&e).and_then(|d| d.number());
            assert_eq!(got.as_deref(), want);
        }
    }
}
