// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Errors as values (spec 5): `try`, `fail`, `return`, and which error
//! types fit together; plus the `unsafe` opt-in (spec 6.4).

use crate::checker::Checker;
use crate::common_type::gives_none;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use std::collections::HashSet;

const STRING: Ty = Ty::Prim(Prim::String);

impl Checker<'_> {
    /// Type `t` of `e`, which must not be an unhandled failure (spec 5).
    pub(crate) fn handled(&mut self, e: &Expr, t: Ty) -> Ty {
        match t {
            Ty::Result(ok, _) if self.in_example => *ok,
            // `Int(text) + 1 catch 0`: the `catch` handles it (spec 1.8).
            Ty::Result(ok, err) if self.catching.takes(e.span, &err) => *ok,
            // The one error a call may leave unhandled: a failure there
            // is a panic with its message (spec 5.10).
            Ty::Result(ok, err) if matches!(*err, Ty::Builtin("MemoryError", _)) => {
                self.unhandled_memory.insert((e.span.start, e.span.end));
                *ok
            }
            Ty::Result(ok, _) => {
                let what = self.describe(e);
                // `xs.filter(x => valid(x))`: a lambda fails only through
                // its own `try` (spec 3.3).
                let in_lambda = self.ctx.as_ref().is_some_and(|c| c.name == "this lambda");
                let checked = self.sizes.checks.get(&(e.span.start, e.span.end));
                let message = if let Some((_, n, shown)) = checked {
                    let n = match self.inf.resolve_keep(n) {
                        Ty::Num(v) => v.to_string(),
                        other => self.show(&other),
                    };
                    let shown = shown.replace("{n}", &n);
                    format!(
                        "a value may not fit `{shown}`, so making one can fail: write `try {shown}(…)`, or handle the `SizeError` with `catch` (spec 2.9)"
                    )
                } else if self.sizes.fits.contains_key(&key(e.span)) {
                    let shown = self.show(&ok);
                    format!(
                        "a tensor may not fit `{shown}`, so making one can fail: write `try {shown}(…)`, or handle the `SizeError` with `catch` (spec 14.33)"
                    )
                } else if in_lambda {
                    format!(
                        "{what} can fail: write `try` before it to pass the error on from this lambda, which the call that takes the lambda then passes on (spec 3.3), or handle it here with `catch` or `match`"
                    )
                } else {
                    format!("{what} can fail: handle the error with `try`, `catch` or `match`")
                };
                self.error(e.span, Code::CanFail, message);
                *ok
            }
            t => t,
        }
    }

    pub(crate) fn fail(&mut self, e: &Expr, x: &Expr) -> Ty {
        let t = self.failing(e, x);
        self.check_secret_fail(x);
        t
    }

    fn failing(&mut self, e: &Expr, x: &Expr) -> Ty {
        match self
            .ctx
            .as_ref()
            .map(|c| (c.name.clone(), c.errors.clone()))
        {
            Some((_, Some(err))) => {
                self.lambda_failed = true;
                if matches!(err, Ty::Builtin("Error", _)) {
                    let t = self.value(x, None);
                    self.note_failed(&t);
                    self.fails_with(x, &t);
                } else {
                    self.check_expect(x, &err);
                    self.note_failed(&err);
                    let own = self.inf.resolve(&err);
                    if matches!(own, Ty::Union(_)) {
                        let at = (x.span.start, x.span.end);
                        self.unions.facts.errors.insert(at, (own, None));
                    }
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
                let told = self.errors.len();
                let given = self.check_expect(v, &ret);
                self.no_arrow_help(told, &ret, &given);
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
            self.unions.facts.contexts = true;
            self.check_expect(c, &STRING);
            self.check_secret_fail(c);
        }
        let checked = self.checked_construction(expr, None);
        let tried = checked.unwrap_or_else(|| self.infer(expr, None));
        self.note_unread(expr, context);
        let (ok, err) = match tried {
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
            Some(own) if self.error_joins(&err, &own, expr.span) => self.lambda_failed = true,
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
        self.check_secret_error(expr, "try");
        *ok
    }

    /// Whether the function being checked is a `gpu fn`, which can't fail
    /// at all: its own message says so (`gpu_walk.rs`).
    pub(crate) fn in_gpu_fn(&self) -> bool {
        self.current_fn.is_some_and(|f| self.gpu_fns.contains(&f))
    }

    /// Whether error type `err` is part of `own` (spec 5.2): the same type
    /// or the `Error` catch-all. A union of types' member is
    /// `error_joins`'; a variant with the type's name holds no such error.
    pub(crate) fn error_fits(&mut self, err: &Ty, own: &Ty) -> bool {
        if let Some(fits) = self.variants_error_fits(err, own) {
            return fits;
        }
        matches!(own, Ty::Builtin("Error", _)) || self.inf.unify(err, own)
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
        let operands = catch_operands(expr).iter().map(|o| key(o.span)).collect();
        self.catching.open.push((operands, None));
        let t = checked.unwrap_or_else(|| self.infer(expr, expected));
        let t = match (t, self.catching.open.pop().and_then(|(_, err)| err)) {
            (t @ Ty::Result(..), _) | (t, None) => t,
            (t, Some(err)) => Ty::Result(Box::new(t), Box::new(err)),
        };
        match t {
            Ty::Result(ok, err) => {
                if let Some(def) = binding.and_then(|b| self.decl.get(&b.span.start).copied()) {
                    self.locals.insert(def, *err);
                    self.flow_error(def, expr);
                }
                // A handler that gives `none` makes the whole optional, as
                // a branch does (spec 2.7, 5.3).
                let held = self.inf.resolve(&ok);
                if gives_none(handler) && !matches!(held, Ty::Optional(_) | Ty::Unit | Ty::Error) {
                    let lifted = Ty::Optional(Box::new(held));
                    self.check_expect(handler, &lifted);
                    return lifted;
                }
                // Another shape may come from the handler (spec 14.33).
                if self.is_tensor(&ok) {
                    self.check_expect(handler, &held);
                    let given = self.type_at(handler.type_span()).unwrap_or(held);
                    return self.common_numbers(&ok, &given);
                }
                self.check_expect(handler, &ok);
                self.note_unread_by(expr, handler);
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
        // `Tensor<T, dims: 2>(t)` and `Tensor<U>(t)` build no record from
        // its fields (spec 14.33).
        let at = key(expr.span);
        let cast = self.sizes.fits.contains_key(&at) || self.tensor_casts.contains(&at);
        if cast || made == Ty::Error {
            return Some(made);
        }
        let failing = Ty::Result(
            Box::new(made),
            Box::new(Ty::Builtin("InvariantError", Vec::new())),
        );
        self.expr_types.push((expr.span, failing.clone()));
        Some(failing)
    }
}

/// One `catch` being checked: the spans of its operands
/// (`catch_operands`), and the error of those that fail.
type OpenCatch = (HashSet<(u32, u32)>, Option<Ty>);

/// What the `catch`es being checked cover, innermost last.
#[derive(Default)]
pub(crate) struct Catching {
    pub(crate) open: Vec<OpenCatch>,
    /// Every failing operand a `catch` handles (`Checked::caught_operands`).
    pub(crate) operands: HashSet<(u32, u32)>,
    /// The type parameters a `fail` was given a value of
    /// (`errors_present.rs`).
    pub(crate) params: HashSet<kavach_resolver::DefId>,
}

impl Catching {
    /// Whether the innermost `catch` handles a failure with `err` at
    /// `span`: one of its operands, failing as any others do. Operands
    /// that fail with two error types are left to the usual error.
    pub(crate) fn takes(&mut self, span: Span, err: &Ty) -> bool {
        let Some((spans, seen)) = self.open.last_mut() else {
            return false;
        };
        if !spans.contains(&key(span)) || seen.as_ref().is_some_and(|s| s != err) {
            return false;
        }
        *seen = Some(err.clone());
        self.operands.insert(key(span));
        true
    }
}

fn key(s: Span) -> (u32, u32) {
    (s.start, s.end)
}

/// The operands a `catch` around `e` covers (spec 1.8): `catch` is the
/// loosest operator, so `count(p) + 1 catch 0` handles `count(p)`. They
/// are what operators, a field, an index or a method work on, down to
/// each call; a call's arguments are its own (5.3).
pub fn catch_operands(e: &Expr) -> Vec<&Expr> {
    let mut out = Vec::new();
    spine(e, &mut out);
    out.retain(|o| o.span != e.span);
    out
}

fn spine<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match &e.kind {
        ExprKind::Binary(_, l, r)
        | ExprKind::Index {
            base: l, index: r, ..
        } => {
            spine(l, out);
            spine(r, out);
        }
        ExprKind::Unary(_, x)
        | ExprKind::Is(x, _)
        | ExprKind::TupleField { base: x, .. }
        | ExprKind::Field { base: x, .. } => spine(x, out),
        ExprKind::Call { callee, .. } => {
            out.push(e);
            if let ExprKind::Field { base, .. } = &callee.kind {
                spine(base, out);
            }
        }
        _ => {}
    }
}
