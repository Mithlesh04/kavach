// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a message says to write when a `Decimal` with places of its own
//! meets one with others, or a number with more (spec 2.1): the work is
//! done in `Decimal`s, which keep every place, and rounded once, at the
//! end. Giving the other side the fewer places first would round a rate,
//! and change the amount.

use crate::checker::Checker;
use crate::number_advice::{cast, operation, text};
use crate::number_mismatch::Beside;
use crate::op_impls::a_shown;
use crate::ty::Prim;
use kavach_ast::*;

/// A value and its type.
type Side<'e> = (&'e Expr, Prim);

/// `l op r` in `Decimal`s, rounded to `places` at its end, if it has any.
fn worked((l, w): Side, op: BinaryOp, (r, g): Side, places: Option<Prim>) -> String {
    let exact = |x: &Expr, p: Prim| match p {
        Prim::Places(..) => cast(x, "Decimal"),
        _ => x.clone(),
    };
    let code = operation(&exact(l, w), op, &exact(r, g));
    match places {
        Some(p) => format!("{}({code})", p.name()),
        None => code,
    }
}

fn compares(op: BinaryOp) -> bool {
    use BinaryOp::*;
    matches!(op, Eq | NotEq | Lt | Le | Gt | Ge)
}

impl Checker<'_> {
    /// The message for `e`, a `g`, beside a `w`, two `Decimal` types.
    pub(crate) fn places_beside(
        &self,
        beside: Beside,
        e: &Expr,
        w: Prim,
        g: Prim,
    ) -> Option<String> {
        let (l, op, assigned) = match beside {
            Beside::Operator(l, op) | Beside::Link(l, op) => (l, op, false),
            Beside::Assigned(l, Some(op)) => (l, op, true),
            Beside::Assigned(_, None) => return None,
        };
        // What it is rounded to: the one type of the two that has places.
        // Of two, what is around them says which.
        let places = match (w, g) {
            (Prim::Places(..), Prim::Decimal) => Some(w),
            (Prim::Decimal, Prim::Places(..)) => Some(g),
            (Prim::Places(..), Prim::Places(..)) => None,
            _ => return None,
        };
        let found = format!(
            "`{}` is {}, and `{}` is {}",
            text(l),
            a_shown(w.name()),
            text(e),
            a_shown(g.name())
        );
        if compares(op) {
            let code = worked((l, w), op, (e, g), None);
            return Some(format!(
                "{found}: compare them as `Decimal`s, which keep every place: `{code}` (spec 2.1)"
            ));
        }
        // A `Decimal` keeps every place of what it is given.
        if assigned && w == Prim::Decimal {
            let given = text(&cast(e, "Decimal"));
            return Some(format!(
                "{found}: convert it, `{} {}= {given}` (spec 2.1)",
                text(l),
                op.as_str()
            ));
        }
        let why = "giving one the places of the other first would round it too early. Work it out in `Decimal`s";
        Some(match (assigned, places) {
            (true, _) => {
                let code = worked((l, w), op, (e, g), Some(w));
                let l = text(l);
                format!("{found}: {why}, then round once: `{l} = {code}` (spec 2.1)")
            }
            (false, Some(_)) => {
                let code = worked((l, w), op, (e, g), places);
                format!("{found}: {why}, then round once: `{code}` (spec 2.1)")
            }
            (false, None) => {
                let code = worked((l, w), op, (e, g), None);
                format!("{found}: {why}: `{code}` (spec 2.1)")
            }
        })
    }

    /// What to write for the number at `at`, written with `needs` places
    /// where a `Decimal` with fewer, `p`, goes.
    pub(crate) fn more_places(&self, at: Span, needs: u64, p: Prim) -> String {
        match self.sizes.made.operands.get(&at.start) {
            Some((op, l, r)) if !compares(*op) => {
                let side = |x: &Expr| match crate::written_numbers::one_number(x) {
                    true => Prim::Decimal,
                    false => p,
                };
                let code = worked((l, side(l)), *op, (r, side(r)), Some(p));
                format!(
                    "fewer would change the amount. Work it out in `Decimal`s, then round once: `{code}`"
                )
            }
            _ => format!(
                "a number is never rounded without a word, so use a type with {needs} places, or a plain `Decimal`"
            ),
        }
    }
}
