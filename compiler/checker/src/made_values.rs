// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `u.without(password)` and `u.only(id, name)` (spec 2.24): a record
//! value with some fields left out or kept, of the type
//! `User without password`. A method the type declares itself with the
//! name is used instead (`methods.rs` looks for one first).

use crate::checker::{Checker, Shape};
use crate::ty::Ty;
use kavach_ast::*;

impl Checker<'_> {
    /// The type of `e`, `base.without(…)` or `base.only(…)` on a record
    /// value of type `recv`; `None` when it isn't one of these.
    pub(crate) fn made_value(
        &mut self,
        e: &Expr,
        base: &Expr,
        recv: &Ty,
        name: &Ident,
        args: &[Arg],
    ) -> Option<Ty> {
        if name.name == "has" {
            return self.has_call(e, recv, args);
        }
        if !matches!(name.name.as_str(), "without" | "only") {
            return None;
        }
        // A frozen value gives one that isn't frozen (2.20), as `with` does.
        let ty = self.inf.shallow(recv);
        let record = match &ty {
            Ty::Adt(def, _) => matches!(
                self.types.get(def).map(|t| &t.shape),
                Some(Shape::Record(_) | Shape::Union(_))
            ),
            Ty::Anon(..) => true,
            _ => false,
        };
        if !record {
            return None;
        }
        let mut names = Vec::new();
        for a in args {
            match (&a.name, &a.value.kind) {
                (None, ExprKind::Name(id)) => names.push(id.clone()),
                _ => {
                    let message = format!(
                        "`{0}` takes the names of fields, not values: `u.{0}(password)` (spec 2.24)",
                        name.name
                    );
                    self.error(a.value.span, Code::Arguments, message);
                    return Some(Ty::Error);
                }
            }
        }
        if names.is_empty() {
            let message = format!(
                "`{0}` takes the names of fields: `u.{0}(password)` (spec 2.24)",
                name.name
            );
            self.error(e.span, Code::Arguments, message);
            return Some(Ty::Error);
        }
        let only = name.name == "only";
        let made = self.made_from(&ty, base.span, e.span, only, &names);
        if made != Ty::Error {
            self.made.facts.calls.insert((e.span.start, e.span.end));
        }
        Some(made)
    }
}
