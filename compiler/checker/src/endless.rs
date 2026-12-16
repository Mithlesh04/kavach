// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range that never ends, `a..infinity` (spec 1.8): counted only by a
//! `for` on one core (4.4), or cut by a slice with an end, so no endless
//! list is ever built.

use crate::checker::Checker;
use crate::slicing::written_negative;
use crate::ty::{Prim, Ty};
use kavach_ast::{BinaryOp, Code, Expr, ExprKind, Span};

const INT: Ty = Ty::Prim(Prim::Int);

/// Where the `infinity` of `iter` is, when `iter` is `a..infinity`.
pub(crate) fn head(iter: &Expr) -> Option<u32> {
    match &iter.kind {
        ExprKind::Binary(BinaryOp::Range, _, end) if matches!(end.kind, ExprKind::Infinity) => {
            Some(end.span.start)
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// The end of `a..b`: a whole number of type `t`, as its start is.
    pub(crate) fn range_end(&mut self, b: &Expr, t: &Ty) {
        let end = self.value(b, Some(t));
        if self.is_float(&end) {
            let from = self.number_type(&end).unwrap_or(Prim::Float);
            let round = crate::number_advice::rounded(b, from, Prim::Int);
            let message = format!(
                "a range counts whole numbers, and its end here is a `{}`: {round} (spec 1.8)",
                self.show(&end)
            );
            self.error(b.span, Code::TypeMismatch, message);
        } else if !self.fits(&end, t, crate::fits::Flow::Value(b)) {
            self.mismatch(b, t, &end);
        }
    }

    /// `a..infinity` or `a..=infinity`: a range of `Int`s, allowed only as
    /// the head of a `for` that runs on one core.
    pub(crate) fn endless_range(&mut self, op: BinaryOp, l: &Expr, r: &Expr) -> Ty {
        self.check_expect(l, &INT);
        self.value(r, None);
        let span = Span {
            start: l.span.start,
            end: r.span.end,
        };
        if op == BinaryOp::RangeInclusive {
            self.error(
                span,
                Code::WrongPlace,
                "`..=infinity` has no last number to include: write `..infinity`, counted by a `for` (spec 1.8)",
            );
        } else if self.endless_head.take() != Some(r.span.start) {
            self.error(
                span,
                Code::WrongPlace,
                "a range that never ends is counted only by a `for` on one core, as in `for i in 0..infinity`, since anything else would make an endless list: give it an end, as in `0..n`, or number a list's items with `enumerate()` (spec 1.8)",
            );
        }
        Ty::Range(Box::new(INT))
    }

    /// `(a..infinity)[k:n:step]` (spec 1.8): the list of its numbers at
    /// positions `k` up to `n`, counted from the start. `None` when
    /// `base[index]` is not such a slice.
    pub(crate) fn endless_slice(&mut self, base: &Expr, index: &Expr) -> Option<Ty> {
        let at = head(base)?;
        let ExprKind::Part { start, end, step } = &index.kind else {
            return None;
        };
        self.endless_head = Some(at);
        self.value(base, None);
        self.part_types(index);
        if end.is_none() {
            self.error(
                index.span,
                Code::WrongPlace,
                "a slice of a range that never ends needs an end, as in `(1..infinity)[:n]`, since without one it would be an endless list (spec 1.8)",
            );
        }
        let ends = [start, end]
            .into_iter()
            .flatten()
            .filter(|x| matches!(x.kind, ExprKind::FromEnd(_)) || written_negative(x).is_some());
        let steps = step.iter().filter(|s| written_negative(s).is_some());
        for x in ends.chain(steps) {
            self.error(
                x.span,
                Code::WrongPlace,
                "a range that never ends has no end to count from: a slice of it counts from its start, with a step of 1 or more (spec 1.8)",
            );
        }
        Some(Ty::List(Box::new(INT)))
    }
}
