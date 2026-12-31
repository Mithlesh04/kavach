// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The code around a crash, for the fixes Kavach can write (spec 11.10):
//! the expression that panicked, the statement it is in, and the names
//! an expression reads.

use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_stmt};
use kavach_ast::{AssignOp, Expr, ExprKind, FnDecl, Span, Stmt, StmtKind};

/// The place a panic points at.
pub(super) struct Spot {
    /// The expression that panicked, or the assignment: its place, its
    /// operator and its value.
    pub(super) expr: Option<Expr>,
    pub(super) assign: Option<(Expr, AssignOp, Expr)>,
    /// The innermost statement around it.
    pub(super) stmt: Span,
    /// Whether a `return` there would leave a lambda, not the function.
    pub(super) in_lambda: bool,
}

/// The expression or assignment of `f` that is at `at`.
pub(super) fn spot(f: &FnDecl, at: Span) -> Option<Spot> {
    let mut finder = Finder {
        at,
        stmt: None,
        in_lambda: false,
        found: None,
    };
    walk_block(&mut finder, &mut f.body.clone()?);
    finder.found
}

struct Finder {
    at: Span,
    stmt: Option<Span>,
    in_lambda: bool,
    found: Option<Spot>,
}

impl Finder {
    fn find(&mut self, expr: Option<&Expr>, assign: Option<(Expr, AssignOp, Expr)>) {
        if let (None, Some(stmt)) = (&self.found, self.stmt) {
            self.found = Some(Spot {
                expr: expr.cloned(),
                assign,
                stmt,
                in_lambda: self.in_lambda,
            });
        }
    }
}

impl VisitMut for Finder {
    fn stmt(&mut self, s: &mut Stmt) {
        let outer = self.stmt.replace(s.span);
        if let StmtKind::Assign { target, op, value } = &s.kind
            && s.span == self.at
        {
            self.find(None, Some((target.clone(), *op, value.clone())));
        }
        walk_stmt(self, s);
        self.stmt = outer;
    }

    fn expr(&mut self, e: &mut Expr) {
        let lambda = matches!(e.kind, ExprKind::Lambda { .. } | ExprKind::DotLambda(_));
        if e.span == self.at && !lambda {
            self.find(Some(e), None);
        }
        let outer = self.in_lambda;
        self.in_lambda |= lambda;
        walk_expr(self, e);
        self.in_lambda = outer;
    }
}

/// Each name `e` reads and where, `self` too.
pub(super) fn names(e: &Expr) -> Vec<(Span, String)> {
    let mut found = Names(Vec::new());
    found.expr(&mut e.clone());
    found.0
}

struct Names(Vec<(Span, String)>);

impl VisitMut for Names {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Name(n) => self.0.push((n.span, n.name.clone())),
            ExprKind::SelfValue => self.0.push((e.span, "self".to_string())),
            _ => {}
        }
        walk_expr(self, e);
    }
}

/// Whether working `e` out once more, somewhere else, does nothing and
/// gives the same: plain values and arithmetic, and the methods that only
/// look at a value.
pub(super) fn is_quiet(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Name(_)
        | ExprKind::SelfValue
        | ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::None => true,
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => is_quiet(base),
        ExprKind::Unary(_, x) => is_quiet(x),
        ExprKind::Binary(_, l, r) => is_quiet(l) && is_quiet(r),
        ExprKind::List(items) | ExprKind::Tuple(items) => items.iter().all(is_quiet),
        ExprKind::Call { callee, args, .. } => match &callee.kind {
            ExprKind::Field { base, name, .. } => {
                ["len", "is_empty", "abs", "sum", "count"].contains(&name.name.as_str())
                    && args.is_empty()
                    && is_quiet(base)
            }
            _ => false,
        },
        _ => false,
    }
}
