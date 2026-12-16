// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values of `partial` types in native code (spec 2.24): a record named
//! `kavach_kir::PARTIAL` and the mask of the fields that can be cleared,
//! each field a `T?`, and a last field, `kavach_kir::GIVEN`, the mask of
//! the fields given a value or cleared. A field left out holds `none`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::Made;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FieldShape, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The name of an anonymous record of `fields` marked `made`, adding
    /// the mask field when it is a `partial` one.
    pub(crate) fn partial_fields(&self, fields: &mut Vec<FieldShape>, made: &Made) -> String {
        if !made.is_partial() {
            return String::new();
        }
        let clearable = (fields.iter().enumerate())
            .filter(|(i, f)| *i < 64 && made.can_clear(&f.name))
            .fold(0u64, |m, (i, _)| m | 1 << i);
        fields.push(FieldShape {
            name: kavach_kir::GIVEN.to_string(),
            ty: Type::I64,
            secret: false,
            json: Vec::new(),
        });
        format!("{}{clearable}", kavach_kir::PARTIAL)
    }

    /// The index of the mask field, when `ty` is a `partial` record.
    pub(crate) fn given_index(&self, ty: Type) -> Option<u32> {
        match self.shapes.shape(ty) {
            Some(Shape::Record { name, fields, .. }) if kavach_kir::is_partial(name) => {
                Some(fields.len() as u32 - 1)
            }
            _ => None,
        }
    }

    /// The mask of a `partial` literal `e`'s fields written in it.
    pub(crate) fn literal_given(&self, e: &ast::Expr, ty: Type) -> Option<i128> {
        let written: &[(ast::Ident, ast::Expr)] = match &e.kind {
            ast::ExprKind::AnonRecord(written) => written,
            // `()`: none given.
            ast::ExprKind::Tuple(items) if items.is_empty() => &[],
            _ => return None,
        };
        let Some(Shape::Record { fields, .. }) = self.shapes.shape(ty) else {
            return None;
        };
        let given = (fields.iter().enumerate())
            .filter(|(i, f)| *i < 63 && written.iter().any(|(n, _)| n.name == f.name))
            .fold(0i128, |m, (i, _)| m | 1 << i);
        Some(given)
    }

    /// `record` with field `index` marked given, when it is a `partial`
    /// record: `changes.nick = v` and `changes with { nick: v }`.
    pub(crate) fn mark_given(&mut self, record: ir::Expr, index: u32, line: u32) -> ir::Expr {
        let ty = record.ty;
        let Some(at) = self.given_index(ty).filter(|at| *at != index && index < 63) else {
            return record;
        };
        let held = self.new_local(ty);
        let mask = self.given_of(held, at, line);
        let bit = self.at(K::Int(1i128 << index), Type::I64, line);
        let marked = K::Binary(BinOp::BitOr, Box::new(mask), Box::new(bit));
        let marked = self.at(marked, Type::I64, line);
        let set = K::SetField(Box::new(self.local_expr(held, line)), at, Box::new(marked));
        let set = self.at(set, ty, line);
        let block = Block {
            stmts: vec![Stmt::Let(held, record)],
            value: Some(Box::new(set)),
        };
        self.at(K::Block(block), ty, line)
    }

    /// The mask field `at` of the `partial` record in local `held`.
    fn given_of(&self, held: ir::Local, at: u32, line: u32) -> ir::Expr {
        let read = K::GetField(Box::new(self.local_expr(held, line)), at);
        self.at(read, Type::I64, line)
    }

    /// Whether bit `index` of `mask` is set.
    fn bit_set(&self, mask: ir::Expr, index: usize, line: u32) -> ir::Expr {
        let bit = self.at(K::Int(1i128 << index), Type::I64, line);
        let and = self.at(
            K::Binary(BinOp::BitAnd, Box::new(mask), Box::new(bit)),
            Type::I64,
            line,
        );
        let zero = self.at(K::Int(0), Type::I64, line);
        self.at(
            K::Binary(BinOp::Ne, Box::new(and), Box::new(zero)),
            Type::Bool,
            line,
        )
    }

    /// `changes.has(nick)`: whether the field was given or cleared.
    pub(crate) fn has_call(
        &mut self,
        base: &'a ast::Expr,
        args: &'a [ast::Arg],
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let value = self.expr(base)?;
        let (Some(at), [arg]) = (self.given_index(value.ty), args) else {
            return Err(self.unsupported("`has` here", span));
        };
        let ast::ExprKind::Name(field) = &arg.value.kind else {
            return Err(self.unsupported("`has` here", span));
        };
        let (index, _) = self.field_index(value.ty, &field.name, span)?;
        let mask = self.at(K::GetField(Box::new(value), at), Type::I64, line);
        Ok(self.bit_set(mask, index as usize, line))
    }

    /// `x with changes`: a copy of `x` with each field `changes` gave a
    /// value or cleared, its invariants checked again (spec 7.3).
    pub(crate) fn with_changes(
        &mut self,
        base: &'a ast::Expr,
        changes: &'a ast::Expr,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let (x, c) = (self.expr(base)?, self.expr(changes)?);
        let (xt, ct) = (x.ty, c.ty);
        let (Some(at), Some(Shape::Record { fields, .. })) =
            (self.given_index(ct), self.shapes.shape(ct).cloned())
        else {
            return Err(self.unsupported("`with` of this value", span));
        };
        let (held, given) = (self.new_local(xt), self.new_local(ct));
        let mut value = self.local_expr(held, line);
        for (i, f) in fields.iter().enumerate().take(at as usize) {
            let (index, field_ty) = self.field_index(xt, &f.name, span)?;
            let mask = self.given_of(given, at, line);
            let test = self.bit_set(mask, i, line);
            let read = K::GetField(Box::new(self.local_expr(given, line)), i as u32);
            let mut new = self.at(read, f.ty, line);
            // A field that isn't optional in `x` is never cleared.
            if field_ty != f.ty {
                new = self.at(K::Unwrap(Box::new(new)), field_ty, line);
            }
            let old = K::GetField(Box::new(self.local_expr(held, line)), index);
            let old = self.at(old, field_ty, line);
            let one = |v: ir::Expr| Block {
                stmts: Vec::new(),
                value: Some(Box::new(v)),
            };
            let chosen = self.at(K::If(Box::new(test), one(new), one(old)), field_ty, line);
            value = self.at(
                K::SetField(Box::new(value), index, Box::new(chosen)),
                xt,
                line,
            );
        }
        let block = Block {
            stmts: vec![Stmt::Let(held, x), Stmt::Let(given, c)],
            value: Some(Box::new(value)),
        };
        let value = self.at(K::Block(block), xt, line);
        self.note_type_at(span);
        self.with_invariants(value)
    }

    /// The mask of `u.without(…)` or `u.only(…)` on a `partial` value in
    /// local `src`, of type `from`: each kept field's bit moved to its
    /// place among the fields `kept`.
    pub(crate) fn kept_given(
        &mut self,
        src: ir::Local,
        from: Type,
        kept: &[FieldShape],
        line: u32,
    ) -> ir::Expr {
        let mut mask = self.at(K::Int(0), Type::I64, line);
        let (Some(at), Some(Shape::Record { fields, .. })) =
            (self.given_index(from), self.shapes.shape(from).cloned())
        else {
            return mask;
        };
        let kept = kept.iter().filter(|f| f.name != kavach_kir::GIVEN);
        for (j, f) in kept.enumerate().filter(|(j, _)| *j < 63) {
            let Some(i) = fields.iter().position(|g| g.name == f.name) else {
                continue;
            };
            let old = self.given_of(src, at, line);
            let set = self.bit_set(old, i, line);
            let bit = |c: &Self, n: i128| c.at(K::Int(n), Type::I64, line);
            let one = |v: ir::Expr| Block {
                stmts: Vec::new(),
                value: Some(Box::new(v)),
            };
            let (yes, no) = (bit(self, 1i128 << j), bit(self, 0));
            let part = self.at(K::If(Box::new(set), one(yes), one(no)), Type::I64, line);
            mask = self.at(
                K::Binary(BinOp::BitOr, Box::new(mask), Box::new(part)),
                Type::I64,
                line,
            );
        }
        mask
    }
}
