// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is added to a collection, when working it out calls something:
//! `c.items + [row(x)]`. The collection may still grow where it is when
//! nothing in that could change it first.

use super::in_place::Known;
use super::reads::{reads, variable};
use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::{Expr, ExprKind, Stmt, StmtKind};

/// Whether working `x` out leaves variable `v` (`self` for `None`) as it
/// is: `x` assigns nothing, and neither `v` nor a part of it is `inout` in a
/// call or has a built-in method called on it but `len` and `is_empty`.
pub(super) fn leaves_alone(x: &Expr, v: Option<&str>, known: &Known) -> bool {
    let mut look = Look {
        v,
        known,
        alone: true,
    };
    look.expr(&mut x.clone());
    look.alone
}

struct Look<'a> {
    v: Option<&'a str>,
    known: &'a Known<'a>,
    alone: bool,
}

impl Look<'_> {
    /// Whether a call changes `e`, which is `v` or a part of it.
    fn may_change(&self, e: &Expr) -> bool {
        let at = (e.span.start, e.span.end);
        self.known.inout_args.contains(&at) && self.part(e)
    }

    /// Whether `e` is `v`, or a field or an item in it.
    fn part(&self, e: &Expr) -> bool {
        let mut at = e;
        loop {
            at = match &at.kind {
                ExprKind::Field { base, .. }
                | ExprKind::TupleField { base, .. }
                | ExprKind::Index { base, .. } => base,
                _ => return variable(at).is_some_and(|v| v == self.v),
            };
        }
    }
}

impl VisitMut for Look<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Call { callee, args, .. } => {
                if let ExprKind::Field { base, name, .. } = &callee.kind
                    && self.part(base)
                {
                    let own = self.known.method_calls.contains_key(&name.span.start);
                    self.alone &= match own {
                        true => !self.may_change(base),
                        false => matches!(name.name.as_str(), "len" | "is_empty"),
                    };
                }
                self.alone &= !args.iter().any(|a| self.may_change(&a.value));
            }
            // Run later, or beside what runs now.
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Spawn(..) => {
                self.alone &= !reads(vec![e], self.v);
            }
            ExprKind::Return(_) | ExprKind::Break(_) | ExprKind::Continue(_) => self.alone = false,
            _ => {}
        }
        walk_expr(self, e);
    }

    fn stmt(&mut self, s: &mut Stmt) {
        self.alone &= matches!(s.kind, StmtKind::Let { .. } | StmtKind::Expr(_));
        walk_stmt(self, s);
    }
}
