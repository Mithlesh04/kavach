// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range held in a value (spec 2.2): `const r = 0..5`, a list of ranges,
//! a lambda's parameter. It is the hidden record `<range>`
//! (`kavach_kir::RANGE`): its start, its end and whether it is inclusive,
//! as written, which the runtime prints, compares and hashes as the
//! interpreter does. A `for` over it counts (`range_for`); the list methods
//! read it as the list of its numbers, built here (`lower_range.rs`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FieldShape, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The record type of a range of numbers of type `item`.
    pub(crate) fn range_type(&mut self, item: Type) -> Type {
        let field = |name: &str, ty| FieldShape {
            name: name.to_string(),
            ty,
            secret: false,
            json: Vec::new(),
        };
        self.shapes_intern(Shape::Record {
            name: kavach_kir::RANGE.to_string(),
            fields: vec![
                field("start", item),
                field("end", item),
                field("inclusive", Type::Bool),
            ],
            drop: false,
            columns: false,
        })
    }

    /// The type of the numbers of range type `ty`, when it is one.
    pub(crate) fn range_item(&self, ty: Type) -> Option<Type> {
        match self.shapes.shape(ty) {
            Some(Shape::Record { name, fields, .. }) if name == kavach_kir::RANGE => {
                Some(fields[0].ty)
            }
            _ => None,
        }
    }

    /// The range `lo..hi` (`lo..=hi` when `inclusive`) as a value of range
    /// type `ty`.
    pub(crate) fn range_value(
        &mut self,
        lo: &'a ast::Expr,
        hi: &'a ast::Expr,
        inclusive: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(item) = self.range_item(ty) else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let (start, end) = (self.expr(lo)?, self.expr(hi)?);
        let fields = vec![
            self.coerce(start, item)?,
            self.coerce(end, item)?,
            self.at(K::Bool(inclusive), Type::Bool, line),
        ];
        Ok(self.at(K::Record { variant: 0, fields }, ty, line))
    }

    /// `e`, a range held in a value that a list method reads (the checker's
    /// `range_lists`), as the list of its numbers, of list type `ty`.
    pub(crate) fn range_read_as_list(
        &mut self,
        e: &'a ast::Expr,
        ty: Type,
    ) -> Option<Lowered<ir::Expr>> {
        if !self.c.range_lists.contains(&(e.span.start, e.span.end)) {
            return None;
        }
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return None;
        };
        let range_ty = self.range_type(item);
        Some(
            self.expr_as(e, range_ty)
                .and_then(|range| self.range_as_list(range, ty, self.wide_bytes(e))),
        )
    }

    /// The list of the numbers of `range`, a range value, of list type
    /// `list`: `{ let r = range; if r.inclusive { r.start..=r.end } else
    /// { r.start..r.end } }`, each built as `lower_range.rs` builds one.
    /// `wide` is what `wide_bytes` gives for the range.
    pub(crate) fn range_as_list(
        &mut self,
        range: ir::Expr,
        list: Type,
        wide: Option<usize>,
    ) -> Lowered<ir::Expr> {
        let line = range.line;
        let Some(item) = self.range_item(range.ty) else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let held = self.new_local(range.ty);
        let part = |me: &Self, i: u32, ty: Type| {
            me.at(
                K::GetField(Box::new(me.local_expr(held, line)), i),
                ty,
                line,
            )
        };
        let built = |me: &mut Self, inclusive: bool| -> Lowered<Block> {
            let (start, end) = (part(me, 0, item), part(me, 1, item));
            let value = me.range_list_of(start, end, inclusive, list, wide, line)?;
            Ok(Block {
                stmts: Vec::new(),
                value: Some(Box::new(value)),
            })
        };
        let (with_end, without_end) = (built(self, true)?, built(self, false)?);
        let choose = K::If(Box::new(part(self, 2, Type::Bool)), with_end, without_end);
        Ok(self.at(
            K::Block(Block {
                stmts: vec![Stmt::Let(held, range)],
                value: Some(Box::new(self.at(choose, list, line))),
            }),
            list,
            line,
        ))
    }
    /// `for i in r`, with `r` a range held in a value, of numbers up to 64
    /// bits: it counts, and makes no list of them. A range with a number
    /// in it has a last one, so it goes up to that:
    /// `if r.inclusive { r.start <= r.end } else { r.start < r.end }` and
    /// then `r.start..=if r.inclusive { r.end } else { r.end - 1 }`.
    pub(crate) fn range_for(
        &mut self,
        var: ir::Local,
        range: ir::Expr,
        item: Type,
        body: Block,
        out: &mut Vec<Stmt>,
    ) {
        let (line, held) = (range.line, self.new_local(range.ty));
        out.push(Stmt::Let(held, range));
        let part = |i: u32, ty| {
            let whole = Box::new(self.local_expr(held, line));
            self.at(K::GetField(whole, i), ty, line)
        };
        let (start, end) = (|| part(0, item), || part(1, item));
        let by_end = |with: ir::Expr, without: ir::Expr| {
            let ty = with.ty;
            let block = |value| Block {
                stmts: Vec::new(),
                value: Some(Box::new(value)),
            };
            let inclusive = Box::new(part(2, Type::Bool));
            self.at(K::If(inclusive, block(with), block(without)), ty, line)
        };
        let two = |op, a, b, ty| self.at(K::Binary(op, Box::new(a), Box::new(b)), ty, line);
        let any = by_end(
            two(BinOp::Le, start(), end(), Type::Bool),
            two(BinOp::Lt, start(), end(), Type::Bool),
        );
        let one = self.at(K::Int(1), item, line);
        let last = by_end(end(), two(BinOp::Sub, end(), one, item));
        let count = Block {
            stmts: vec![Stmt::ForRange {
                var,
                start: start(),
                end: last,
                inclusive: true,
                body,
            }],
            value: None,
        };
        let counted = K::If(Box::new(any), count, Block::default());
        out.push(Stmt::Expr(self.at(counted, Type::Unit, line)));
    }
}
