// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the branches of an `if`, `if let` or `match` whose value is used
//! give together (spec 4.1, 2.7): an `if` needs its `else`, and `none` in
//! one branch makes the value optional. Each branch's block ends with its
//! value or leaves, so no path comes to the end without one.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_stmt};
use kavach_ast::*;

impl Checker<'_> {
    /// An `if` or `if let` whose value must be a `t` needs an `else`:
    /// without one it has no value when its test fails (spec 4.1).
    pub(crate) fn check_else(&mut self, e: &Expr, t: &Ty) {
        let no_else = matches!(
            &e.kind,
            ExprKind::If {
                otherwise: None,
                ..
            } | ExprKind::IfLet {
                otherwise: None,
                ..
            }
        );
        if no_else && self.value_wanted(t) {
            let want = self.show(t);
            self.error(
                e.span,
                Code::TypeMismatch,
                format!("this `if` has no `else`, so it has no `{want}` when its test fails: add an `else`"),
            );
        }
    }

    /// Whether a branch that gives nothing is wrong where a `t` is
    /// wanted. A type nothing has said anything about yet is `()` then,
    /// so a value given there later is an error.
    fn value_wanted(&mut self, t: &Ty) -> bool {
        match self.inf.shallow(t) {
            Ty::Unit | Ty::Error | Ty::Never => false,
            Ty::Var(v) if self.inf.kind(v) == crate::infer::VarKind::Any => {
                self.inf.unify(t, &Ty::Unit);
                false
            }
            _ => true,
        }
    }

    /// The first `{ … }` of `e`, an `if` or `if let` whose value must be a
    /// `t` and whose branches gave `types`: one that ends with a `const`,
    /// an assignment or a loop that can end has no value (spec 4.1). The
    /// other branches are expressions, checked as any is.
    pub(crate) fn check_branch_end(&mut self, e: &Expr, types: &[Ty], t: &Ty) {
        let (ExprKind::If { then: b, .. } | ExprKind::IfLet { then: b, .. }) = &e.kind else {
            return;
        };
        // An expression on the last line has its own message.
        if matches!(b.stmts.last().map(|s| &s.kind), Some(StmtKind::Expr(_)))
            || !matches!(types.first(), Some(Ty::Unit))
            || !self.value_wanted(t)
        {
            return;
        }
        let want = crate::op_impls::a_shown(&self.show(t));
        self.error(
            b.stmts.last().map_or(b.span, |s| s.span),
            Code::NoValue,
            format!("this branch ends here without {want}: end it with a value, or leave with `return` or `fail` (spec 4.1)"),
        );
    }

    /// In a `match` whose value is used and whose arms gave `types`, an
    /// arm that ends with an assignment gives no value (spec 4.3). Told at
    /// the arm when another gives one, as where the value's type is known.
    pub(crate) fn check_arm_ends(&mut self, arms: &[MatchArm], types: &mut [Ty]) {
        let given = types.iter().find(|t| match self.inf.shallow(t) {
            Ty::Unit | Ty::Never | Ty::Error => false,
            Ty::Var(v) => self.inf.kind(v) != crate::infer::VarKind::Any,
            _ => true,
        });
        let Some(given) = given.cloned() else {
            return;
        };
        for (arm, t) in arms.iter().zip(types) {
            let ExprKind::Block(b) = &arm.body.kind else {
                continue;
            };
            let last = b.stmts.last().map(|s| &s.kind);
            if matches!(last, Some(StmtKind::Assign { .. }))
                && matches!(self.inf.shallow(t), Ty::Unit)
            {
                self.mismatch(&arm.body, &given, &Ty::Unit);
                *t = Ty::Never;
            }
        }
    }

    /// `result` made optional, when branch type `t` is `none`'s; `None`
    /// when not.
    pub(crate) fn with_none(&mut self, result: &Ty, t: &Ty) -> Option<Ty> {
        let none = matches!(self.inf.shallow(t), Ty::Optional(inner)
            if matches!(self.inf.shallow(&inner), Ty::Var(_)));
        let plain = !matches!(self.inf.shallow(result), Ty::Optional(_));
        if !(none && plain) {
            return None;
        }
        let lifted = Ty::Optional(Box::new(self.inf.resolve(result)));
        self.fits(t, &lifted, crate::fits::Flow::Typed)
            .then_some(lifted)
    }
}

/// The type of a block whose last line is `s`, which is no value: `Never`
/// when the code after it can't be reached.
pub(crate) fn end_of(s: &Stmt) -> Ty {
    match never_ends(s) {
        true => Ty::Never,
        false => Ty::Unit,
    }
}

/// Whether statement `s` never comes to its end: `while true` or `for i
/// in a..infinity` with no `break` out of it (spec 4.4, 4.5).
fn never_ends(s: &Stmt) -> bool {
    let (label, body) = match &s.kind {
        StmtKind::While { label, cond, body } if matches!(cond.kind, ExprKind::Bool(true)) => {
            (label, body)
        }
        StmtKind::For {
            label, iter, body, ..
        } if crate::endless::head(iter).is_some() => (label, body),
        _ => return false,
    };
    let mut breaks = Breaks {
        label: label.as_ref().map(|l| l.name.as_str()),
        inside: 0,
        found: false,
    };
    walk_block(&mut breaks, &mut body.clone());
    !breaks.found
}

/// Looks for a `break` out of one loop, in its body.
struct Breaks<'l> {
    label: Option<&'l str>,
    /// How many loops inside that one the code being read is in.
    inside: u32,
    found: bool,
}

impl VisitMut for Breaks<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        // A loop's own test, range or list isn't inside it (spec 4.6): a
        // `break` there leaves the loop around it.
        let (head, body) = match &mut s.kind {
            StmtKind::While { cond, body, .. } => (cond, body),
            StmtKind::For {
                place, iter, body, ..
            } => {
                if let Some(n) = place.as_mut().and_then(|p| p.count.as_mut()) {
                    self.expr(n);
                }
                (iter, body)
            }
            _ => return walk_stmt(self, s),
        };
        self.expr(head);
        self.inside += 1;
        walk_block(self, body);
        self.inside -= 1;
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Break(None) => self.found |= self.inside == 0,
            ExprKind::Break(Some(l)) => self.found |= self.label == Some(l.name.as_str()),
            // A `break` in a function of its own can't reach this loop.
            ExprKind::Lambda { .. } => return,
            _ => {}
        }
        walk_expr(self, e);
    }
}
