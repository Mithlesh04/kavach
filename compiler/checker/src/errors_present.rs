// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An error is always a value (spec 5.1): `none` says that nothing
//! failed, so no error type is optional (`! Int?`), and `fail` takes no
//! value that may be `none`. A type parameter can't bring one in either:
//! `E` in `! E`, or the `T` of a value a generic function fails with.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind, TypeExpr};
use kavach_resolver::DefId;
use std::collections::HashSet;

impl Checker<'_> {
    /// The type after `!`, refused when it is optional.
    pub(crate) fn error_type(&mut self, t: &TypeExpr, self_ty: Option<&Ty>) -> Ty {
        let ty = self.lower(t, self_ty);
        if !self.may_be_none(&ty) {
            return ty;
        }
        let shown = self.show(&ty);
        let plain = match self.inf.resolve(&ty) {
            Ty::Optional(inner) => self.show(&inner),
            _ => "ErrorType".to_string(),
        };
        self.error(
            t.span,
            Code::CanFail,
            format!("an error type can't be optional, and `{shown}` is: `none` says that nothing failed. Write `! {plain}`, with an error of its own for what has no value, as in `type LoadError = Missing | Bad(line: Int)` (spec 5.1)"),
        );
        Ty::Error
    }

    /// `fail x`, `x` of type `t`, in a function that fails with any
    /// `Error`: refused when `x` may be `none`.
    pub(crate) fn fails_with(&mut self, x: &Expr, t: &Ty) {
        if let Ty::Param(p) = self.inf.resolve(t) {
            self.catching.params.insert(p);
            return;
        }
        if !matches!(x.kind, ExprKind::None) && !self.may_be_none(t) {
            return;
        }
        let message = match x.kind {
            ExprKind::None => "`none` isn't an error: it says that nothing failed. Write what went wrong, as in `fail Error(\"no name given\")` (spec 5.1)".to_string(),
            _ => format!(
                "`fail` needs an error, and this is `{}`, which may be `none`: check it first, as in `if let e = … {{ fail e }}`, or give it a value with `??` (spec 5.1)",
                self.show(t)
            ),
        };
        self.error(x.span, Code::CanFail, message);
    }

    /// Whether a value of type `t` may be `none`: an optional, or a
    /// distinct type that holds one (spec 2.21).
    fn may_be_none(&self, t: &Ty) -> bool {
        let held = self.distinct_held(t);
        matches!(
            self.inf.resolve(held.as_ref().unwrap_or(t)),
            Ty::Optional(_)
        )
    }

    /// Each call that gives a type parameter an optional type where the
    /// function called, or one it calls, fails with a value of it.
    pub(crate) fn optional_error_args(&mut self) {
        let calls = self.generic_calls.clone();
        let mut failing: HashSet<DefId> = std::mem::take(&mut self.catching.params);
        for (_, callee, args, _) in &calls {
            let given = args.iter().map(|(p, _)| *p);
            failing.extend(given.filter(|p| self.is_error_param(*callee, *p)));
        }
        // A parameter given on to one that fails, until none is new.
        loop {
            let known = failing.len();
            for (p, t) in calls.iter().flat_map(|(_, _, args, _)| args) {
                if let (true, Ty::Param(q)) = (failing.contains(p), self.inf.resolve(t)) {
                    failing.insert(q);
                }
            }
            if failing.len() == known {
                break;
            }
        }
        let mut told = HashSet::new();
        for (_, callee, args, span) in calls {
            for (p, t) in args {
                if failing.contains(&p) && self.may_be_none(&t) && told.insert((span.start, p)) {
                    let (f, name) = (self.def_name(callee), self.def_name(p));
                    let message = format!(
                        "`{f}` fails with its `{name}`, and here that is `{}`, which may be `none`: an error is always a value (spec 5.1)",
                        self.show(&t)
                    );
                    self.error(span, Code::CanFail, message);
                }
            }
        }
    }
}
