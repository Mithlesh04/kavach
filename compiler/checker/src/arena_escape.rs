// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What may leave an `arena` (spec 6.3): its block's value, and the value
//! of a `return` or `fail`, each copied out. Any other value made inside
//! the arena that holds memory, through a variable or not, can't be kept
//! outside: assigned or stored into something declared before the arena,
//! or given to an `inout` parameter. A literal, and a number, `Bool` or
//! `Char`, may.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;

/// Methods that store their argument inside the receiver (spec 6.3).
const STORING: &[&str] = &["push", "insert", "put", "append", "set", "update"];

impl Checker<'_> {
    /// `target = value`, or `value` stored into `target` (`push`, `update`).
    pub(crate) fn check_arena_store(&mut self, target: &Expr, value: &Expr) {
        for arena in self.arenas.clone() {
            if self.declared_in(root_of(target), arena) == Some(false) && self.made_in(value, arena)
            {
                self.error(value.span, Code::WrongPlace, "this value was made inside the `arena` and can't be stored outside it: give it back as the arena's value, or with `return` or `fail`, instead (spec 6.3)");
                return;
            }
        }
    }

    /// A call that takes `target` as `inout` and `value` as another
    /// argument could keep `value` in `target`.
    pub(crate) fn check_arena_inout(&mut self, target: &Expr, value: &Expr) {
        for arena in self.arenas.clone() {
            if self.declared_in(root_of(target), arena) == Some(false) && self.made_in(value, arena)
            {
                self.error(value.span, Code::WrongPlace, "this value was made inside the `arena`, and the `inout` argument could keep it outside: give it back as the arena's value, or with `return` or `fail`, instead (spec 6.3)");
                return;
            }
        }
    }

    /// Whether the variable `e` names was declared inside `arena`; `None`
    /// when `e` isn't a variable.
    fn declared_in(&self, e: &Expr, arena: Span) -> Option<bool> {
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = &self.res.defs[*self.res.uses.get(&id.span.start)?];
        if !matches!(def.kind, DefKind::Local { .. } | DefKind::Param) {
            return None;
        }
        let span = def.span?;
        Some(span.start >= arena.start && span.start < arena.end)
    }

    /// Whether `e` holds memory and is made inside `arena`: anything worked
    /// out there (a call's result, text built with `+`, a list, a record,
    /// a lambda, a task), or a variable declared there, or a part of one.
    /// A literal, a variable from outside, a part of one, and a number,
    /// `Bool` or `Char` are not.
    fn made_in(&self, e: &Expr, arena: Span) -> bool {
        if self.copied(e) {
            return false;
        }
        match &e.kind {
            ExprKind::Int(_)
            | ExprKind::BigInt(_)
            | ExprKind::Float(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::None
            | ExprKind::Infinity
            | ExprKind::SelfValue
            | ExprKind::It => false,
            ExprKind::Str(parts) => parts.iter().any(|p| matches!(p, StrPart::Expr(_))),
            ExprKind::Name(_) => self.declared_in(e, arena) == Some(true),
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => {
                self.made_in(base, arena)
            }
            // A slice is a new value; an item is a part of its list.
            ExprKind::Index { base, index } => {
                matches!(index.kind, ExprKind::Part { .. } | ExprKind::Dims(_))
                    || self.made_in(base, arena)
            }
            _ => true,
        }
    }

    /// Inside an `arena`, storing a value made there into something from
    /// outside (`outside.push(value)`) is an error (spec 6.3).
    pub(crate) fn check_arena_call(&mut self, base: &Expr, method: &Ident, args: &[Arg]) {
        if STORING.contains(&method.name.as_str()) {
            for a in args {
                let value = match &a.value.kind {
                    // `update` runs its lambda and stores what it gives back.
                    ExprKind::Lambda { body, .. } | ExprKind::DotLambda(body)
                        if method.name == "update" =>
                    {
                        body
                    }
                    _ => &a.value,
                };
                self.check_arena_store(base, value);
            }
        }
    }
}

impl Checker<'_> {
    /// Whether `e`'s value is copied, holding no memory: a number (not a
    /// `Decimal` or `BigInt`), a `Bool` or a `Char`.
    fn copied(&self, e: &Expr) -> bool {
        let recorded = (self.expr_types.iter().rev()).find(|(sp, _)| *sp == e.type_span());
        match recorded.map(|(_, t)| self.inf.resolve(t)) {
            Some(Ty::Prim(p)) => {
                p.is_numeric() && !p.is_decimal() && p != Prim::BigInt
                    || matches!(p, Prim::Bool | Prim::Char)
            }
            Some(Ty::Unit | Ty::Never | Ty::Error) => true,
            _ => false,
        }
    }
}

/// The variable at the root of `x`, `x.f`, `x[i]` or `x.0`.
fn root_of(mut e: &Expr) -> &Expr {
    while let ExprKind::Field { base, .. }
    | ExprKind::Index { base, .. }
    | ExprKind::TupleField { base, .. } = &e.kind
    {
        e = base;
    }
    e
}
