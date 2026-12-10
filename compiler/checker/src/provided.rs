// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Provided values (spec 3.12): `provide Theme = value { … }` gives a
//! value of a program's own type to everything its block runs, and
//! `Theme.current()` reads it as a `Theme?`. Both are keyed by the type's
//! definition, which the interpreter and KIR read from `provided` by the
//! expression's span.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Block, Code, Expr, ExprKind, Ident};
use kavach_resolver::{DefId, DefKind};

impl Checker<'_> {
    /// `provide name = value { body }`: the block's value, or `()` as a
    /// statement (`stmt`).
    pub(crate) fn provide(
        &mut self,
        e: &Expr,
        (name, value, body): (&Ident, &Expr, &Block),
        expected: Option<&Ty>,
        stmt: bool,
    ) -> Ty {
        match self.providable(name) {
            Some(def) => {
                self.check_expect(value, &Ty::Adt(def, Vec::new()));
                self.provided.insert((e.span.start, e.span.end), def as i64);
            }
            None => {
                self.value(value, None);
            }
        }
        if !stmt {
            return self.block_value(body, expected);
        }
        self.block_stmt(body, None);
        self.expr_types.push((e.span, Ty::Unit));
        Ty::Unit
    }

    /// A type of its own that holds what alias `def` stands for: a
    /// distinct type where one can hold it (spec 2.21), else a record.
    fn own_type_for(&self, def: DefId, shown: &str) -> String {
        let held = self.aliases.get(&def).map(|t| self.inf.resolve(t));
        match held {
            Some(t @ Ty::Prim(p))
                if p.is_numeric() || matches!(p, Prim::Bool | Prim::Char | Prim::String) =>
            {
                format!("type {shown} = distinct {}", self.show(&t))
            }
            Some(t) => format!("type {shown} {{ value: {} }}", self.show(&t)),
            None => format!("type {shown} = distinct String"),
        }
    }

    /// The type `name` names, when a value of it can be provided; else an
    /// error that says why.
    fn providable(&mut self, name: &Ident) -> Option<DefId> {
        let def = *self.res.uses.get(&name.span.start)?;
        let shown = &name.name;
        let (code, why) = match (self.res.defs[def].kind, self.types.get(&def)) {
            (DefKind::Type, Some(info)) if !info.generics.is_empty() => (
                Code::Arguments,
                format!("`{shown}` has type parameters, so it can't be provided (spec 3.12)"),
            ),
            (DefKind::Type, Some(info)) if matches!(info.shape, Shape::Other) => (
                Code::TypeMismatch,
                format!(
                    "`{shown}` is another name for a type, so it can't be provided (spec 3.12)\nhelp: make it a type of its own, as `{}`",
                    self.own_type_for(def, shown)
                ),
            ),
            (DefKind::Type, Some(_)) if self.own_current(def) => (
                Code::TypeMismatch,
                format!(
                    "`{shown}` has its own `current` function, so it can't be provided (spec 3.12)"
                ),
            ),
            (DefKind::Type, Some(_)) => return Some(def),
            _ => (
                Code::TypeMismatch,
                format!(
                    "only a type the program declares can be provided, and `{shown}` isn't one (spec 3.12)\nhelp: declare one, as `type Locale = distinct String`"
                ),
            ),
        };
        self.error(name.span, code, why);
        None
    }

    /// Whether type `def` has a function or method named `current`.
    fn own_current(&self, def: DefId) -> bool {
        (self.methods.get(&def)).is_some_and(|m| m.contains_key("current"))
    }

    /// `Theme.current()` (spec 3.12): `None` for any other call.
    pub(crate) fn provided_read(
        &mut self,
        e: &Expr,
        base: &Expr,
        name: &Ident,
        args: &[Arg],
    ) -> Option<Ty> {
        let ExprKind::Name(id) = &base.kind else {
            return None;
        };
        if name.name != "current" {
            return None;
        }
        let def = *self.res.uses.get(&id.span.start)?;
        let info = self.types.get(&def)?;
        let generic = !info.generics.is_empty();
        if self.res.defs[def].kind != DefKind::Type
            || matches!(info.shape, Shape::Other)
            || self.own_current(def)
        {
            return None;
        }
        if generic {
            let message = format!(
                "`{}` has type parameters, so it can't be provided or read with `current()` (spec 3.12)",
                id.name
            );
            self.error(id.span, Code::Arguments, message);
            return Some(Ty::Error);
        }
        if !args.is_empty() {
            self.error(
                e.span,
                Code::Arguments,
                "`current()` takes no arguments (spec 3.12)",
            );
        }
        self.provided.insert((e.span.start, e.span.end), def as i64);
        Some(Ty::Optional(Box::new(Ty::Adt(def, Vec::new()))))
    }
}
