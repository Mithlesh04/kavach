// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Columns` (spec 2.26): a record type whose lists keep it field by
//! field. Only a record of plain fields can be one, written where it is
//! declared, and never with `Drop`.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, TypeBody, TypeDecl, TypeExpr, TypeKind};

impl Checker<'_> {
    /// Checks type `t`, whose shape is `shape`, when it says `Columns`.
    pub(crate) fn check_columns(&mut self, t: &TypeDecl, shape: &Shape) {
        let Some(marker) = t.implements.iter().find(|i| named(i, "Columns")) else {
            return;
        };
        let name = &t.name.name;
        if t.implements.iter().any(|i| named(i, "Drop")) {
            self.error(
                marker.span,
                Code::TypeMismatch,
                format!("`{name}` can't be both `Columns` and `Drop`: each value of a `Drop` type is an object of its own (spec 2.26)"),
            );
        }
        let (Shape::Record(fields), TypeBody::Record(r)) = (shape, &t.body) else {
            self.error(
                marker.span,
                Code::TypeMismatch,
                format!("only a record can be `Columns`: `{name}` is not one (spec 2.26)"),
            );
            return;
        };
        for (f, written) in fields.iter().zip(&r.fields) {
            if !plain(&f.ty) {
                let shown = self.show(&f.ty);
                self.error(
                    written.ty.span,
                    Code::TypeMismatch,
                    format!("a field of a `Columns` record is a number, `Bool` or `Char`: `{}` is a `{shown}` (spec 2.26)", f.name),
                );
            }
        }
    }

    /// `extend T: Columns` is an error: the layout is written where the
    /// type is declared, so every module keeps its lists the same way.
    pub(crate) fn columns_in_extend(&mut self, implements: &[TypeExpr]) {
        for i in implements.iter().filter(|i| named(i, "Columns")) {
            self.error(
                i.span,
                Code::WrongPlace,
                "`Columns` is written where the type is declared, not in an `extend` (spec 2.26)",
            );
        }
    }
}

/// Whether `t` names the prelude's interface `name`.
fn named(t: &TypeExpr, name: &str) -> bool {
    matches!(&t.kind, TypeKind::Named { path, .. }
        if path.segments.len() == 1 && path.segments[0].name == name)
}

/// A value a list keeps in place: a number other than `Decimal` and
/// `BigInt`, a `Bool` or a `Char`.
fn plain(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_numeric() && !p.is_decimal() && *p != Prim::BigInt
        || matches!(p, Prim::Bool | Prim::Char))
}
