// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The places of a program that can panic (spec 11.10): an index, a
//! division of whole numbers or decimals, `.unwrap()`, `panic(…)`, and a
//! call of a function with a `require`. Those that surely can't, as
//! `n / 2`, are left out, and so is what a `test` block or a contract
//! holds.

use super::panics::key;
use crate::interp::Interp;
use kavach_ast::visit::{VisitMut, walk_expr, walk_item, walk_stmt};
use kavach_ast::{AssignOp, BinaryOp, Expr, ExprKind, FnDecl, ItemKind, Span, Stmt, StmtKind};
use kavach_checker::{Prim, Ty};
use std::collections::HashMap;

pub(super) struct Site<'a> {
    /// Where its panic points.
    pub(super) at: Span,
    /// The expression whose evaluation means the site was reached.
    pub(super) watched: Span,
    /// What a `require` that makes it safe speaks of.
    pub(super) about: Option<Span>,
    /// The `require`s of the function it calls.
    pub(super) requires: Vec<(u32, u32)>,
    /// The function it is in.
    pub(super) inside: Option<&'a FnDecl>,
}

/// Every site of the program's own files, in the order of the source.
pub(super) fn sites<'a>(i: &Interp<'a>) -> Vec<Site<'a>> {
    let methods = i.methods.values().flat_map(|m| m.values());
    let extended = i.ext_methods.values().flat_map(|m| m.values());
    let fns: Vec<&'a FnDecl> = (i.fns.values().chain(methods).chain(extended))
        .copied()
        .collect();
    let requires = (fns.iter().filter(|f| !f.requires.is_empty()))
        .map(|f| {
            let requires = f.requires.iter().map(|r| key(r.span)).collect();
            (f.name.span.start, requires)
        })
        .collect();
    let mut finder = Finder {
        i,
        requires,
        sites: Vec::new(),
    };
    for item in i.c.own_items() {
        if !matches!(item.kind, ItemKind::Test(_)) {
            walk_item(&mut finder, &mut item.clone());
        }
    }
    let mut sites = finder.sites;
    // A contract is a check, not code that must not crash.
    let contracts: Vec<Span> = (fns.iter())
        .flat_map(|f| {
            let examples = f.examples.iter().map(|e| e.expr.span);
            let checks = f.requires.iter().chain(&f.ensures).map(|e| e.span);
            examples.chain(checks)
        })
        .collect();
    let within = |outer: &Span, at: Span| outer.start <= at.start && at.end <= outer.end;
    sites.retain(|s| i.c.is_own(s.at.start) && !contracts.iter().any(|c| within(c, s.at)));
    sites.sort_by_key(|s| key(s.at));
    sites.dedup_by_key(|s| s.at);
    for s in &mut sites {
        let bodies = fns.iter().filter_map(|f| Some((*f, f.body.as_ref()?.span)));
        s.inside = bodies
            .filter(|(_, body)| within(body, s.at))
            .min_by_key(|(_, body)| body.end - body.start)
            .map(|(f, _)| f);
    }
    sites
}

struct Finder<'i, 'a> {
    i: &'i Interp<'a>,
    /// The `require`s of each function that has some, by where its name
    /// is declared.
    requires: HashMap<u32, Vec<(u32, u32)>>,
    sites: Vec<Site<'a>>,
}

impl Finder<'_, '_> {
    fn site(&mut self, at: Span, about: Option<Span>) {
        self.watched(at, at, about);
    }

    fn watched(&mut self, at: Span, watched: Span, about: Option<Span>) {
        self.sites.push(Site {
            at,
            watched,
            about,
            requires: Vec::new(),
            inside: None,
        });
    }

    fn type_of(&self, e: &Expr) -> Option<&Ty> {
        let mut ty = self.i.type_at(&e.type_key())?;
        while let Ty::Sized(inner, ..) | Ty::Frozen(inner, ..) = ty {
            ty = inner;
        }
        Some(ty)
    }

    /// Whether `base[index]` can panic: a dict gives `none` for a key it
    /// doesn't have, a slice is clamped, and `[]` on a type of the
    /// program's own is a call of its method.
    fn can_miss(&self, base: &Expr, index: &Expr) -> bool {
        !matches!(index.kind, ExprKind::Part { .. })
            && match self.type_of(base) {
                None | Some(Ty::Map(..)) => false,
                Some(Ty::Adt(def, _)) => {
                    let declared = self.i.c.resolution.defs[*def].span;
                    declared.is_some_and(|d| !self.i.c.is_own(d.start))
                }
                Some(_) => true,
            }
    }

    /// Whether a division by `by`, of a number of `left`'s type, can
    /// panic: not one of floats, nor by a number that isn't 0.
    fn can_be_zero(&self, left: &Expr, by: &Expr) -> bool {
        let known = match &by.kind {
            ExprKind::Int(n) => *n != 0,
            ExprKind::BigInt(_) => true,
            ExprKind::Float(digits) => digits.chars().any(|c| ('1'..='9').contains(&c)),
            _ => false,
        };
        let number = match self.type_of(left) {
            Some(Ty::Prim(p)) => !matches!(p, Prim::Float | Prim::Float32),
            Some(Ty::Param(_)) => true,
            _ => false,
        };
        number && !known
    }

    /// The place an assignment sets: it is worked out as a place, so only
    /// what is between its brackets is evaluated. Whether it can miss.
    fn place(&mut self, target: &mut Expr) -> bool {
        match &mut target.kind {
            ExprKind::Tuple(parts) => {
                let mut misses = false;
                for part in parts {
                    misses |= self.place(part);
                }
                misses
            }
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => self.place(base),
            ExprKind::Index { base, index } => {
                let misses = self.can_miss(base, index);
                self.expr(index);
                self.place(base) || misses
            }
            _ => false,
        }
    }
}

impl VisitMut for Finder<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        let StmtKind::Assign { target, op, value } = &mut s.kind else {
            return walk_stmt(self, s);
        };
        let divides = matches!(op, AssignOp::Div | AssignOp::Rem);
        if divides && self.can_be_zero(target, value) {
            self.watched(s.span, value.span, Some(value.span));
        }
        if self.place(target) {
            self.watched(s.span, value.span, Some(target.span));
        }
        self.expr(value);
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Index { base, index } if self.can_miss(base, index) => {
                self.site(e.span, Some(e.span));
            }
            ExprKind::Binary(BinaryOp::Div | BinaryOp::Rem, left, by)
                if self.can_be_zero(left, by) =>
            {
                self.site(e.span, Some(by.span));
            }
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Name(n) if n.name == "panic" => self.site(e.span, None),
                ExprKind::Field { base, name, .. }
                    if name.name == "unwrap"
                        && matches!(self.type_of(base), Some(Ty::Optional(_) | Ty::Result(..))) =>
                {
                    self.site(e.span, Some(base.span));
                }
                ExprKind::Name(n) | ExprKind::Field { name: n, .. } => {
                    let c = self.i.c;
                    let called = c.method_calls.get(&n.span.start);
                    let called = called.or_else(|| c.resolution.uses.get(&n.span.start));
                    let declared = called.and_then(|d| c.resolution.defs[*d].span);
                    let requires = declared.and_then(|d| self.requires.get(&d.start)).cloned();
                    if let Some(requires) = requires {
                        self.site(e.span, Some(e.span));
                        self.sites.last_mut().expect("just added").requires = requires;
                    }
                }
                _ => {}
            },
            _ => {}
        }
        walk_expr(self, e);
    }
}
