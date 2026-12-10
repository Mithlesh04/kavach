// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `==` and `!=` on lists kept by value (`lists.rs`): equal when they
//! have the same length and equal items in order, as spec 1.8 says.

use super::lists::{cmp, int};
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Stmt, Type, UnOp};

impl Rewriter<'_, '_> {
    /// `a == b` (or `!=`, `ne`) on two lists kept by value.
    pub(super) fn list_eq(&mut self, a: &Expr, b: &Expr, ne: bool, pre: &mut Vec<Stmt>) -> Expr {
        let line = a.line;
        let item = self.item(a.ty).unwrap_or(Type::I64);
        let (x, y) = (self.agg(a, pre), self.agg(b, pre));
        let same = self.new_local(Type::Bool);
        pre.push(Stmt::Let(same, cmp(BinOp::Eq, x[0].clone(), y[0].clone())));
        let k = self.new_local(Type::I64);
        pre.push(Stmt::Let(k, int(0, line)));
        let at = local(k, Type::I64, line);
        let is_same = local(same, Type::Bool, line);
        let (a, b) = (
            self.read_item(&x[2], &at, item),
            self.read_item(&y[2], &at, item),
        );
        let differ = self.items_differ(a, b);
        let next = Expr {
            kind: K::Fast(FastOp::Add, Box::new(at.clone()), Box::new(int(1, line))),
            ty: Type::I64,
            line,
        };
        let body = vec![
            super::lists::if_then(
                differ,
                vec![Stmt::Let(
                    same,
                    Expr {
                        kind: K::Bool(false),
                        ty: Type::Bool,
                        line,
                    },
                )],
            ),
            Stmt::Let(k, next),
        ];
        let going = Expr {
            kind: K::And(
                Box::new(is_same.clone()),
                Box::new(cmp(BinOp::Lt, at, x[0].clone())),
            ),
            ty: Type::Bool,
            line,
        };
        pre.push(Stmt::While {
            cond: going,
            body: Block {
                stmts: body,
                value: None,
            },
        });
        match ne {
            true => Expr {
                kind: K::Unary(UnOp::Not, Box::new(is_same)),
                ty: Type::Bool,
                line,
            },
            false => is_same,
        }
    }
}
