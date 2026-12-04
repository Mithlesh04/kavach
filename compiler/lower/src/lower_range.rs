// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range as the list of its numbers (spec 2.2): `(0..n).map(f)` reads
//! the list `[0, 1, …, n - 1]`, which a loop builds. The checker types a
//! range a list method is called on as that list. And `for i in
//! 0..infinity` (spec 4.4), which counts until the loop is left. A
//! range in a type wider than 64 bits counts with `BigInt`s (spec 2.1).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The list `lo..hi` (`lo..=hi` when `inclusive`) of type `ty`.
    pub(crate) fn range_list(
        &mut self,
        lo: &'a ast::Expr,
        hi: &'a ast::Expr,
        inclusive: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let (start, end) = (self.expr(lo)?, self.expr(hi)?);
        let (start, end) = (self.coerce(start, item)?, self.coerce(end, item)?);
        self.range_list_of(start, end, inclusive, ty, line)
    }

    /// The list `start..end` (`..=` when `inclusive`) of type `ty`, from
    /// its ends lowered already.
    pub(crate) fn range_list_of(
        &mut self,
        start: ir::Expr,
        end: ir::Expr,
        inclusive: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let (acc, var) = (self.new_local(ty), self.new_local(item));
        let empty = self.at(K::List(Vec::new()), ty, line);
        let round = self.push_to(acc, self.local_expr(var, line));
        let mut stmts = vec![Stmt::Let(acc, empty)];
        if item.is_ref() {
            stmts.extend(self.wide_count(var, start, end, inclusive, round, line));
        } else {
            stmts.push(Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body: round,
            });
        }
        Ok(self.at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(acc, line))),
            }),
            ty,
            line,
        ))
    }

    /// `for var in start..end` (`..=` when `inclusive`) in a type wider
    /// than 64 bits, whose numbers are `BigInt`s (spec 2.1): a `while`
    /// that counts with a plain `BigInt` add, so `..=` up to the type's
    /// largest value ends without overflowing. `var` is set, and the next
    /// number made, before `body`, so a `continue` there moves on.
    pub(crate) fn wide_count(
        &mut self,
        var: ir::Local,
        start: ir::Expr,
        end: ir::Expr,
        inclusive: bool,
        body: Block,
        line: u32,
    ) -> Vec<Stmt> {
        let t = start.ty;
        let (next, last) = (self.new_local(t), self.new_local(t));
        let get = |me: &Self, l| me.local_expr(l, line);
        let op = if inclusive {
            ir::BinOp::Le
        } else {
            ir::BinOp::Lt
        };
        let cond = K::Binary(op, Box::new(get(self, next)), Box::new(get(self, last)));
        let one = self.at(K::Decimal("1".into()), t, line);
        let step = K::Binary(ir::BinOp::Add, Box::new(get(self, next)), Box::new(one));
        let step = K::Assign(next, Box::new(self.at(step, t, line)));
        let mut round = vec![
            Stmt::Let(var, get(self, next)),
            Stmt::Expr(self.at(step, Type::Unit, line)),
        ];
        round.extend(body.stmts);
        vec![
            Stmt::Let(next, start),
            Stmt::Let(last, end),
            Stmt::While {
                cond: self.at(cond, Type::Bool, line),
                body: Block {
                    stmts: round,
                    value: None,
                },
            },
        ]
    }

    /// `for i in lo..infinity` (spec 4.4): a loop with no end of its own.
    /// Each round but the first adds 1 to the count first, checked, so
    /// counting past the largest `Int` panics as `i + 1` would.
    pub(crate) fn endless_for(
        &mut self,
        pattern: &'a ast::Pattern,
        lo: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let line = self.line(lo.span);
        let start = self.expr(lo)?;
        let (var, started) = (self.new_local(Type::I64), self.new_local(Type::Bool));
        if let ast::PatternKind::Binding(id) = &pattern.kind {
            self.bind(id, var);
        }
        out.push(Stmt::Let(var, start));
        out.push(Stmt::Let(
            started,
            self.at(K::Bool(false), Type::Bool, line),
        ));
        let one = self.at(K::Int(1), Type::I64, line);
        let next = self.at(
            K::Binary(
                ir::BinOp::Add,
                Box::new(self.local_expr(var, line)),
                Box::new(one),
            ),
            Type::I64,
            line,
        );
        let set = |l: &Self, local, value| Block {
            stmts: vec![Stmt::Expr(l.at(
                K::Assign(local, Box::new(value)),
                Type::Unit,
                line,
            ))],
            value: None,
        };
        let first = self.at(K::Bool(true), Type::Bool, line);
        let step = K::If(
            Box::new(self.local_expr(started, line)),
            set(self, var, next),
            set(self, started, first),
        );
        let mut round = Block::default();
        round
            .stmts
            .push(Stmt::Expr(self.at(step, Type::Unit, line)));
        self.block_into(body, false, &mut round)?;
        out.push(Stmt::While {
            cond: self.at(K::Bool(true), Type::Bool, line),
            body: round,
        });
        Ok(())
    }
}
