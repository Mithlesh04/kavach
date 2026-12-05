// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range's list past the 1 GB Kavach makes in one go (spec 5.6): a
//! panic, or, for a `to_list()` whose error is read, a `MemoryError` and
//! no list (spec 5.10).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `range.to_list()`, call `e` (spec 2.2). Lowered where its error is
    /// read (`outcome`), a list past 1 GB sets that `MemoryError` instead
    /// of panicking, and isn't built (spec 5.10).
    pub(crate) fn range_to_list(
        &mut self,
        range: &'a ast::Expr,
        e: &'a ast::Expr,
    ) -> Lowered<ir::Expr> {
        if self.failing_call != Some((e.span.start, e.span.end)) {
            return self.expr(range);
        }
        let line = self.line(e.span);
        let err_ty = self.error_type();
        let error = self.new_local(err_ty);
        let outer = self.range_error.replace(error);
        let list = self.expr(range);
        self.range_error = outer;
        let list = list?;
        self.pending_error = Some(error);
        let ty = list.ty;
        let none = self.at(K::None, err_ty, line);
        Ok(self.at(
            K::Block(Block {
                stmts: vec![Stmt::Let(error, none)],
                value: Some(Box::new(list)),
            }),
            ty,
            line,
        ))
    }

    /// The panic, as in the interpreter, when the list `start..end` (`..=`
    /// when `inclusive`) would take more than the 1 GB Kavach makes in one
    /// go (spec 5.6): `out of memory: a list of the N numbers of a range`.
    /// Nothing when its numbers are too narrow to count that far, or its
    /// constant ends fit. The count is a `UInt64` taken with a wrapping
    /// subtract, so even `Int.MIN..Int.MAX` is counted right.
    pub(crate) fn too_big_check(
        &mut self,
        start: &ir::Expr,
        end: &ir::Expr,
        inclusive: bool,
        item: Type,
        line: u32,
    ) -> Vec<Stmt> {
        if !matches!(item, Type::I32 | Type::U32 | Type::I64 | Type::U64) {
            return Vec::new();
        }
        let most = (kavach_runtime_core::MAX_REPEAT / (item.bits() / 8) as usize) as i128;
        if let (K::Int(a), K::Int(b)) = (&start.kind, &end.kind)
            && b - a + i128::from(inclusive) <= most
        {
            return Vec::new();
        }
        let at = |me: &Self, kind, ty| me.at(kind, ty, line);
        let as_int =
            |me: &Self, e: &ir::Expr| at(me, K::Convert(Box::new(e.clone()), false), Type::I64);
        let gap = K::Rt(
            RtOp::WrappingSub,
            vec![as_int(self, end), as_int(self, start)],
        );
        let gap = at(
            self,
            K::Convert(Box::new(at(self, gap, Type::I64)), false),
            Type::U64,
        );
        let held = self.new_local(Type::U64);
        let get = |me: &Self| me.local_expr(held, line);
        let (order, limit) = match inclusive {
            true => (ir::BinOp::Ge, most),
            false => (ir::BinOp::Gt, most + 1),
        };
        let ordered = K::Binary(order, Box::new(end.clone()), Box::new(start.clone()));
        let big = K::Binary(
            ir::BinOp::Ge,
            Box::new(get(self)),
            Box::new(at(self, K::Int(limit), Type::U64)),
        );
        let too_big = K::And(
            Box::new(at(self, ordered, Type::Bool)),
            Box::new(at(self, big, Type::Bool)),
        );
        // `..=` holds one number more; the widest one holds 2^64 of
        // them, shown as the largest `UInt64`, as the interpreter does.
        let count = match inclusive {
            false => get(self),
            true => {
                let largest = at(self, K::Int(u64::MAX.into()), Type::U64);
                let last = K::Binary(ir::BinOp::Eq, Box::new(get(self)), Box::new(largest));
                let one = at(self, K::Int(1), Type::U64);
                let more = K::Binary(ir::BinOp::Add, Box::new(get(self)), Box::new(one));
                let more = at(self, more, Type::U64);
                let kind = K::If(
                    Box::new(at(self, last, Type::Bool)),
                    crate::lower_expr::wrap(get(self), true),
                    crate::lower_expr::wrap(more, true),
                );
                at(self, kind, Type::U64)
            }
        };
        let text = self.str_type();
        let words = |w: &str| at(self, K::Str(w.into()), text);
        // A failing `to_list()` sets its `MemoryError`, whose message names
        // the chain that needs no list (spec 5.10).
        let tail = match self.range_error {
            Some(_) => kavach_runtime_core::RANGE_LIST_HELP,
            None => " numbers of a range",
        };
        let message = K::Format(vec![
            words("out of memory: a list of the "),
            count,
            words(tail),
        ]);
        let message = at(self, message, text);
        let act = match self.range_error {
            Some(error) => K::Assign(error, Box::new(message)),
            None => K::Rt(RtOp::PanicText, vec![message]),
        };
        let check = K::If(
            Box::new(at(self, too_big, Type::Bool)),
            crate::lower_expr::wrap(at(self, act, Type::Unit), false),
            Block::default(),
        );
        vec![
            Stmt::Let(held, gap),
            Stmt::Expr(at(self, check, Type::Unit)),
        ]
    }

    /// `too_big_check` for a range of numbers wider than 64 bits, each
    /// counted at `bytes` (spec 5.6). Their count is a `BigInt`, worked
    /// out with plain `BigInt` arithmetic, so it never overflows; a range
    /// that ends before it starts counts below 0 and passes.
    pub(crate) fn wide_too_big_check(
        &mut self,
        start: &ir::Expr,
        end: &ir::Expr,
        inclusive: bool,
        bytes: usize,
        line: u32,
    ) -> Vec<Stmt> {
        let t = start.ty;
        let at = |me: &Self, kind, ty| me.at(kind, ty, line);
        let big = |me: &Self, n: usize| at(me, K::Decimal(n.to_string()), t);
        let gap = K::Binary(
            ir::BinOp::Sub,
            Box::new(end.clone()),
            Box::new(start.clone()),
        );
        let mut count = at(self, gap, t);
        if inclusive {
            let more = K::Binary(ir::BinOp::Add, Box::new(count), Box::new(big(self, 1)));
            count = at(self, more, t);
        }
        let held = self.new_local(t);
        let get = |me: &Self| me.local_expr(held, line);
        let most = big(self, kavach_runtime_core::MAX_REPEAT / bytes);
        let too_big = K::Binary(ir::BinOp::Gt, Box::new(get(self)), Box::new(most));
        let text = self.str_type();
        let words = |w: &str| at(self, K::Str(w.into()), text);
        let message = K::Format(vec![
            words("out of memory: a list of the "),
            get(self),
            words(" numbers of a range"),
        ]);
        let panic = K::Rt(RtOp::PanicText, vec![at(self, message, text)]);
        let check = K::If(
            Box::new(at(self, too_big, Type::Bool)),
            crate::lower_expr::wrap(at(self, panic, Type::Unit), false),
            Block::default(),
        );
        vec![
            Stmt::Let(held, count),
            Stmt::Expr(at(self, check, Type::Unit)),
        ]
    }
}
