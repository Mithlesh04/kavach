// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if` and `for` items in a list literal (spec 2.2), lowered to plain
//! appends: an empty list, then a `push` for each item. An item `if` is
//! a statement `if`, and an item `for` a `for` loop, whose bodies push
//! their last expression's items.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, ExprKind, StmtKind};
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

/// A body's place in the source: its span's start and end.
type Key = (u32, u32);

impl<'a> Lowerer<'a> {
    /// `[a, if c { b }, for x in xs { f(x) }]` of list type `ty`.
    pub(crate) fn list_of(
        &mut self,
        items: &'a [ast::Expr],
        ty: Type,
        span: ast::Span,
    ) -> Lowered<K> {
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return Err(self.unsupported("this list", span));
        };
        let line = self.line(span);
        let list = self.new_local(ty);
        let empty = ir::Expr {
            kind: K::List(Vec::new()),
            ty,
            line,
        };
        let mut b = Block {
            stmts: vec![Stmt::Let(list, empty)],
            value: None,
        };
        for x in items {
            self.items_into(x, (list, item), &mut b.stmts)?;
        }
        b.value = Some(Box::new(self.local_expr(list, line)));
        Ok(K::Block(b))
    }

    /// Pushes the items `e` gives onto local `to.0`, of item type `to.1`.
    fn items_into(
        &mut self,
        e: &'a ast::Expr,
        to: (Local, Type),
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let before = self.item_bodies.len();
        match &e.kind {
            ExprKind::ItemsFor {
                pattern,
                iter,
                body,
            } => {
                self.item_bodies.push((key(body), to));
                let lowered =
                    self.labeled_loop(&None, out, |l, out| l.for_loop(pattern, iter, body, out));
                self.item_bodies.truncate(before);
                lowered
            }
            ExprKind::If { .. } | ExprKind::IfLet { .. } => {
                self.note_branches(e, to);
                let lowered = self.branching(e, false);
                self.item_bodies.truncate(before);
                out.push(Stmt::Expr(lowered?));
                Ok(())
            }
            ExprKind::NoItem => Ok(()),
            ExprKind::Content(parts) => self.content_into(e, parts, to, out),
            _ => {
                let v = self.expr(e)?;
                let v = self.coerce(v, to.1)?;
                out.extend(self.push_to(to.0, v).stmts);
                Ok(())
            }
        }
    }

    /// Notes the branches of item `if` `e`, and of each `else if`, as
    /// item bodies.
    fn note_branches(&mut self, e: &'a ast::Expr, to: (Local, Type)) {
        let (ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        }) = &e.kind
        else {
            return;
        };
        self.item_bodies.push((key(then), to));
        if let Some(o) = otherwise {
            match &o.kind {
                ExprKind::Block(b) => self.item_bodies.push((key(b), to)),
                _ => self.note_branches(o, to),
            }
        }
    }

    /// Lowers block `b` into `out` when it is an item body, its last
    /// expression giving items; false when it is not one.
    pub(crate) fn item_block(&mut self, b: &'a ast::Block, out: &mut Block) -> Lowered<bool> {
        let found = self.item_bodies.iter().rev().find(|(k, _)| *k == key(b));
        let Some(&(_, to)) = found else {
            return Ok(false);
        };
        let Some((last, init)) = b.stmts.split_last() else {
            return Ok(true);
        };
        for s in init {
            self.stmt(s, &mut out.stmts)?;
        }
        match &last.kind {
            StmtKind::Expr(e) => self.items_into(e, to, &mut out.stmts)?,
            _ => self.stmt(last, &mut out.stmts)?,
        }
        Ok(true)
    }
}

fn key(b: &ast::Block) -> Key {
    (b.span.start, b.span.end)
}
