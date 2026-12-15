// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs.pop()`, `xs.remove(at)` and `xs.remove_many(places)` (spec 2.2,
//! 14.2): the methods that take items out of a list and give them back.
//! What is taken is read, then the shorter list stored in its place.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `xs.pop()`: the last item (`none` for an empty list), and `xs` cut
    /// to the items before it, in place when nothing else holds it. `None`
    /// when `base` is not a list.
    pub(crate) fn list_pop(
        &mut self,
        base: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let typed = self.c.expr_types.get(&(base.span.start, base.span.end));
        if !matches!(typed, Some(kavach_checker::Ty::List(_))) {
            return Ok(None);
        }
        // `rows[pick()].pop()`: the place's keys once (spec 3.10).
        let mut stmts = Vec::new();
        let held = self.hold_keys(base, &mut stmts)?;
        let popped = self.list_pop_held(base, ty, line, stmts);
        self.release(held);
        popped.map(Some)
    }

    /// `list_pop`, the keys of `base` held by `stmts`.
    fn list_pop_held(
        &mut self,
        base: &'a ast::Expr,
        ty: Type,
        line: u32,
        mut stmts: Vec<Stmt>,
    ) -> Lowered<ir::Expr> {
        let list = self.expr(base)?;
        let list_ty = list.ty;
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let (len, item) = (self.new_local(Type::I64), self.new_local(ty));
        let last = at(K::Rt(RtOp::ListLast, vec![self.expr(base)?]), ty);
        let one = at(K::Int(1), Type::I64);
        let keep = at(
            K::Binary(
                ir::BinOp::Sub,
                Box::new(self.local_expr(len, line)),
                Box::new(one),
            ),
            Type::I64,
        );
        let cut = at(
            K::Rt(RtOp::ListTruncate, vec![self.expr(base)?, keep]),
            list_ty,
        );
        stmts.extend([
            Stmt::Let(len, at(K::Rt(RtOp::ListLen, vec![list]), Type::I64)),
            Stmt::Let(item, last),
        ]);
        // `cells[c].pop()`: cut where it is, not a copy (spec 6.1).
        self.change_in_place(base, cut, &mut stmts)?;
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(item, line))),
            }),
            ty,
        ))
    }

    /// `xs.remove(at)` (spec 2.2): the item at `at`, read as `xs[at]` is,
    /// so a position out of range panics as it does, then `xs` without it,
    /// in place when nothing else holds it. `xs.remove_many(places)`: the
    /// same with a list of positions and the list of their items. `None`
    /// when `base` is not a list: a dict's and a set's `remove` give
    /// nothing back.
    pub(crate) fn list_remove(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let typed = self.c.expr_types.get(&(base.span.start, base.span.end));
        let (Some(kavach_checker::Ty::List(_)), [at]) = (typed, args) else {
            return Ok(None);
        };
        // The place's keys once, before the position (spec 3.10).
        let mut stmts = Vec::new();
        let held = self.hold_keys(base, &mut stmts)?;
        let many = name == "remove_many";
        let item = self.list_remove_held(base, &at.value, many, ty, line, &mut stmts);
        self.release(held);
        let value = Some(Box::new(item?));
        Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)))
    }

    /// `list_remove`, the keys of `base` held by `stmts`: the local that
    /// what was taken out is in after them.
    fn list_remove_held(
        &mut self,
        base: &'a ast::Expr,
        at: &'a ast::Expr,
        many: bool,
        ty: Type,
        line: u32,
        stmts: &mut Vec<Stmt>,
    ) -> Lowered<ir::Expr> {
        let key = match many {
            true => self.expr(at)?,
            false => self.list_key(at)?,
        };
        let (at, taken) = (self.new_local(key.ty), self.new_local(ty));
        let list = self.expr(base)?;
        let list_ty = list.ty;
        let (read, cut) = match many {
            true => (
                K::Rt(RtOp::ListItemsAt, vec![list, self.local_expr(at, line)]),
                RtOp::ListRemoveMany,
            ),
            false => (
                K::Index(Box::new(list), Box::new(self.local_expr(at, line))),
                RtOp::ListRemove,
            ),
        };
        stmts.extend([
            Stmt::Let(at, key),
            Stmt::Let(taken, self.at(read, ty, line)),
        ]);
        let operands = vec![self.expr(base)?, self.local_expr(at, line)];
        let cut = self.at(K::Rt(cut, operands), list_ty, line);
        self.change_in_place(base, cut, stmts)?;
        Ok(self.local_expr(taken, line))
    }
}
