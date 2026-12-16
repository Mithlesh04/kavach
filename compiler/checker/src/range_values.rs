// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A value of a range type, `Int<range: 1..=5>`, given where a plain
//! `Int` is expected (spec 2.1, decision 0269): the same number, whose
//! promise is no longer kept. Only where the place itself is an `Int`:
//! operators, type parameters, lists of ranges and every other type
//! keep the two apart. The places are noted by span, as the interpreter
//! keeps a number's type in its value.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Expr;

impl Checker<'_> {
    /// Whether `e`, of type `actual`, is a range's value given where
    /// `want` is `Int` or `Int?` itself, as a declaration or the receiver says it
    /// (a type still being worked out is a variable, `worked_out`).
    pub(crate) fn range_given(&mut self, e: &Expr, actual: &Ty, want: &Ty) -> bool {
        let range = matches!(self.inf.resolve(actual), Ty::Prim(Prim::Ranged(..)));
        // An `Int?` is filled with an `Int` (spec 2.7).
        let want = match want {
            Ty::Optional(inner) => inner,
            t => t,
        };
        if !range || *want != Ty::Prim(Prim::Int) {
            return false;
        }
        self.sizes.widened.insert((e.span.start, e.span.end));
        true
    }

    /// The message for a range given to an `inout` `Int`: what comes back
    /// may be outside it, so a conversion on the way in is no help.
    pub(crate) fn range_back(&self, e: &Expr, want: &Ty, actual: &Ty) -> Option<String> {
        let (Ty::Prim(Prim::Int), Ty::Prim(p @ Prim::Ranged(..))) =
            (self.inf.resolve(want), self.inf.resolve(actual))
        else {
            return None;
        };
        let (name, range) = (crate::number_advice::text(e), p.name());
        Some(format!(
            "an `inout` `Int` comes back changed, and `{name}` is an `{range}`, which may not hold it: give a copy, `let n: Int = {name}`, and convert what comes back, `{name} = {range}(n)` (spec 2.1, 3.9)"
        ))
    }
}
