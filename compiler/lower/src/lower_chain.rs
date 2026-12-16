// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chained comparisons in native code (spec 1.8, decision 0040):
//! `a < b <= c` holds each operand in a local, worked out once and left
//! to right, and joins the comparisons with `and`, so the chain stops at
//! the first pair that doesn't hold.

use crate::lower::{Lowered, Lowerer};
use crate::lower_expr::binary_op;
use kavach_ast as ast;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn chain(
        &mut self,
        first: &'a ast::Expr,
        links: &'a [(ast::BinaryOp, ast::Expr)],
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let start = first.span.start;
        let first = self.expr(first)?;
        let held = self.new_local(first.ty);
        let rest = self.links((self.local_expr(held, line), start), links, span)?;
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(held, first)],
                value: Some(Box::new(rest)),
            }),
            ty: Type::Bool,
            line,
        })
    }

    /// `left op1 x1 op2 x2 …`: `x1` worked out, compared, and the rest
    /// only when that holds. `left` comes with where it starts.
    fn links(
        &mut self,
        (left, start): (ir::Expr, u32),
        links: &'a [(ast::BinaryOp, ast::Expr)],
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = left.line;
        let ((op, x), rest) = links.split_first().expect("a chain has links");
        let own = self
            .c
            .chain_ops
            .get(&(start, x.span.end))
            .map(String::as_str);
        let right = self.expr(x)?;
        if rest.is_empty() {
            return self.compared((*op, own), left, right, span);
        }
        let held = self.new_local(right.ty);
        let here = self.compared((*op, own), left, self.local_expr(held, line), span)?;
        let later = self.links((self.local_expr(held, line), x.span.start), rest, span)?;
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(held, right)],
                value: Some(Box::new(ir::Expr {
                    kind: K::And(Box::new(here), Box::new(later)),
                    ty: Type::Bool,
                    line,
                })),
            }),
            ty: Type::Bool,
            line,
        })
    }

    /// `l op r` for a comparison `op`, `T` against `T?` as optionals. `own`
    /// is the method it calls on a program's own type (spec 2.16).
    fn compared(
        &mut self,
        (op, own): (ast::BinaryOp, Option<&str>),
        l: ir::Expr,
        r: ir::Expr,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = l.line;
        if let Some(method) = own {
            return self.own_compared((op, method), l, r, span);
        }
        let r = self.coerce(r, l.ty)?;
        let l = self.coerce(l, r.ty)?;
        let op =
            binary_op(op).ok_or_else(|| self.unsupported(format!("`{}`", op.as_str()), span))?;
        Ok(ir::Expr {
            kind: K::Binary(op, Box::new(l), Box::new(r)),
            ty: Type::Bool,
            line,
        })
    }

    /// `l.compare(r) op 0`, or `l.lt(r)` and the like of a type with
    /// `Compare`. A `T: Comparable` may be a number or text here, whose
    /// `compare` is its order.
    fn own_compared(
        &mut self,
        (op, method): (ast::BinaryOp, &str),
        l: ir::Expr,
        r: ir::Expr,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = l.line;
        let call = match self.own_method(l.ty, method, line)? {
            Some(f) if method == "compare" => self.at(K::Call(f, vec![l, r]), Type::I64, line),
            Some(f) => return Ok(self.at(K::Call(f, vec![l, r]), Type::Bool, line)),
            None => (self.compare(vec![l, r], line))
                .ok_or_else(|| self.unsupported(format!("`{}`", op.as_str()), span))?,
        };
        let op =
            binary_op(op).ok_or_else(|| self.unsupported(format!("`{}`", op.as_str()), span))?;
        let zero = self.at(K::Int(0), Type::I64, line);
        Ok(self.at(
            K::Binary(op, Box::new(call), Box::new(zero)),
            Type::Bool,
            line,
        ))
    }
}
