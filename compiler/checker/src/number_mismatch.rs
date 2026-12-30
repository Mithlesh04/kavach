// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Messages for two number types that don't mix (spec 1.7, 2.1, decision
//! 0268): each names both types, says why in a few words, and what to
//! write. A `Decimal` beside a float is told to stay a `Decimal`: money
//! never turns into a float to make a program compile.

use crate::checker::Checker;
use crate::number_advice::*;
use crate::op_impls::a_shown;
use crate::ty::{Prim, Ty};
use kavach_ast::*;

/// A message about what a function gives: where, and the function.
pub(crate) type CallAdvice = (Span, kavach_resolver::DefId, String);

/// What a value meets, when it isn't simply given somewhere.
#[derive(Clone, Copy)]
pub(crate) enum Beside<'e> {
    /// The left side of an operator or a comparison.
    Operator(&'e Expr, BinaryOp),
    /// As `Operator`, for a later link of a chain: `3` in `x < 3 < y`.
    Link(&'e Expr, BinaryOp),
    /// What is assigned, with `=`, or with an operator as `+=`.
    Assigned(&'e Expr, Option<BinaryOp>),
}

/// A variable set to a written number with no type of its own:
/// `let total = 0`.
#[derive(Clone, Debug)]
pub(crate) struct Untyped {
    /// `let` or `const`.
    pub(crate) word: &'static str,
    /// The number as written, with its minus: `0`, `-0.5`.
    pub(crate) number: Expr,
}

impl Untyped {
    fn number_kind(&self) -> Kind {
        match crate::constants::const_int(&self.number) {
            Some(_) => Kind::Whole,
            None => Kind::Float,
        }
    }
}

/// What kind of number a type is, for why two don't mix.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Whole,
    Float,
    Decimal,
}

pub(crate) fn kind(p: Prim) -> Kind {
    match p {
        Prim::Float | Prim::Float32 => Kind::Float,
        p if p.is_decimal() => Kind::Decimal,
        _ => Kind::Whole,
    }
}

/// What to write when a whole number elsewhere settled a type here.
const WHOLE_SETTLED: &str =
    "a whole number written before it settled this type: write that one with a point, as `1.0`";

impl Checker<'_> {
    /// The message when `name` was set to a written number with no type,
    /// and `want` is a number type that number fits: the type is missing
    /// where the variable is declared (spec 1.7).
    fn untyped_name(&self, name: &Expr, want: &Ty, exact: bool) -> Option<String> {
        let ExprKind::Name(id) = &name.kind else {
            return None;
        };
        let def = self.res.uses.get(&id.span.start)?;
        let u = self.sizes.made.untyped.get(def)?;
        // `amount * rate`, `amount` a `T`: a written number may be one.
        if let Ty::Param(t) = self.inf.resolve(want)
            && self.number_param(want, matches!(u.number_kind(), Kind::Float))
        {
            let (word, name, t) = (u.word, &id.name, self.def_name(t));
            let (own, text) = (self.show(self.locals.get(def)?), written_number(&u.number)?);
            return Some(format!(
                "`{name}` is {}: `{word} {name} = {text}` has no type, so it keeps its number's own. Write the type there: `{word} {name}: {t} = {text}` (spec 1.7, 2.9)",
                a_shown(&own)
            ));
        }
        let p = self.number_type(want)?;
        // With a `Decimal` in the expression, the number is one too.
        let p = match p {
            p if exact && kind(p) == Kind::Float => Prim::Decimal,
            // A rate keeps its places: the amount it is used in is rounded.
            Prim::Places(..) if !number_fits(&u.number, p) => Prim::Decimal,
            p => p,
        };
        let own = self.show(self.locals.get(def)?);
        let text = written_number(&u.number)?;
        // A range is written where it is meant, not to make a sum compile.
        if own == p.name() || matches!(p, Prim::Ranged(..)) || !number_fits(&u.number, p) {
            return None;
        }
        let (word, name, p) = (u.word, &id.name, p.name());
        let missing = format!(
            "`{name}` is {}: `{word} {name} = {text}` has no type, so it keeps its number's own. Write the type there",
            a_shown(&own)
        );
        let line = |p: &str| format!("`{word} {name}: {p} = {text}`");
        // A whole count of cents is where a float does harm (decision
        // 0268), so the exact type comes first.
        Some(match own != "Float" && p.starts_with("Float") {
            true => format!(
                "{missing}: {} for money and other exact amounts, or {} where the nearest float will do (spec 1.7)",
                line("Decimal"),
                line(p)
            ),
            false => format!("{missing}: {} (spec 1.7)", line(p)),
        })
    }

    /// The number type `t` is, a literal's being its own.
    pub(crate) fn number_type(&self, t: &Ty) -> Option<Prim> {
        match self.defaulted(t) {
            Ty::Prim(p) if p.is_numeric() => Some(p),
            _ => None,
        }
    }

    /// The message for two different kinds of number (spec 2.1): `e`, of
    /// type `got`, where a `want` goes, or beside a value of type `want`.
    /// `None` when they aren't: two whole-number types, say. With `exact`,
    /// a `Decimal` is in the same expression, and the advice keeps to
    /// `Decimal`s: no message about money says to write a `Float`.
    pub(crate) fn numbers_apart(
        &self,
        beside: Option<Beside>,
        e: &Expr,
        want: &Ty,
        got: &Ty,
        exact: bool,
    ) -> Option<String> {
        let left = beside.map(|b| match b {
            Beside::Operator(l, _) | Beside::Link(l, _) | Beside::Assigned(l, _) => l,
        });
        let untyped = (self.untyped_name(e, want, exact))
            .or_else(|| left.and_then(|l| self.untyped_name(l, got, exact)));
        if untyped.is_some() {
            return untyped;
        }
        if let Some(message) = self.beside_param(beside, e, want, got) {
            return Some(message);
        }
        if let Some(Beside::Assigned(target, _)) = beside
            && let Some(message) = self.untyped_holder(target, e, want, got)
        {
            return Some(message);
        }
        // A `Float?` needs a `Float` to fill it.
        let filled = match self.inf.resolve(want) {
            Ty::Optional(inner) if left.is_none() => *inner,
            t => t,
        };
        let (w, g) = (self.number_type(&filled)?, self.number_type(got)?);
        if kind(w) == kind(g) {
            return (self.range_beside(beside?, e, w, g))
                .or_else(|| self.places_beside(beside?, e, w, g));
        }
        let what = |x: &Expr, p: Prim| match short(x) {
            Some(text) => format!("`{text}` is {}", a_shown(p.name())),
            None => format!("this is {}", a_shown(p.name())),
        };
        let found = match left {
            Some(l) => format!("{}, and {}", what(l, w), what(e, g)),
            None => format!("expected {}, and {}", a_shown(&self.show(want)), what(e, g)),
        };
        // The whole number that settled a type here, as the 1 of `[1, 2.5]`.
        let open =
            |t: &Ty| matches!(self.inf.resolve(t), Ty::Var(v) if self.inf.kind(v).is_whole());
        let op = match beside {
            Some(Beside::Operator(l, op) | Beside::Link(l, op)) => Some((l, op)),
            _ => None,
        };
        let Some((l, op)) = op else {
            // `half(3)`, whose 3 made the whole call an `Int`.
            let literal = matches!(e.kind, ExprKind::Binary(..) | ExprKind::Unary(..))
                || written_number(e).is_some();
            let settled = match (kind(w), kind(g)) {
                (Kind::Whole, Kind::Float) => open(want),
                (Kind::Float, Kind::Whole) => open(got) && !literal,
                _ => false,
            };
            let advice = match settled {
                true => WHOLE_SETTLED.to_string(),
                false => match self.divided_name(e, w.name()) {
                    Some(advice) if kind(g) == Kind::Whole => advice,
                    _ => self.given(e, w, g),
                },
            };
            return Some(format!("{found}: {advice} (spec 2.1)"));
        };
        let advice = match (kind(w), kind(g)) {
            (Kind::Float, Kind::Decimal) => keep_decimal(l),
            (Kind::Decimal, Kind::Float) => keep_decimal(e),
            // The whole number is the side to convert, whichever it is.
            (Kind::Whole, _)
                if open(want)
                    && written_number(l).is_none()
                    && !matches!(l.kind, ExprKind::Binary(..)) =>
            {
                WHOLE_SETTLED.to_string()
            }
            (Kind::Whole, _) => self.whole_operand(l, (g, e, op), exact, |x| operation(x, op, e)),
            (_, Kind::Whole) => self.whole_operand(e, (w, l, op), exact, |x| operation(l, op, x)),
            _ => return None,
        };
        Some(format!("{found}: {advice} (spec 2.1)"))
    }
}

impl Checker<'_> {
    /// What to write for `x`, a whole number beside `other`, of type `p`.
    fn whole_operand(
        &self,
        x: &Expr,
        (p, other, op): (Prim, &Expr, BinaryOp),
        exact: bool,
        put: impl Fn(&Expr) -> String,
    ) -> String {
        let p = match exact && kind(p) == Kind::Float {
            // `count * 0.2`: a written number is a `Decimal` beside one.
            true if written_number(other).is_some() => Prim::Decimal,
            true => {
                let keep = keep_decimal(other);
                return format!("there is a `Decimal` in this expression, and {keep}");
            }
            false => p,
        };
        if let Some(before) = self.divided_name(x, p.name()) {
            return before;
        }
        // `cents * 0.29`: a `Decimal` has no `**` (spec 1.8).
        if kind(p) == Kind::Float && written_number(other).is_some() && op != BinaryOp::Pow {
            return whole_or_exact(x, p.name(), put);
        }
        self.whole_as(x, p.name(), put)
    }

    /// `amount * rate`, `amount` a `T` and `rate` a whole number, either way
    /// round: `T(rate)` (spec 2.9).
    fn beside_param(
        &self,
        beside: Option<Beside>,
        e: &Expr,
        want: &Ty,
        got: &Ty,
    ) -> Option<String> {
        let whole = |t: &Ty| self.number_type(t).filter(|p| kind(*p) == Kind::Whole);
        let param = |t: &Ty| match self.inf.resolve(t) {
            Ty::Param(d) if self.number_param(t, false) => Some(self.def_name(d).to_string()),
            _ => None,
        };
        let (l, op) = match beside? {
            Beside::Operator(l, op) | Beside::Link(l, op) => (l, op),
            Beside::Assigned(..) => return None,
        };
        let (t, n, advice) = match (param(want), whole(got), whole(want), param(got)) {
            (Some(t), Some(n), ..) => {
                let advice = self.divided_name(e, &t);
                let advice =
                    advice.unwrap_or_else(|| self.whole_as(e, &t, |x| operation(l, op, x)));
                (t, n, advice)
            }
            (_, _, Some(n), Some(t)) => {
                let advice = self.divided_name(l, &t);
                let advice =
                    advice.unwrap_or_else(|| self.whole_as(l, &t, |x| operation(x, op, e)));
                (t, n, advice)
            }
            _ => return None,
        };
        let (a, b) = match param(want).is_some() {
            true => (format!("a `{t}`"), a_shown(n.name())),
            false => (a_shown(n.name()), format!("a `{t}`")),
        };
        Some(format!(
            "`{}` is {a}, and `{}` is {b}: {advice} (spec 2.1, 2.9)",
            text(l),
            text(e)
        ))
    }

    /// The message when `e` is given to a method of the whole number `base`
    /// written before it: `2.max(x)` of a float `x` is about the 2.
    pub(crate) fn pointed_base(
        &self,
        base: &Option<(String, String)>,
        e: &Expr,
        want: &Ty,
        got: &Ty,
    ) -> Option<String> {
        let (number, method) = base.as_ref()?;
        let (w, g) = (self.number_type(want)?, self.number_type(got)?);
        if w != Prim::Int || kind(g) == Kind::Whole {
            return None;
        }
        let x = text(e);
        let new = match kind(g) {
            Kind::Float => format!("{number}.0.{method}({x})"),
            _ => format!("Decimal({number}).{method}({x})"),
        };
        Some(format!(
            "`{number}` is an `Int`, so its `{method}` takes an `Int`, and `{x}` is {}: write the number as one too, `{new}` (spec 2.1)",
            a_shown(g.name())
        ))
    }
}

impl Checker<'_> {
    /// `stars + count`, a range beside a plain `Int`: the result would be
    /// checked against the range, or lose it, so one side says which.
    fn range_beside(&self, beside: Beside, e: &Expr, w: Prim, g: Prim) -> Option<String> {
        let (Beside::Operator(l, op) | Beside::Link(l, op)) = beside else {
            return None;
        };
        let (range, left) = match (w, g) {
            (Prim::Ranged(..), Prim::Int) => (l, true),
            (Prim::Int, Prim::Ranged(..)) => (e, false),
            _ => return None,
        };
        let put = |x: &Expr| match left {
            true => operation(x, op, e),
            false => operation(l, op, x),
        };
        let found = format!(
            "`{}` is {}, and `{}` is {}: both sides have one type, as a range checks its results",
            text(l),
            a_shown(w.name()),
            text(e),
            a_shown(g.name())
        );
        let lost = "whole numbers divide to a whole number, so its fraction";
        if let Some(from) = self.divided_origin(range) {
            return Some(format!(
                "{found}. `{}` comes from `{}`, and {lost} was lost there: multiply first, then divide (spec 2.1)",
                text(range),
                text(division(&from.value).unwrap_or(&from.value))
            ));
        }
        // `cents * (off / 100)`: converting what it gives comes too late.
        if let ExprKind::Binary(BinaryOp::Div, n, by) = &range.kind {
            let over = |n: Expr| Expr {
                kind: ExprKind::Binary(BinaryOp::Div, Box::new(n), by.clone()),
                span: range.span,
            };
            let n = cast(n, "Int");
            if op != BinaryOp::Mul {
                let code = put(&over(n));
                return Some(format!(
                    "{found}, and {lost} is gone. Convert the number that is divided: `{code}` (spec 2.1)"
                ));
            }
            let product = |l: &Expr, r: &Expr| Expr {
                kind: ExprKind::Binary(op, Box::new(l.clone()), Box::new(r.clone())),
                span: range.span,
            };
            let first = if left { product(&n, e) } else { product(l, &n) };
            return Some(format!(
                "{found}, and {lost} would be gone before the multiplication. Multiply first, then divide: `{}` (spec 2.1)",
                text(&over(first))
            ));
        }
        if let Some(d) = division(range) {
            return Some(format!(
                "{found}, and {lost} is lost in `{}`: convert the numbers with `Int(…)`, and divide last (spec 2.1)",
                text(d)
            ));
        }
        let code = put(&cast(range, "Int"));
        Some(format!("{found}. Convert the range: `{code}` (spec 2.1)"))
    }

    /// `number_advice::whole_as`, with whether `x` is known to come from no
    /// division.
    fn whole_as(&self, x: &Expr, other: &str, put: impl Fn(&Expr) -> String) -> String {
        whole_as(x, other, self.undivided(x), put)
    }

    /// What to write when `e`, a `got`, is given where a `want` goes.
    fn given(&self, e: &Expr, want: Prim, got: Prim) -> String {
        match (kind(want), kind(got)) {
            (Kind::Decimal, Kind::Float) => keep_decimal(e),
            (Kind::Float, Kind::Decimal) => {
                format!("{INEXACT}. Take a `Decimal` there instead")
            }
            (Kind::Whole, _) => rounded(e, got, want),
            _ => self.whole_as(e, want.name(), text),
        }
    }
}

/// Whether the written number `e` may be a `p`.
fn number_fits(e: &Expr, p: Prim) -> bool {
    let float = matches!(p, Prim::Float | Prim::Float32);
    match crate::constants::const_int(e) {
        Some(v) if float => crate::written_whole::holds(p, &v),
        Some(v) if p.is_int() => crate::constants::fits(&v, p),
        _ if matches!(p, Prim::Places(..)) => fits_places(e, p),
        Some(_) => p.is_decimal() || p == Prim::BigInt,
        None => p.is_decimal() || float,
    }
}

/// Whether the written number `e` has no more digits than `p` holds.
pub(crate) fn fits_places(e: &Expr, p: Prim) -> bool {
    let Prim::Places(digits, places) = p else {
        return false;
    };
    let digits = u64::from(digits - places);
    (written_number(e))
        .and_then(|n| crate::decimal_places::written_digits(n.trim_start_matches('-')))
        .is_some_and(|(before, after)| before <= digits && after <= u64::from(places))
}
