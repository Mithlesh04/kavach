// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chained comparisons (spec 1.8, decision 0040): `a < b <= c` compares
//! each pair of neighbours, so every operand has the type of the first.

use crate::checker::Checker;
use crate::number_mismatch::Beside;
use crate::ty::{Prim, Ty};
use kavach_ast::*;

impl Checker<'_> {
    pub(crate) fn chain(&mut self, first: &Expr, links: &[(BinaryOp, Expr)]) -> Ty {
        let bool = Ty::Prim(Prim::Bool);
        let mut t = self.plain_value(first);
        let mut left = first;
        for (i, (op, x)) in links.iter().enumerate() {
            let orders = !matches!(op, BinaryOp::Eq | BinaryOp::NotEq);
            let own = match orders {
                true => self.user_binary(*op, left, x, &t),
                false => None,
            };
            match own {
                Some(Ty::Error) => return bool,
                // `a < b` calls `a`'s method, as it does alone (2.16).
                Some(given) => {
                    if self.inf.resolve(&given) != bool {
                        let (o, given) =
                            (op.as_str(), crate::op_impls::a_shown(&self.show(&given)));
                        self.error(left.span, Code::Operators, format!("`{o}` gives {given} here, not a `Bool`, so it can't be in a chain: compare each pair on its own (spec 1.8)"));
                        return bool;
                    }
                    // With `Compare<Other, Bool>`, `x` has a type of its own.
                    let at = |(s, _): &&(Span, Ty)| *s == x.span;
                    if let Some((_, own)) = self.expr_types.iter().rev().find(at) {
                        t = own.clone();
                    }
                }
                None => {
                    let beside = match i {
                        0 => Beside::Operator(left, *op),
                        _ => Beside::Link(left, *op),
                    };
                    t = self.read_beside(beside, left, x, &t);
                    self.check_compare(*op, left, x, &t);
                    if orders {
                        self.require_order(&t, left.span, &format!("`{}`", op.as_str()));
                    }
                }
            }
            left = x;
        }
        bool
    }
}
