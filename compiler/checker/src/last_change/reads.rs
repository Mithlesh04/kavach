// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What an expression reads of one variable, or of `self`.

use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Expr, ExprKind};

/// The name of the variable that `e` is, `None` inside for `self`.
pub(super) fn variable(e: &Expr) -> Option<Option<&str>> {
    match &e.kind {
        ExprKind::Name(id) => Some(Some(&id.name)),
        ExprKind::SelfValue => Some(None),
        _ => None,
    }
}

/// The fields of variable `m`, or of `self` for `None`, that `e` reads, each as the names on the way
/// to it: `m.a.b` is `[a, b]`, and `m` alone is empty.
pub(super) fn paths(e: &Expr, m: Option<&str>, out: &mut Vec<Vec<String>>) {
    struct Find<'a>(Option<&'a str>, &'a mut Vec<Vec<String>>);
    impl VisitMut for Find<'_> {
        fn expr(&mut self, e: &mut Expr) {
            let (mut at, mut way) = (&*e, Vec::new());
            while let ExprKind::Field { base, name, .. } = &at.kind {
                way.insert(0, name.name.clone());
                at = base;
            }
            match variable(at) {
                Some(v) if v == self.0 => self.1.push(way),
                _ => walk_expr(self, e),
            }
        }
    }
    Find(m, out).expr(&mut e.clone());
}

/// Whether one of `es` reads a variable called `name`, or `self` for
/// `None`.
pub(super) fn reads(es: Vec<&Expr>, name: Option<&str>) -> bool {
    struct Find<'a>(Option<&'a str>, bool);
    impl VisitMut for Find<'_> {
        fn expr(&mut self, e: &mut Expr) {
            self.1 |= variable(e).is_some_and(|v| v == self.0);
            walk_expr(self, e);
        }
    }
    let mut find = Find(name, false);
    for e in es {
        find.expr(&mut e.clone());
    }
    find.1
}
