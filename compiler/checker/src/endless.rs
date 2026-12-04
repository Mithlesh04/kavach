// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range that never ends, `a..infinity` (spec 1.8): counted only by a
//! `for` on one core (4.4), so no endless list is ever built.

use crate::checker::Checker;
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
}
