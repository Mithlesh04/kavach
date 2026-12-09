// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the branches of an `if`, `if let` or `match` whose value is used
//! give together (spec 4.1, 2.7): an `if` needs its `else`, and `none` in
//! one branch makes the value optional.

use crate::checker::Checker;
use crate::ty::Ty;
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
        let none_wanted = matches!(
            self.inf.shallow(t),
            Ty::Unit | Ty::Error | Ty::Var(_) | Ty::Never
        );
        if no_else && !none_wanted {
            let want = self.show(t);
            self.error(
                e.span,
                Code::TypeMismatch,
                format!("this `if` has no `else`, so it has no `{want}` when its test fails: add an `else`"),
            );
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
