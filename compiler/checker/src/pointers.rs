// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C's pointer syntax on `Ptr<T>` (spec 6.4): `*p`, `p[i]` and `p + n`,
//! the same operations as `p.read(0)`, `p.read(i)` and an address `n`
//! values on. Only inside `unsafe`.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    /// `what` works on raw memory: only inside `unsafe { … }` (spec 6.4).
    pub(crate) fn need_unsafe(&mut self, what: &str, span: Span) {
        if self.in_unsafe == 0 {
            self.error(
                span,
                Code::Unsafe,
                format!("{what} works on raw memory: use it inside `unsafe {{ … }}` (spec 6.4)"),
            );
        }
    }

    /// `*p`: the value pointer `p` points at.
    pub(crate) fn deref(&mut self, x: &Expr) -> Ty {
        let t = self.value(x, None);
        match self.inf.resolve(&t) {
            Ty::Builtin("Ptr", args) => {
                self.need_unsafe("`*p`", x.span);
                args.first().cloned().unwrap_or(Ty::Error)
            }
            Ty::Error => Ty::Error,
            other => {
                let shown = self.show(&other);
                self.error(
                    x.span,
                    Code::TypeMismatch,
                    format!("`*` reads through a pointer, and this is `{shown}`"),
                );
                Ty::Error
            }
        }
    }

    /// `p[i]` on pointer type `args` (`Ptr<T>`): the `i`th `T`.
    pub(crate) fn ptr_item(&mut self, args: &[Ty], index: &Expr, span: Span) -> Ty {
        self.need_unsafe("`p[i]`", span);
        self.check_expect(index, &Ty::Prim(Prim::Int));
        args.first().cloned().unwrap_or(Ty::Error)
    }

    /// `p + n` and `p - n` when `lt`, the left side's type, is a pointer:
    /// a pointer of the same type. `None` when it isn't one.
    pub(crate) fn ptr_offset(&mut self, op: BinaryOp, lt: &Ty, r: &Expr, span: Span) -> Option<Ty> {
        let Ty::Builtin("Ptr", _) = self.inf.resolve(lt) else {
            return None;
        };
        if !matches!(op, BinaryOp::Add | BinaryOp::Sub) {
            return None;
        }
        self.need_unsafe("`p + n`", span);
        self.check_expect(r, &Ty::Prim(Prim::Int));
        Some(self.inf.resolve(lt))
    }

    /// `p.cast<U>()`: the same address as a `Ptr<U>`, where `U` is a type
    /// a `Ptr` may point at (spec 6.4).
    pub(crate) fn ptr_cast(&mut self, generics: &[TypeExpr], args: &[Arg], span: Span) -> Ty {
        self.need_unsafe("`.cast` of a `Ptr`", span);
        if !args.is_empty() {
            self.error(
                span,
                Code::Arguments,
                "`cast` takes no arguments: `p.cast<UInt8>()`",
            );
        }
        let [g] = generics else {
            self.error(
                span,
                Code::Check,
                "write the type to point at: `p.cast<UInt8>()`",
            );
            return Ty::Error;
        };
        let u = self.lower(g, None);
        self.ptr_checks.push((u.clone(), g.span));
        Ty::Builtin("Ptr", vec![u])
    }

    /// Inside `unsafe` the resolver leaves `a[i] = v` to here: through a
    /// `Ptr` it writes memory, so `p` itself needn't change; any other
    /// index changes its variable, which must be a `let` (spec 1.4, 6.4).
    pub(crate) fn check_unsafe_index_target(&mut self, target: &Expr) {
        let ExprKind::Index { base, .. } = &target.kind else {
            return;
        };
        if self.in_unsafe == 0 {
            return;
        }
        if self.through_pointer(base) {
            return;
        }
        let root = base.whole();
        if matches!(root.kind, ExprKind::SelfValue) && !self.self_is_var() {
            self.error(
                root.span,
                Code::CannotChange,
                "`self` can't change: mark the method `inout self`, or return an updated copy with `with` (spec 2.5)",
            );
        }
        let ExprKind::Name(id) = &root.kind else {
            return;
        };
        let kind = self
            .res
            .uses
            .get(&id.span.start)
            .map(|d| self.res.defs[*d].kind);
        let why = match kind {
            Some(kavach_resolver::DefKind::Local { mutable: false }) => {
                "is a `const`, so it can't change: declare it with `let`"
            }
            Some(kavach_resolver::DefKind::Param) => {
                "is a parameter, so it can't change: copy it into a `let` first, or make it `inout` to change the caller's value (spec 3.9)"
            }
            _ => return,
        };
        self.error(
            root.span,
            Code::CannotChange,
            format!("`{}` {why}", id.name),
        );
    }

    /// Whether the place `e` is in the memory a pointer points at (`p[0]`
    /// or a part of it), or `e` is a pointer, as `p` in `p[0]`.
    pub(crate) fn through_pointer(&self, e: &Expr) -> bool {
        let found = self.expr_types.iter().rev().find(|(s, _)| *s == e.span);
        if found.is_some_and(|(_, t)| matches!(self.inf.resolve(t), Ty::Builtin("Ptr", _))) {
            return true;
        }
        match &e.kind {
            ExprKind::Field { base, .. }
            | ExprKind::TupleField { base, .. }
            | ExprKind::Index { base, .. } => self.through_pointer(base),
            ExprKind::Unary(UnaryOp::Deref, _) => true,
            _ => false,
        }
    }
}
