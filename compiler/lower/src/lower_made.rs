// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values of types made from other types (spec 2.24): `u.without(a)` and
//! `u.only(a)` as a new anonymous record of the fields kept, and the
//! default value of a field left out of a literal of such a type.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_ast::{ItemKind, TypeBody};
use kavach_checker::Ty;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};
use kavach_resolver::DefId;

impl<'a> Lowerer<'a> {
    /// Anonymous record literal `e`, with fields `fs`, of type `ty`; `()`
    /// where a `partial` type is wanted has none (spec 2.14, 2.24).
    pub(crate) fn anon_record(
        &mut self,
        e: &'a ast::Expr,
        fs: &'a [(ast::Ident, ast::Expr)],
        ty: Type,
    ) -> Lowered<K> {
        // The shape's fields are in the order shown (spec 2.14); build in
        // that order.
        let Some(Shape::Record { fields, .. }) = self.shapes.shape(ty).cloned() else {
            return Err(self.unsupported("this record here", e.span));
        };
        let (mut exprs, mut written, mut acts) = (Vec::new(), Vec::new(), Vec::new());
        for f in &fields {
            // A field left out takes its default (spec 2.24).
            let Some(at) = fs.iter().position(|(n, _)| n.name == f.name) else {
                let v = self.made_default(e, &f.name, f.ty)?;
                written.push(None);
                acts.push(crate::lower_order::may_act(&v));
                exprs.push(self.coerce(v, f.ty)?);
                continue;
            };
            let v = self.expr(&fs[at].1)?;
            written.push(Some(at));
            acts.push(crate::lower_order::may_act(&v));
            exprs.push(self.coerce(v, f.ty)?);
        }
        // Worked out as written (spec 3.10).
        self.in_written_order(&mut exprs, &written, &acts);
        Ok(K::Record {
            variant: 0,
            fields: exprs,
        })
    }

    /// `base.without(…)` or `base.only(…)`, of type `ty`: `base` once,
    /// then each kept field read from it, in the new shape's order.
    pub(crate) fn made_call(
        &mut self,
        base: &'a ast::Expr,
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let value = self.expr(base)?;
        let Some(Shape::Record { fields, .. }) = self.shapes.shape(ty).cloned() else {
            return Err(self.unsupported("this record here", span));
        };
        let src = self.new_local(value.ty);
        let mut kept = Vec::new();
        for f in &fields {
            // A `partial` value's mask, its bits moved (spec 2.24).
            if f.name == kavach_kir::GIVEN {
                kept.push(self.kept_given(src, value.ty, &fields, line));
                continue;
            }
            let (index, field_ty) = self.field_index(value.ty, &f.name, span)?;
            let read = K::GetField(Box::new(self.local_expr(src, line)), index);
            let read = self.at(read, field_ty, line);
            kept.push(self.coerce(read, f.ty)?);
        }
        let record = self.at(
            K::Record {
                variant: 0,
                fields: kept,
            },
            ty,
            line,
        );
        let block = Block {
            stmts: vec![Stmt::Let(src, value)],
            value: Some(Box::new(record)),
        };
        Ok(self.at(K::Block(block), ty, line))
    }

    /// The default value of field `name`, of KIR type `ty`, left out of
    /// the anonymous record literal `e` whose type was made from a record
    /// (spec 2.24), or `none` for a field written `note?: String` (2.14).
    pub(crate) fn made_default(
        &mut self,
        e: &ast::Expr,
        name: &str,
        ty: Type,
    ) -> Lowered<ir::Expr> {
        let made = match self.c.expr_types.get(&(e.span.start, e.span.end)) {
            Some(Ty::Anon(_, made)) => made.clone(),
            _ => Default::default(),
        };
        // A `partial` literal: the fields written are given (2.24).
        if made.is_partial() {
            let c = self.c;
            let literal = self.kir_type(&c.expr_types[&(e.span.start, e.span.end)], e.span)?;
            let line = self.line(e.span);
            return Ok(match (name, self.literal_given(e, literal)) {
                (kavach_kir::GIVEN, Some(mask)) => self.at(K::Int(mask), Type::I64, line),
                _ => self.at(K::None, ty, line),
            });
        }
        let Some(def) = made.0.and_then(|m| m.record) else {
            let line = self.line(e.span);
            return Ok(self.at(K::None, ty, line));
        };
        let c = self.c;
        let decl_span = c.resolution.defs[def].span;
        let default = c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Type(t) if Some(t.name.span) == decl_span => match &t.body {
                TypeBody::Record(r) => r
                    .fields
                    .iter()
                    .find(|f| f.name.name == name)?
                    .default
                    .as_ref(),
                _ => None,
            },
            _ => None,
        });
        match default {
            Some(d) => self.field_default(def, d, Type::Unit),
            None => Ok(self.at(K::None, ty, self.line(e.span))),
        }
    }

    /// The record a type made with `without` or `only` was made from, when
    /// `record` is the KIR type of one written in the program (spec 2.24).
    pub(crate) fn made_record_of(&mut self, record: Type) -> Option<DefId> {
        let c = self.c;
        for (at, ty) in &c.made.types {
            let Ty::Anon(_, made) = ty else {
                continue;
            };
            let span = ast::Span {
                start: at.0,
                end: at.1,
            };
            if let Some(def) = made.0.as_ref().and_then(|m| m.record)
                && !made.is_partial()
                && self.kir_type(ty, span).ok() == Some(record)
            {
                return Some(def);
            }
        }
        None
    }
}
