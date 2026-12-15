// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `assert` (spec 11.8): a failing comparison shows both sides, as
//! `assertion failed: total == 10 (left: 9, right: 10)`. Each side is
//! worked out once; other conditions show only their text.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, BinaryOp, ExprKind};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn assert_stmt(&mut self, e: &'a ast::Expr, out: &mut Vec<Stmt>) -> Lowered<()> {
        let line = self.line(e.span);
        let text = self.text(e.span);
        let ExprKind::Binary(
            op @ (BinaryOp::Eq
            | BinaryOp::NotEq
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge),
            l,
            r,
        ) = &e.kind
        else {
            let cond = self.expr(e)?;
            out.push(Stmt::Check {
                cond,
                message: format!("assertion failed: {text}"),
                line,
            });
            return Ok(());
        };
        let at = |kind, ty| ir::Expr { kind, ty, line };
        // A side made from a secret isn't shown (spec 8.7).
        let hidden = |side: &ast::Expr| {
            let at = (side.span.start, side.span.end);
            self.c.made.secret_sides.contains(&at)
        };
        let (hide_a, hide_b) = (hidden(l), hidden(r));
        let (l, r) = (self.expr(l)?, self.expr(r)?);
        let r = self.coerce(r, l.ty)?;
        let l = self.coerce(l, r.ty)?;
        let (a, b) = (self.new_local(l.ty), self.new_local(r.ty));
        let (a_ty, b_ty) = (l.ty, r.ty);
        out.push(Stmt::Let(a, l));
        out.push(Stmt::Let(b, r));
        let Some(bin) = crate::lower_expr::binary_op(*op) else {
            return Err(self.unsupported("this `assert`", e.span));
        };
        let holds = at(
            K::Binary(
                bin,
                Box::new(at(K::Local(a), a_ty)),
                Box::new(at(K::Local(b), b_ty)),
            ),
            Type::Bool,
        );
        let string = self.str_type();
        let shown = |hide: bool, side, ty| match hide {
            true => at(K::Str("<secret>".into()), string),
            false => at(K::Local(side), ty),
        };
        let message = at(
            K::Format(vec![
                at(K::Str(format!("assertion failed: {text} (left: ")), string),
                shown(hide_a, a, a_ty),
                at(K::Str(", right: ".into()), string),
                shown(hide_b, b, b_ty),
                at(K::Str(")".into()), string),
            ]),
            string,
        );
        let fail = Stmt::Expr(at(K::Rt(RtOp::PanicText, vec![message]), Type::Unit));
        out.push(Stmt::Expr(at(
            K::If(
                Box::new(at(K::Unary(ir::UnOp::Not, Box::new(holds)), Type::Bool)),
                Block {
                    stmts: vec![fail],
                    value: None,
                },
                Block::default(),
            ),
            Type::Unit,
        )));
        Ok(())
    }
}
