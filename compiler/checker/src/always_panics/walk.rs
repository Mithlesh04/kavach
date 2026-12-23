// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The walk over a program's code that finds what always panics: what is
//! known at each place, and the checks of each expression. What may not
//! run is walked knowing nothing of what its test asks about.

use super::lets::{MayNotRun, named_in};
use super::rounds::leaves;
use super::{Holds, Known};
use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::*;
use kavach_resolver::DefId;

impl VisitMut for Known<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        let mut loop_var = None;
        let mut ranges_outside = None;
        // A `while`'s first test always runs, with what is known before it.
        let (mut tested, mut hidden) = (None, None);
        if let StmtKind::While { cond, .. } = &mut s.kind {
            self.expr(cond);
        }
        let frozen = match &s.kind {
            StmtKind::For {
                pattern,
                iter,
                body,
                ..
            } => {
                match self.known_rounds(pattern, iter, body) {
                    Some(rounds) => {
                        self.accumulators(&rounds, body);
                        loop_var = rounds.var.map(|d| (d, (rounds.first, rounds.last)));
                    }
                    None => ranges_outside = Some(std::mem::take(&mut self.ranges)),
                }
                Some(self.enter(MayNotRun::Stmt(s), None))
            }
            StmtKind::While { cond, .. } => {
                ranges_outside = Some(std::mem::take(&mut self.ranges));
                let test = cond.clone();
                let frozen = self.enter(MayNotRun::Stmt(s), Some(&test));
                hidden = Some(self.hide(&test));
                tested = Some(test);
                Some(frozen)
            }
            _ => None,
        };
        let var = loop_var.map(|(d, r)| {
            self.ranges.insert(d, r);
            d
        });
        if let StmtKind::While { cond, .. } = &mut s.kind {
            cond.kind = ExprKind::None;
        }
        walk_stmt(self, s);
        if let (StmtKind::While { cond, .. }, Some(test)) = (&mut s.kind, tested) {
            *cond = test;
        }
        self.consts.extend(hidden.into_iter().flatten());
        if let Some(d) = var {
            self.ranges.remove(&d);
        }
        if let Some(ranges) = ranges_outside {
            self.ranges = ranges;
        }
        if let Some(frozen) = frozen {
            self.frozen = frozen;
        }
        match &s.kind {
            StmtKind::Let {
                mutable,
                pattern,
                value,
                ..
            } => {
                let PatternKind::Binding(id) = &pattern.kind else {
                    return;
                };
                let known = self.holds(value);
                let def = self.checker.decl.get(&id.span.start).copied();
                if let Some(d) = def {
                    self.rate_named(id, d, value, *mutable);
                }
                if *mutable {
                    if let (Some(v), Some(d)) = (known, def)
                        && !self.frozen.contains(&d)
                    {
                        self.lets.insert(d, v);
                    }
                    return;
                }
                if let (Some(v), Some(d)) = (known, def) {
                    self.consts.insert(d, v);
                }
            }
            StmtKind::Assign { target, op, value } => {
                if op.binary() == Some(BinaryOp::Mul) {
                    self.rounded_rate_assigned(target, value);
                }
                if matches!(op, AssignOp::Div | AssignOp::Rem) {
                    self.zero_assigned(s, target, value);
                }
                self.assign(s, target, *op, value);
            }
            _ => {}
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        // A test always runs, with what is known before it.
        let mut test = test_of(e).map(|t| t.clone());
        if let Some(t) = &mut test {
            self.expr(t);
        }
        let joins = matches!(e.kind, ExprKind::Binary(..));
        let frozen = may_not_run(e).then(|| {
            let forgets = test.as_ref().filter(|_| !joins);
            self.enter(MayNotRun::Expr(e), forgets)
        });
        // What it asks about isn't known in the code it guards.
        let hidden = test.as_ref().map(|t| self.hide(t));
        let asked = test.as_ref().filter(|_| joins).map(|t| {
            let named = named_in(self, t).into_iter();
            let held = named.filter_map(|d| Some((d, self.lets.remove(&d)?)));
            held.collect::<Vec<_>>()
        });
        if let Some(t) = test_of(e) {
            t.kind = ExprKind::None;
        }
        // A lambda or a task runs later, if at all, with its own copy.
        let later = matches!(
            e.kind,
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Spawn(..)
        );
        let lets_outside = later.then(|| std::mem::take(&mut self.lets));
        // What may not run isn't checked for a loop's every round.
        let ranges_outside = (later || frozen.is_some()).then(|| std::mem::take(&mut self.ranges));
        // Unsafe code can reach a variable through a pointer.
        if matches!(e.kind, ExprKind::Unsafe(_)) {
            self.lets.clear();
        }
        walk_expr(self, e);
        if let (Some(slot), Some(t)) = (test_of(e), test) {
            *slot = t;
        }
        self.lets.extend(asked.into_iter().flatten());
        match leaves(e) {
            // `if n == 0 { return }`: after it, `n` isn't 0.
            true if !joins => self.hidden.extend(hidden.into_iter().flatten()),
            _ => self.consts.extend(hidden.into_iter().flatten()),
        }
        if let Some(lets) = lets_outside {
            self.lets = lets;
        }
        if let Some(ranges) = ranges_outside {
            self.ranges = ranges;
        }
        if let Some(frozen) = frozen {
            self.frozen = frozen;
        }
        match &e.kind {
            ExprKind::Binary(op, l, r) => {
                self.each_round(|k| k.binary(e, *op, l, r));
                if *op == BinaryOp::Mul {
                    self.rounded_rate(l, r);
                }
                self.std_operator(e, *op, l, r);
            }
            ExprKind::Call { callee, args, .. } => {
                let before = self.errors.len();
                self.each_round(|k| k.call(e, callee, args));
                self.each_round(|k| k.builtin_require(e, callee, args));
                self.each_round(|k| k.conversion(e, callee, args));
                self.each_round(|k| k.int_method(e, callee, args));
                self.each_round(|k| k.list_method(e, callee, args));
                self.clamp(e, callee, args);
                self.converted_division(e, callee, args);
                if let (ExprKind::Field { base, name, .. }, [by]) = (&callee.kind, &args[..])
                    && name.name == "mul"
                {
                    self.rounded_rate(base, &by.value);
                }
                if self.errors.len() == before && self.ranges.is_empty() {
                    self.std_call(e, callee, args);
                }
                self.unwrap(e, callee, args);
                self.record_made(e, callee, args);
                self.after_call(callee, args);
            }
            ExprKind::With { base, fields } => self.record_changed(e.span, base, fields),
            ExprKind::Index { base, index } => self.each_round(|k| k.index(e, base, index)),
            ExprKind::Unary(UnaryOp::Neg, x) => self.each_round(|k| k.negate(e, x)),
            ExprKind::Field {
                base,
                name,
                optional: false,
            } => self.each_round(|k| k.unit(e, base, name)),
            _ => {}
        }
        self.text_given(e);
    }
}

impl Known<'_, '_> {
    /// The `const`s `test` names, known no more where it decides what
    /// runs: `if n != 0 { 10 / n }` with a `const n = 0` never divides.
    fn hide(&mut self, test: &Expr) -> Vec<(DefId, Holds)> {
        let named = named_in(self, test).into_iter();
        (named.filter_map(|d| Some((d, self.consts.remove(&d)?)))).collect()
    }
}

/// The part of `e` that always runs first and decides whether the rest
/// does.
fn test_of(e: &mut Expr) -> Option<&mut Expr> {
    match &mut e.kind {
        ExprKind::If { cond: test, .. }
        | ExprKind::IfLet { value: test, .. }
        | ExprKind::Match {
            scrutinee: test, ..
        }
        | ExprKind::Binary(BinaryOp::And | BinaryOp::Or | BinaryOp::Default, test, _) => Some(test),
        _ => None,
    }
}

/// Whether a part of `e` may not run, or may run many times.
fn may_not_run(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::If { .. }
        | ExprKind::IfLet { .. }
        | ExprKind::Match { .. }
        | ExprKind::Catch { .. }
        | ExprKind::Select(_)
        | ExprKind::ItemsFor { .. }
        | ExprKind::Binary(BinaryOp::And | BinaryOp::Or | BinaryOp::Default, ..) => true,
        // `x?.m(a)`: the arguments, only when `x` holds a value.
        ExprKind::Call { callee, .. } => {
            matches!(&callee.kind, ExprKind::Field { optional: true, .. })
        }
        _ => false,
    }
}
