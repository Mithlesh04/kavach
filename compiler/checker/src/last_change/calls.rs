// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is added to a collection, when working it out calls something:
//! `c.items + [row(x)]`. The collection may still grow where it is when
//! nothing in that could change it first.

use super::reads::{reads, variable};
use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::{Expr, ExprKind, Stmt, StmtKind};

/// Whether working `x` out leaves variable `v` (`self` for `None`) as it
/// is: `x` assigns nothing, calls no method of `v` or of a part of it but
/// `len` and `is_empty`, and gives no function `v` or a part of it as it
/// stands, which an `inout` parameter could change.
pub(super) fn leaves_alone(x: &Expr, v: Option<&str>) -> bool {
    let mut look = Look { v, alone: true };
    look.expr(&mut x.clone());
    look.alone
}

struct Look<'a> {
    v: Option<&'a str>,
    alone: bool,
}

impl Look<'_> {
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
                    self.alone &= matches!(name.name.as_str(), "len" | "is_empty");
                }
                self.alone &= !args.iter().any(|a| self.part(&a.value));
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
