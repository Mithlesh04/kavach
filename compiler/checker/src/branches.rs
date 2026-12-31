// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if`, `if let`, `match` and blocks (spec 4.1, 4.3): their branches,
//! whose values agree on one type when the value is used.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    /// `if`, `if let` and `match` whose value is used.
    pub(crate) fn branching(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        self.branches(e, expected, true)
    }

    /// `if`, `match` and blocks used as statements.
    pub(crate) fn statement_like(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Block(b) => self.block_stmt(b, None),
            ExprKind::Arena(b) => {
                self.arenas.push(b.span);
                self.block_stmt(b, None);
                self.arenas.pop();
            }
            ExprKind::Unsafe(b) => {
                self.check_unsafe(e.span);
                self.in_unsafe += 1;
                self.block_stmt(b, None);
                self.in_unsafe -= 1;
            }
            ExprKind::Scoped { call, body } => self.scoped_stmt(e.span, call, body),
            ExprKind::Provide { name, value, body } => {
                self.provide(e, (name, value, body), None, true);
            }
            _ => {
                self.branches(e, None, false);
                self.flow_branches(e);
            }
        }
    }

    /// Checks one branch: a block, or (in `match`) any expression.
    pub(crate) fn branch(&mut self, e: &Expr, expected: Option<&Ty>, want_value: bool) -> Ty {
        match (&e.kind, want_value) {
            (ExprKind::Block(b), false) => {
                self.block_stmt(b, None);
                Ty::Unit
            }
            (_, false) => {
                self.expr_stmt(e);
                Ty::Unit
            }
            (_, true) => match expected {
                Some(t) => self.check_expect(e, t),
                None => self.value(e, None),
            },
        }
    }

    fn block_branch(&mut self, b: &Block, expected: Option<&Ty>, want_value: bool) -> Ty {
        if want_value {
            self.block_value(b, expected)
        } else {
            self.block_stmt(b, None);
            Ty::Unit
        }
    }

    fn branches(&mut self, e: &Expr, expected: Option<&Ty>, want_value: bool) -> Ty {
        let mut types = Vec::new();
        match &e.kind {
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.condition(cond);
                // `if x is String { … }` narrows `x` (spec 2.15).
                let changed = |n: &str| {
                    crate::is_checks::assigns_block(then, n)
                        || otherwise
                            .as_deref()
                            .is_some_and(|o| crate::is_checks::assigns(o, n))
                };
                let narrowed = self.narrowings(cond, &changed);
                let saved = self.narrow(&narrowed, false);
                types.push(self.block_branch(then, expected, want_value));
                self.unnarrow(saved);
                let saved = self.narrow(&narrowed, true);
                match otherwise {
                    Some(o) => types.push(self.branch(o, expected, want_value)),
                    None => types.push(Ty::Unit),
                }
                self.unnarrow(saved);
            }
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } => {
                let t = self.named_value(value);
                let chain = crate::extra_dots::is_chain(name, otherwise.as_deref());
                let mut plain = None;
                let inner = match self.inf.shallow(&t) {
                    Ty::Optional(inner) => *inner,
                    Ty::Error | Ty::Var(_) => Ty::Error,
                    // `a?.trim()?.upper()`: the second `?.` is extra (2.7).
                    _ if chain => plain.insert(t).clone(),
                    other => {
                        let shown = self.show(&other);
                        let union = matches!(&other, Ty::Adt(d, _) if self.types.get(d)
                            .is_some_and(|t| matches!(t.shape, crate::checker::Shape::Union(_))));
                        let help = match union {
                            true => ": take a variant's fields with `match` (spec 4.3)",
                            false => "",
                        };
                        self.error(
                            value.span,
                            Code::TypeMismatch,
                            format!(
                                "`if let` needs an optional value, but this is `{shown}`{help}"
                            ),
                        );
                        Ty::Error
                    }
                };
                if let Some(&def) = self.decl.get(&name.span.start) {
                    self.locals.insert(def, inner);
                }
                if chain {
                    self.chain_opens(name.span, value, plain.is_some());
                }
                types.push(self.block_branch(then, expected, want_value));
                if chain {
                    self.chain_closes(e, name.span, plain.as_ref());
                }
                match otherwise {
                    Some(o) => types.push(self.branch(o, expected, want_value)),
                    None => types.push(Ty::Unit),
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                let t = self.infer(scrutinee, None);
                let t = self.own_number(&t);
                let read = self.frozen_scrutinee(&t, arms, scrutinee.span);
                for (i, arm) in arms.iter().enumerate() {
                    let named = matches!(arm.pattern.kind, PatternKind::Binding(_));
                    // After a `none` arm, a name holds the value inside (4.3).
                    let after_none = (arms[..i].iter())
                        .any(|a| matches!(a.pattern.kind, PatternKind::None) && a.guard.is_none());
                    let held = match self.inf.resolve(&t) {
                        Ty::Optional(inner) if named && after_none => *inner,
                        _ => t.clone(),
                    };
                    let deep = !named && self.deep_frozen(&t);
                    // A name after variant arms holds the variants left (2.24).
                    let left = self.arm_type(&t, &arms[..i], arm);
                    let whole = if named { &held } else { &read };
                    let t = left.as_ref().unwrap_or(whole);
                    self.with_frozen_parts(deep, |c| c.bind(&arm.pattern, t));
                    if let Some(g) = &arm.guard {
                        self.check_expect(g, &Ty::Prim(Prim::Bool));
                    }
                    types.push(self.branch(&arm.body, expected, want_value));
                }
                self.check_coverage(arms, &read, e.span);
                if want_value && expected.is_none() {
                    self.check_arm_ends(arms, &mut types);
                }
            }
            ExprKind::Select(arms) => {
                self.select_arms(arms, e.span, expected, want_value, &mut types)
            }
            _ => return Ty::Error,
        }
        if !want_value {
            return Ty::Unit;
        }
        if let Some(t) = expected {
            self.check_branch_end(e, &types, t);
            self.check_else(e, t);
            return t.clone();
        }
        // Without an expected type, the branches must agree.
        let mut result = Ty::Never;
        for t in types {
            if matches!(self.inf.shallow(&result), Ty::Never) {
                result = t;
                continue;
            }
            // A collection's own number that differs is dropped (2.9).
            result = self.common_numbers(&result, &t);
            if self.fits(&t, &result, crate::fits::Flow::Typed) {
                continue;
            } else if let Some(wider) = self.wider_fn(&result, &t) {
                // A function with a `uses` limit and one without: the
                // branches give one that may use anything (spec 3.4).
                result = wider;
            } else if let Some(lifted) = self.with_none(&result, &t) {
                // `none` in one branch makes the whole optional (spec 2.7).
                result = lifted;
            } else if matches!(t, Ty::Unit) || matches!(self.inf.shallow(&result), Ty::Unit) {
                // An assignment, or a call that gives nothing (spec 4.3).
                let given = match t {
                    Ty::Unit => self.show(&result),
                    _ => self.show(&t),
                };
                self.error(
                    e.span,
                    Code::NoValue,
                    format!("one branch gives `{given}` and another gives no value, such as an assignment or a call that returns nothing: end each branch with a value"),
                );
                return Ty::Error;
            } else {
                let (a, b) = (self.show(&result), self.show(&t));
                let help = self.branches_help(&a, &b);
                self.error(
                    e.span,
                    Code::TypeMismatch,
                    format!("the branches give different types: `{a}` and `{b}`{help}"),
                );
                return Ty::Error;
            }
        }
        result
    }
}
