// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Messages about a value that doesn't fit where it is used, and the
//! small helpers they share (split from `checker.rs`).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind};

impl Checker<'_> {
    pub(crate) fn mismatch(&mut self, e: &Expr, expected: &Ty, actual: &Ty) {
        if let Some(message) = self.sized_mismatch(expected, actual) {
            return self.error(e.span, Code::CanFail, message);
        }
        if let Some((code, message)) = self.frozen_mismatch(e, expected, actual) {
            return self.error(e.span, code, message);
        }
        if let Some(message) = self.variants_mismatch(expected, actual) {
            return self.error(e.span, Code::TypeMismatch, message);
        }
        let (want, got) = (self.show(expected), self.show(actual));
        let (we, ga) = (self.inf.resolve(expected), self.inf.resolve(actual));
        if let Some(message) = self.whole_literal_mismatch(e, &we, &ga) {
            return self.error(e.span, Code::TypeMismatch, message);
        }
        let (code, message) = match (&we, &ga, &e.kind) {
            (_, _, ExprKind::None) => (
                Code::TypeMismatch,
                format!(
                    "`{want}` can't hold `none`: write `{want}?` for a value that may be missing"
                ),
            ),
            (Ty::Prim(p), Ty::Prim(q), _) if p.is_numeric() && q.is_numeric() => (
                Code::TypeMismatch,
                format!(
                    "there are no implicit number conversions: expected `{want}`, found `{got}`; convert with `{want}(…)`"
                ),
            ),
            (_, Ty::Unit, _) => (
                Code::NoValue,
                format!("expected `{want}`, but this returns nothing"),
            ),
            (Ty::Fn(_, w, _), Ty::Fn(_, g, _), _)
                if matches!(**g, Ty::Result(..)) && !matches!(**w, Ty::Result(..)) =>
            {
                (
                    Code::CanFail,
                    format!(
                        "`{got}` can fail, so it doesn't fit `{want}`: handle the error inside it, or write `! ErrorType` in the function type (spec 3.4)"
                    ),
                )
            }
            (Ty::Builtin(a, x), Ty::Builtin(b, y), _)
                if *a == "Shared"
                    && *b == "Shared"
                    && matches!(x.first(), Some(Ty::Optional(t)) if Some(&**t) == y.first()) =>
            {
                (
                    Code::CannotChange,
                    format!(
                        "expected `{want}`, found `{got}`: every copy of a `Shared` sees one value, so its type can't change; make it as `{want}` from the start"
                    ),
                )
            }
            // A whole record doesn't fit a shape made from it (2.24).
            (Ty::Anon(fs, made), Ty::Adt(d, _), _)
                if made.0.as_ref().is_some_and(|m| m.record == Some(*d)) =>
            {
                (
                    Code::TypeMismatch,
                    self.whole_record(e, *d, fs, &want, &got),
                )
            }
            (Ty::List(_), Ty::Builtin("Stream", _), _) => (
                Code::TypeMismatch,
                format!(
                    "a `{got}` is not a list: write `.to_list()` to keep all of it in memory (spec 2.22)"
                ),
            ),
            _ if self.only_limits_differ(&we, &ga) => (
                Code::Capability,
                format!(
                    "expected `{want}`, found `{got}`: the `uses` limits of the functions in them don't fit, as a function may use only what its type's `uses` lists (spec 3.4)"
                ),
            ),
            _ => (
                Code::TypeMismatch,
                format!("expected `{want}`, found `{got}`"),
            ),
        };
        // An `Unknown` fits nowhere else until its type is checked (2.23).
        let message = message + &self.unknown_help(&ga, e, &want, "…");
        self.error(e.span, code, message);
    }

    /// Whether `expected` and `actual` are one type but for the `uses`
    /// limits of functions in them.
    fn only_limits_differ(&self, expected: &Ty, actual: &Ty) -> bool {
        (self.has_limit(expected) || self.has_limit(actual))
            && self.inf.clone().unify(actual, expected)
            && !self.limits_fit(actual, expected, crate::fits::Way::Out)
    }

    /// Whether `ty` carries no value worth keeping. A number literal's
    /// type, still open, is a value (spec 3.1, 3.7); only a type nothing
    /// has said anything about yet is not.
    pub(crate) fn is_nothing(&self, ty: &Ty) -> bool {
        match self.inf.shallow(ty) {
            Ty::Unit | Ty::Never | Ty::Error => true,
            Ty::Var(v) => self.inf.kind(v) == crate::infer::VarKind::Any,
            _ => false,
        }
    }

    /// `the call to add`-style description of an expression, for messages.
    pub(crate) fn describe(&self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Name(id) => format!("`{}`", id.name),
                ExprKind::Field { name, .. } => format!("`{}`", name.name),
                _ => "this call".to_string(),
            },
            _ => "this".to_string(),
        }
    }
}
