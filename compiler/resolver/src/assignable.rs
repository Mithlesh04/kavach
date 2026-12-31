// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which assignment targets may change (spec 1.4, 1.14, 2.4, 3.1, 4.4):
//! only `let` bindings, with advice that fits what was named.

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::Code;
use kavach_ast::*;

impl Resolver {
    /// Only `let` bindings can change (spec 1.4, 2.4, 3.1).
    pub(crate) fn check_assignable(&mut self, target: &Expr) {
        // `(a, b) = (b, a)`: each place, as if set alone (spec 1.14).
        if matches!(target.kind, ExprKind::Tuple(_)) {
            return target
                .places()
                .into_iter()
                .for_each(|p| self.check_assignable(p));
        }
        // `p[i] = v` writes through a pointer, not to `p`: inside `unsafe`
        // the checker, which knows the types, decides (spec 6.4).
        if self.in_unsafe > 0 && matches!(target.kind, ExprKind::Index { .. }) {
            return;
        }
        // `xs[a:b] = ys` sets the items of `xs` (spec 2.19).
        let root = match &target.kind {
            ExprKind::Index { base, .. } => base.whole(),
            _ => target.whole(),
        };
        let (code, message) = match &root.kind {
            // In an `inout self` method, `self` is a variable (spec 2.5).
            ExprKind::SelfValue if self.self_inout => return,
            ExprKind::SelfValue => (
                Code::CannotChange,
                "`self` can't change: mark the method `inout self` to change the value it is called on, or return an updated copy with `with` (spec 2.5)".to_string(),
            ),
            ExprKind::Name(ident) => match self.res.def_at(ident.span.start).map(|d| d.kind) {
                Some(DefKind::Local { mutable: true }) | None => return,
                Some(DefKind::Local { .. })
                    if (self.res.uses.get(&ident.span.start))
                        .is_some_and(|d| self.taken.contains(d)) =>
                {
                    (
                        Code::CannotChange,
                        match &target.kind {
                            ExprKind::Field { name, .. } => format!(
                                "`{0}` is a name a `for` or `match` takes, a copy, so it can't change: change the value where it is kept, as in `xs[i].{1} = …` with `for (i, {0}) in xs.enumerate()` (spec 4.4)",
                                ident.name, name.name
                            ),
                            _ => format!(
                                "`{}` is a name a `for` or `match` takes, so it can't change: work out the new value in a `let` of its own (spec 4.4)",
                                ident.name
                            ),
                        },
                    )
                }
                Some(DefKind::Local { mutable: false })
                    if (self.res.uses.get(&ident.span.start))
                        .is_some_and(|d| self.res.module_consts.contains(d)) =>
                {
                    (
                        Code::CannotChange,
                        format!("`{}` is {}", ident.name, crate::MODULE_CONST_CHANGED),
                    )
                }
                Some(DefKind::Local { mutable: false }) => (
                    Code::CannotChange,
                    format!(
                        "`{}` is a `const`, so it can't change: declare it with `let`",
                        ident.name
                    ),
                ),
                Some(DefKind::Param) => (
                    Code::CannotChange,
                    format!(
                        "`{}` is a parameter, so it can't change: copy it into a `let` first",
                        ident.name
                    ),
                ),
                Some(_) => (
                    Code::CannotChange,
                    format!("`{}` can't be assigned to", ident.name),
                ),
            },
            // A value nothing keeps: the checker, which knows the types,
            // says so (`changes.rs`).
            _ => return,
        };
        self.error(root.span, code, message);
    }
}
