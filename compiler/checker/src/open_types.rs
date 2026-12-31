// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A value whose type nothing decides, used in a way that needs it (spec
//! 3.3): `x => x.len()` that no call and no written type gives an `x`.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind};
use kavach_resolver::Diagnostic;

impl Checker<'_> {
    /// The type `t` of `base`, for a use that depends on it, as a method,
    /// a field or an index does: a number literal's own type, and
    /// `Ty::Error`, with its message said, when nothing decides one.
    pub(crate) fn decided(&mut self, t: &Ty, base: &Expr) -> Ty {
        let t = self.inf.resolve(t);
        let Ty::Var(v) = t else {
            return t;
        };
        if let Some(number) = self.inf.kind(v).own() {
            return Ty::Prim(number);
        }
        let message = match &base.kind {
            ExprKind::Name(id) => format!(
                "nothing says what type `{0}` has: write it where `{0}` is named, as `{0}: Int`, or `({0}: Int) => …` in a lambda (spec 3.3)",
                id.name
            ),
            ExprKind::It => "nothing says what type the value has: write the lambda with its type, as `(x: Int) => …` (spec 3.3)".to_string(),
            _ => "nothing says what type this value has: give it a name with its type first, as `const x: Int = …` (spec 3.3)".to_string(),
        };
        self.error(base.span, Code::TypeMismatch, message);
        Ty::Error
    }

    /// Drops those messages when the file has another error, which may be
    /// why nothing says a type: `sales.nope(x => x.price)` is one mistake.
    pub(crate) fn forget_undecided(&mut self) {
        let undecided = |e: &Diagnostic| e.message.starts_with("nothing says what type");
        if !self.res.errors.is_empty() || !self.errors.iter().all(undecided) {
            self.errors.retain(|e| !undecided(e));
        }
    }
}
