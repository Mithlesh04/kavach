// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the code being checked is inside: its name, what it returns, its
//! errors, and its `self` (spec 2.5).

use crate::checker::{Checker, Ctx};
use crate::ty::Ty;
use kavach_ast::{Code, Span};

impl Checker<'_> {
    pub(crate) fn with_ctx(
        &mut self,
        name: &str,
        ret: Ty,
        errors: Option<Ty>,
        self_ty: Option<Ty>,
        f: impl FnOnce(&mut Self),
    ) {
        let outer = self.ctx.replace(Ctx {
            name: name.to_string(),
            result: ret.clone(),
            ret,
            ret_secret: false,
            errors,
            self_ty,
            self_inout: false,
        });
        f(self);
        self.check_deferred(None);
        self.ctx = outer;
    }

    /// The type of `self` at `span`: a method's that takes it, or the
    /// record an invariant checks.
    pub(crate) fn self_value(&mut self, span: Span) -> Ty {
        let given = self.ctx.as_ref().and_then(|c| c.self_ty.clone());
        if let Some(t) = given.or_else(|| self.invariant_self()) {
            return t;
        }
        let name = (self.ctx.as_ref()).and_then(|c| self.current_fn.map(|_| c.name.clone()));
        let why = match name {
            Some(f) => format!(
                "`{f}` has no `self`: a method takes it as its first parameter, as in `fn {f}(self)`, in a type (spec 2.5)"
            ),
            None => {
                "there is no `self` here: only a method has one, as its first parameter (spec 2.5)"
                    .to_string()
            }
        };
        self.error(span, Code::TypeMismatch, why);
        // Said once for each function.
        if let Some(c) = self.ctx.as_mut() {
            c.self_ty = Some(Ty::Error);
        }
        Ty::Error
    }
}
