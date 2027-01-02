// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `s = match s { … }`: a variable made again from its own parts. The
//! variable lets go of its value for the `match`, and the `match` lets go
//! of it once an arm has its names, so `Circle(points) =>
//! Circle(points: points + [p])` grows `points` where it is (spec 6.1).
//! Both engines read this one answer.

use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::{Expr, ExprKind, Ident, Stmt, StmtKind};

/// Whether `v = value` is a `match` on `v` whose arms never read `v`, and
/// always come to their end or panic: nobody can then see `v` without its
/// value.
pub fn rebuilds_itself(v: &Ident, value: &Expr) -> bool {
    let ExprKind::Match { scrutinee, .. } = &value.kind else {
        return false;
    };
    matches!(&scrutinee.kind, ExprKind::Name(id) if id.name == v.name) && read_to_its_end(v, value)
}

/// Where `v` is read in `v = f(…, v, …)` or `v = v.f(…)`, when it is given
/// whole to a function or is what a method is called on, and nothing else there reads it or leaves:
/// the variable may let go of its value for the call, so a function that
/// ends with a change to it makes that in place (`last_change`).
pub fn given_once(v: &Ident, value: &Expr) -> Option<u32> {
    let value = tried_call(value).unwrap_or(value);
    let ExprKind::Call { callee, args, .. } = &value.kind else {
        return None;
    };
    if !read_to_its_end(v, value) {
        return None;
    }
    if let ExprKind::Field { base, .. } = &callee.kind {
        return match &base.kind {
            ExprKind::Name(id) if id.name == v.name => Some(id.span.start),
            _ => None,
        };
    }
    args.iter().find_map(|a| match &a.value.kind {
        ExprKind::Name(id) if id.name == v.name => Some(id.span.start),
        _ => None,
    })
}

/// The call of `try call`. When it fails the function ends, and its own
/// variables with it, so one may let go of its value for that call too;
/// an `inout` parameter may not, as its value goes back.
pub fn tried_call(value: &Expr) -> Option<&Expr> {
    match &value.kind {
        ExprKind::Try {
            expr,
            context: None,
        } => Some(expr),
        _ => None,
    }
}

/// Whether `value` reads `v` just once, and always comes to its end or
/// panics.
fn read_to_its_end(v: &Ident, value: &Expr) -> bool {
    struct Look<'a> {
        name: &'a str,
        reads: usize,
        leaves: bool,
    }
    impl VisitMut for Look<'_> {
        fn expr(&mut self, e: &mut Expr) {
            match &e.kind {
                ExprKind::Name(id) if id.name == self.name => self.reads += 1,
                ExprKind::Return(_)
                | ExprKind::Break(_)
                | ExprKind::Continue(_)
                | ExprKind::Try { .. }
                | ExprKind::Fail(_)
                | ExprKind::Spawn(..)
                | ExprKind::Select(_) => self.leaves = true,
                _ => {}
            }
            walk_expr(self, e);
        }
    }
    let mut look = Look {
        name: &v.name,
        reads: 0,
        leaves: false,
    };
    look.expr(&mut value.clone());
    look.reads == 1 && !look.leaves
}

/// Where each name that `body` reads just once is read, by its start,
/// when nothing in `body` runs twice or later: such a read may take the
/// value of a name that ends with `body`.
pub fn read_once(body: &Expr) -> Vec<(String, u32)> {
    #[derive(Default)]
    struct Look {
        reads: Vec<(String, u32)>,
        again: bool,
    }
    impl VisitMut for Look {
        fn expr(&mut self, e: &mut Expr) {
            match &e.kind {
                ExprKind::Name(id) => self.reads.push((id.name.clone(), id.span.start)),
                ExprKind::Lambda { .. }
                | ExprKind::DotLambda(_)
                | ExprKind::ItemsFor { .. }
                | ExprKind::Spawn(..) => self.again = true,
                _ => {}
            }
            walk_expr(self, e);
        }

        fn stmt(&mut self, s: &mut Stmt) {
            self.again |= matches!(s.kind, StmtKind::For { .. } | StmtKind::While { .. });
            walk_stmt(self, s);
        }
    }
    let mut look = Look::default();
    look.expr(&mut body.clone());
    if look.again {
        return Vec::new();
    }
    let all = look.reads;
    let once = |name: &str| all.iter().filter(|(n, _)| n == name).count() == 1;
    all.iter().filter(|(n, _)| once(n)).cloned().collect()
}
