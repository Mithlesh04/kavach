// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Errors as values (spec 5): `try`, `fail`, `return`, and which error
//! types fit together; plus the `unsafe` opt-in (spec 6.4).

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

const STRING: Ty = Ty::Prim(Prim::String);

impl Checker<'_> {
    pub(crate) fn fail(&mut self, e: &Expr, x: &Expr) -> Ty {
        match self
            .ctx
            .as_ref()
            .map(|c| (c.name.clone(), c.errors.clone()))
        {
            Some((_, Some(err))) => {
                self.lambda_failed = true;
                if matches!(err, Ty::Builtin("Error", _)) {
                    self.value(x, None);
                } else {
                    self.check_expect(x, &err);
                }
            }
            Some((name, None)) => {
                self.value(x, None);
                // In a `gpu fn`, the GPU's own message says why (spec 15.1).
                if !self.in_gpu_fn() {
                    self.error(e.span, Code::CanFail, format!("`fail` returns an error, but `{name}` has no `!` in its signature: add `! ErrorType`"));
                }
            }
            None => {}
        }
        Ty::Never
    }

    pub(crate) fn return_expr(&mut self, e: &Expr, value: Option<&Expr>) -> Ty {
        let ret = self.ctx.as_ref().map_or(Ty::Error, |c| c.ret.clone());
        match value {
            Some(v) => {
                self.check_expect(v, &ret);
                let ctx = self.ctx.as_ref();
                if !ctx.is_some_and(|c| c.ret_secret) {
                    let name = ctx.map_or(String::new(), |c| c.name.clone());
                    self.check_secret_return(v, &name);
                }
            }
            // A lambda whose result is still open returns nothing.
            None if matches!(self.inf.shallow(&ret), Ty::Var(_)) => {
                self.inf.unify(&ret, &Ty::Unit);
            }
            None if !matches!(ret, Ty::Unit | Ty::Error) => {
                let shown = self.show(&ret);
                self.error(
                    e.span,
                    Code::TypeMismatch,
                    format!("`return` needs a value of type `{shown}` here"),
                );
            }
            None => {}
        }
        Ty::Never
    }

    pub(crate) fn try_expr(&mut self, expr: &Expr, context: Option<&Expr>) -> Ty {
        if let Some(c) = context {
            self.check_expect(c, &STRING);
        }
        let checked = self.checked_construction(expr, None);
        let (ok, err) = match checked.unwrap_or_else(|| self.infer(expr, None)) {
            Ty::Result(ok, err) => (ok, err),
            Ty::Error => return Ty::Error,
            t => {
                self.warn(
                    expr.span,
                    Code::CanFail,
                    "`try` does nothing here: this can't fail",
                );
                return t;
            }
        };
        let Some((name, own)) = self
            .ctx
            .as_ref()
            .map(|c| (c.name.clone(), c.errors.clone()))
        else {
            return *ok;
        };
        match own {
            None if self.in_gpu_fn() => {}
            None if name == "a module constant" => self.error(
                expr.span,
                Code::CanFail, "a module constant can't fail, as it is worked out before `main`: handle the error with `catch` (spec 1.13)",
            ),
            None => self.error(expr.span, Code::CanFail, format!(
                "`try` passes the error on, but `{name}` has no `!` in its signature: add `! {}`, or handle the error with `catch`",
                self.show(&err)
            )),
            Some(own) if !self.error_fits(&err, &own) => {
                let (e, o) = (self.show(&err), self.show(&own));
                // Some variants of a union (spec 2.24).
                let help = match matches!(self.inf.shallow_keep(&own), Ty::Variants(..)) {
                    true => "\nhelp: handle the variants left out first, with `catch` or `match`",
                    false => "",
                };
                self.error(expr.span, Code::CanFail, format!("`try` can't pass on `{e}`: `{name}` only returns `! {o}`{help}"));
            }
            Some(_) => self.lambda_failed = true,
        }
        *ok
    }

    /// Whether error type `err` is part of `own` (spec 5.2): the same type,
    /// the `Error` catch-all, or a union with a variant of that name.
    /// Whether the function being checked is a `gpu fn`, which can't fail
    /// at all: its own message says so (`gpu_walk.rs`).
    pub(crate) fn in_gpu_fn(&self) -> bool {
        self.current_fn.is_some_and(|f| self.gpu_fns.contains(&f))
    }

    pub(crate) fn error_fits(&mut self, err: &Ty, own: &Ty) -> bool {
        if let Some(fits) = self.variants_error_fits(err, own) {
            return fits;
        }
        if matches!(own, Ty::Builtin("Error", _)) || self.inf.unify(err, own) {
            return true;
        }
        let (Ty::Adt(own_def, _), Ty::Adt(err_def, _)) =
            (self.inf.resolve(own), self.inf.resolve(err))
        else {
            return false;
        };
        let err_name = self.def_name(err_def).to_string();
        matches!(&self.types.get(&own_def).map(|t| &t.shape), Some(Shape::Union(vs)) if vs.iter().any(|v| v.name == err_name))
    }

    pub(crate) fn check_unsafe(&mut self, span: Span) {
        let package = &self.res.modules[self.res.module_at(span.start)].package;
        let allowed = match package.is_empty() {
            true => self.opts.allow_unsafe,
            false => self.opts.unsafe_packages.contains(package),
        };
        if !allowed {
            self.error(span, Code::Unsafe, "this package doesn't allow `unsafe`: set `unsafe = true` in kavach.toml to use it (spec 6.4)");
        }
    }
}

impl Checker<'_> {
    /// A warning at `span`, unless it is in the standard library.
    pub(crate) fn warn(&mut self, span: Span, code: Code, message: &str) {
        // Warnings in a dependency are its authors' to fix (spec 10.12).
        let module = &self.res.modules[self.res.module_at(span.start)];
        if module.name.starts_with("std.") || !module.package.is_empty() {
            return;
        }
        self.warnings.push(crate::Diagnostic {
            code,
            message: message.to_string(),
            span,
        });
    }
}

impl Checker<'_> {
    /// `call catch handler` or `call catch e => handler` (spec 5.3).
    pub(crate) fn catch_expr(
        &mut self,
        expr: &Expr,
        binding: Option<&Ident>,
        handler: &Expr,
        expected: Option<&Ty>,
    ) -> Ty {
        let checked = self.checked_construction(expr, expected);
        match checked.unwrap_or_else(|| self.infer(expr, expected)) {
            Ty::Result(ok, err) => {
                if let Some(def) = binding.and_then(|b| self.decl.get(&b.span.start).copied()) {
                    self.locals.insert(def, *err);
                }
                self.check_expect(handler, &ok);
                *ok
            }
            t => {
                if t != Ty::Error {
                    self.warn(
                        expr.span,
                        Code::CanFail,
                        "`catch` does nothing here: this can't fail",
                    );
                }
                self.value(handler, None);
                t
            }
        }
    }

    /// `T(...)` under `try` or `catch`, for a record `T` with an invariant
    /// (spec 7.3): its type as a call that fails with an `InvariantError`
    /// when an invariant doesn't hold, recorded so code generation sees
    /// it; `None` for anything else.
    fn checked_construction(&mut self, expr: &Expr, expected: Option<&Ty>) -> Option<Ty> {
        let ExprKind::Call { callee, .. } = &expr.kind else {
            return None;
        };
        let ExprKind::Name(id) = &callee.kind else {
            return None;
        };
        let def = *self.res.uses.get(&id.span.start)?;
        if self.res.defs[def].kind == kavach_resolver::DefKind::Builtin {
            return self.checked_int_conversion(&id.name, expr, expected);
        }
        if !self.invariant_records.contains(&def) {
            return None;
        }
        let made = self.infer(expr, expected);
        let failing = Ty::Result(
            Box::new(made),
            Box::new(Ty::Builtin("InvariantError", Vec::new())),
        );
        self.expr_types.push((expr.span, failing.clone()));
        Some(failing)
    }
}
