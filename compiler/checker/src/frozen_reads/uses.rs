// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The uses of one parameter in a body, and of its parts that can change
//! in place, and which of them only read it (spec 2.20). A part given
//! back, or kept, is a copy that can change, as the parameter is.

use super::{Target, Types, Why};
use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_expr, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

/// An expression's place: its span's start and end, as a part such as
/// `o.lines` starts where `o` does.
pub(super) type Key = (u32, u32);

pub(super) fn key(s: Span) -> Key {
    (s.start, s.end)
}

pub(super) struct Uses<'c, 'a> {
    c: &'c Checker<'a>,
    types: &'c Types,
    target: Target,
    name: String,
    /// Each use, and how a message names it: `` `o` `` or a part of it.
    pub(super) all: Vec<(Span, String)>,
    pub(super) ok: HashSet<Key>,
    pub(super) why: HashMap<Key, Why>,
    /// Uses passed on to another function's parameter, or as `self`.
    pub(super) calls: Vec<(Span, String, DefId, Option<usize>)>,
    /// The `x.m` of each method call: the call decides about its `x`.
    callees: HashSet<Key>,
    /// Patterns, and lambdas' parameters, that take parts of the
    /// parameter: a name declared in one is a part too.
    taken: Vec<Span>,
}

impl<'c, 'a> Uses<'c, 'a> {
    pub(super) fn new(c: &'c Checker<'a>, types: &'c Types, target: Target, name: String) -> Self {
        Uses {
            c,
            types,
            target,
            name,
            all: Vec::new(),
            ok: HashSet::new(),
            why: HashMap::new(),
            calls: Vec::new(),
            callees: HashSet::new(),
            taken: Vec::new(),
        }
    }
}

impl Uses<'_, '_> {
    /// Whether `e` is the parameter itself.
    fn is(&self, e: &Expr) -> bool {
        match (&e.kind, &self.target) {
            (ExprKind::SelfValue, Target::SelfValue) => true,
            (ExprKind::Name(id), Target::Param(d)) => {
                self.c.res.uses.get(&id.span.start) == Some(d)
            }
            _ => false,
        }
    }

    /// Whether `e` holds the parameter or a part of it: a name a pattern
    /// takes it apart into, a field, a tuple's part, an item or a slice,
    /// or what a method that gives its items back gives.
    fn holds(&self, e: &Expr) -> bool {
        match &e.kind {
            _ if self.is(e) => true,
            ExprKind::Name(id) => (self.c.res.uses.get(&id.span.start))
                .and_then(|d| self.c.res.defs[*d].span)
                .is_some_and(|s| (self.taken.iter()).any(|t| t.start <= s.start && s.end <= t.end)),
            ExprKind::Field { base, .. }
            | ExprKind::TupleField { base, .. }
            | ExprKind::Index { base, .. } => self.holds(base),
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Field { base, name, .. } => {
                    self.holds(base)
                        && (self.type_of(base)).is_some_and(|t| self.c.gives_items(&t, &name.name))
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn type_of(&self, e: &Expr) -> Option<Ty> {
        Some(self.c.inf.resolve(self.types.get(&key(e.span))?))
    }

    /// Whether a value of type `t` could change in place: what a part
    /// that can't, such as an `Int`, does needs no check.
    fn changes(&self, t: &Ty) -> bool {
        match self.c.inf.shallow_keep(t) {
            Ty::Frozen(..) => false,
            Ty::Optional(x) => self.changes(&x),
            t => matches!(self.c.frozen_part(t), Ty::Frozen(..)),
        }
    }

    /// Whether `e` is a use to check: the parameter, or a part of it that
    /// could change in place.
    fn tracked(&self, e: &Expr) -> bool {
        self.is(e)
            || (!self.callees.contains(&key(e.span))
                && self.holds(e)
                && (self.types.get(&key(e.span))).is_some_and(|t| self.changes(t)))
    }

    /// How a message names `e`, a use.
    fn shown(&self, e: &Expr) -> String {
        match self.is(e) {
            true => format!("`{}`", self.name),
            false => format!("a part of `{}`", self.name),
        }
    }

    /// Whether `base.name` is a variant of the union `base` names.
    fn variant_of(&self, base: &Expr, name: &str) -> bool {
        let ExprKind::Name(id) = &base.kind else {
            return false;
        };
        let Some(def) = self.c.res.uses.get(&id.span.start) else {
            return false;
        };
        matches!(self.c.types.get(def).map(|t| &t.shape),
            Some(crate::checker::Shape::Union(vs)) if vs.iter().any(|v| v.name == name))
    }

    fn read(&mut self, e: &Expr) {
        if self.tracked(e) {
            self.ok.insert(key(e.span));
        }
    }

    fn not(&mut self, e: &Expr, (code, why): (Code, &str)) {
        if self.tracked(e) {
            let why = why.replace("`{}`", &self.shown(e));
            self.why.insert(key(e.span), (code, why));
        }
    }

    fn pass(&mut self, e: &Expr, def: DefId, param: Option<usize>) {
        if self.tracked(e) {
            self.calls.push((e.span, self.shown(e), def, param));
        }
    }

    /// The method `name` of the type of `recv`, when the program declares it.
    fn method(&self, recv: &Expr, name: &str) -> Option<(DefId, Vec<String>)> {
        let t = self.types.get(&key(recv.span))?;
        let Ty::Adt(def, _) = self.c.inf.resolve(t) else {
            return None;
        };
        let sig = self.c.methods.get(&def)?.get(name)?;
        Some((
            sig.def?,
            sig.params.iter().map(|p| p.name.clone()).collect(),
        ))
    }

    /// The arguments of a call to `def`, whose parameters are `params`.
    fn args(&mut self, args: &[Arg], def: DefId, params: &[String]) {
        let mut next = 0;
        for a in args {
            let index = match &a.name {
                Some(n) => params.iter().position(|p| *p == n.name),
                None => {
                    next += 1;
                    Some(next - 1)
                }
            };
            if let Some(i) = index {
                self.pass(&a.value, def, Some(i));
            }
        }
    }

    /// The functions given to method `name` of `base`, which holds the
    /// parameter: a lambda's parameters that take its items are parts
    /// too, and a named function's must only read them.
    fn items_to_fns(&mut self, base: &Expr, name: &str, args: &[Arg]) {
        let Some(recv) = self.type_of(base).filter(|_| self.holds(base)) else {
            return;
        };
        let items = self.c.items_taken_by_fns(&recv, name);
        let given = (args.iter().filter(|a| a.name.is_none())).zip(&items);
        for (a, takes) in given {
            let at = (takes.iter().enumerate())
                .filter(|(_, t)| **t)
                .map(|(j, _)| j);
            match &a.value.kind {
                ExprKind::Lambda { params, .. } => {
                    for j in at {
                        if let Some(p) = params.get(j) {
                            self.taken.push(p.name.span);
                        }
                    }
                }
                ExprKind::Name(id) => {
                    let c = self.c;
                    let Some(&def) = c.res.uses.get(&id.span.start) else {
                        continue;
                    };
                    let Some(sig) = c.fns.get(&def) else {
                        continue;
                    };
                    for j in at {
                        if (sig.params.get(j)).is_some_and(|p| self.changes(&p.ty)) {
                            let shown = format!("a part of `{}`", self.name);
                            self.calls.push((a.value.span, shown, def, Some(j)));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn call(&mut self, callee: &Expr, args: &[Arg]) {
        match &callee.kind {
            ExprKind::Field { base, name, .. } => {
                let named = match &base.kind {
                    ExprKind::Name(id) => self
                        .c
                        .res
                        .uses
                        .get(&id.span.start)
                        .map(|d| self.c.res.defs[*d].kind),
                    _ => None,
                };
                if matches!(named, Some(DefKind::Module | DefKind::Type)) {
                    // `orders.total(x)`, `Order.make(x)`: a function of the
                    // program, or of the standard library, which reads.
                    match self.c.res.uses.get(&name.span.start) {
                        Some(&def) if self.c.res.defs[def].kind == DefKind::Fn => {
                            let params: Vec<String> = (self.c.fns.get(&def))
                                .map(|s| s.params.iter().map(|p| p.name.clone()).collect())
                                .unwrap_or_default();
                            self.args(args, def, &params);
                        }
                        // `Held.One(o)`: a union's variant keeps `o` too.
                        found => match found.is_some() || self.variant_of(base, &name.name) {
                            true => args.iter().for_each(|a| {
                                self.not(&a.value, (Code::Check, "puts `{}` in a new value"))
                            }),
                            false => args.iter().for_each(|a| self.read(&a.value)),
                        },
                    }
                    return;
                }
                match self.method(base, &name.name) {
                    Some((def, params)) => {
                        self.pass(base, def, None);
                        self.args(args, def, &params);
                    }
                    None => {
                        if matches!(name.name.as_str(), "freeze" | "unfreeze") {
                            self.not(base, (Code::Check, "makes a copy of `{}` with `freeze`"));
                        } else {
                            self.read(base);
                        }
                        let changes = (self.types.get(&key(base.span))).is_some_and(|t| {
                            crate::catalog::changes_in_place(&self.c.inf.resolve(t), &name.name)
                        });
                        for a in args {
                            match changes {
                                true => self.not(&a.value, (Code::Check, "puts `{}` into a list")),
                                false => self.read(&a.value),
                            }
                        }
                        self.items_to_fns(base, &name.name, args);
                    }
                }
            }
            ExprKind::Name(id) => match self.c.res.uses.get(&id.span.start) {
                Some(&def) if self.c.res.defs[def].kind == DefKind::Fn => {
                    let params: Vec<String> = (self.c.fns.get(&def))
                        .map(|s| s.params.iter().map(|p| p.name.clone()).collect())
                        .unwrap_or_default();
                    self.args(args, def, &params);
                }
                Some(&def) if self.c.res.defs[def].kind == DefKind::Builtin => {
                    let keeps = matches!(id.name.as_str(), "Shared" | "Weak");
                    for a in args {
                        match keeps {
                            true => self.not(&a.value, (Code::Check, "puts `{}` in a `Shared`")),
                            false => self.read(&a.value),
                        }
                    }
                }
                _ => {
                    for a in args {
                        self.not(&a.value, (Code::Check, "puts `{}` in a new value"));
                    }
                }
            },
            _ => self.read(callee),
        }
    }
}

impl VisitMut for Uses<'_, '_> {
    fn expr(&mut self, e: &mut Expr) {
        if self.tracked(e) {
            self.all.push((e.span, self.shown(e)));
        }
        match &e.kind {
            ExprKind::Field { .. } if self.callees.contains(&key(e.span)) => {}
            ExprKind::Field { base, .. }
            | ExprKind::TupleField { base, .. }
            | ExprKind::With { base, .. }
            | ExprKind::Is(base, _) => self.read(base),
            ExprKind::Index { base, index } => {
                self.read(base);
                self.read(index);
            }
            ExprKind::Unary(_, x) => self.read(x),
            ExprKind::Binary(BinaryOp::Default, l, r) => {
                self.not(l, (Code::TypeMismatch, "gives `{}` back"));
                self.not(r, (Code::TypeMismatch, "gives `{}` back"));
            }
            ExprKind::Binary(_, l, r) => {
                let user = self.c.user_ops.get(&(l.span.start, r.span.end)).copied();
                match user.and_then(|m| self.method(l, m)) {
                    Some((def, _)) => {
                        self.pass(l, def, None);
                        self.pass(r, def, Some(0));
                    }
                    None => {
                        self.read(l);
                        self.read(r);
                    }
                }
            }
            ExprKind::Compare(first, links) => {
                let mut left = &**first;
                self.read(first);
                for (_, x) in links {
                    let own = self.c.user_ops.get(&(left.span.start, x.span.end)).copied();
                    if let Some((def, _)) = own.and_then(|m| self.method(left, m)) {
                        self.pass(left, def, None);
                        self.pass(x, def, Some(0));
                    }
                    self.read(x);
                    left = x;
                }
            }
            ExprKind::Str(parts) => {
                for p in parts {
                    if let StrPart::Expr(x) = p {
                        self.read(x);
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                if arms
                    .iter()
                    .any(|a| matches!(a.pattern.kind, PatternKind::Binding(_)))
                {
                    self.not(
                        scrutinee,
                        (
                            Code::TypeMismatch,
                            "gives `{}` a name of its own in a `match`",
                        ),
                    );
                } else {
                    self.read(scrutinee);
                }
                if self.holds(scrutinee) {
                    self.taken.extend(arms.iter().map(|a| a.pattern.span));
                }
            }
            ExprKind::Call { callee, args, .. } => {
                self.callees.insert(key(callee.span));
                let (callee, args) = (callee.clone(), args.clone());
                self.call(&callee, &args);
            }
            ExprKind::List(xs) | ExprKind::ListOf(xs) | ExprKind::Tuple(xs) => {
                for x in xs {
                    self.not(x, (Code::Check, "puts `{}` in a new value"));
                }
            }
            ExprKind::Lambda { body, .. } => {
                self.not(body, (Code::TypeMismatch, "gives `{}` back from a lambda"))
            }
            _ => {}
        }
        walk_expr(self, e);
    }

    fn stmt(&mut self, s: &mut Stmt) {
        match &s.kind {
            StmtKind::Let { pattern, value, .. } => match pattern.kind {
                PatternKind::Binding(_) => {
                    self.not(value, (Code::Check, "puts `{}` in a variable"))
                }
                _ => {
                    self.read(value);
                    if self.holds(value) {
                        self.taken.push(pattern.span);
                    }
                }
            },
            StmtKind::Assign { value, .. } => {
                self.not(value, (Code::Check, "puts `{}` in a variable"))
            }
            StmtKind::For { pattern, iter, .. } => {
                self.read(iter);
                if self.holds(iter) {
                    self.taken.push(pattern.span);
                }
            }
            _ => {}
        }
        walk_stmt(self, s);
    }
}
