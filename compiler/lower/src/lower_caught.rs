// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `catch` around operators (spec 1.8): `Int(text) + 1 catch 0` is
//! `(Int(text) + 1) catch 0`, so a failing operand gives the handler's
//! value for the whole. The whole runs in a loop run once; a failing
//! operand keeps its error and leaves the loop, and the handler runs
//! when the whole didn't finish.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type, UnOp};

/// Finds a `break` or `continue` in an expression.
struct Jumps(bool);

impl VisitMut for Jumps {
    fn expr(&mut self, e: &mut ast::Expr) {
        self.0 |= matches!(e.kind, ast::ExprKind::Break(_) | ast::ExprKind::Continue(_));
        walk_expr(self, e);
    }
}

impl<'a> Lowerer<'a> {
    /// `whole catch handler`, where `first` is the first of `whole`'s
    /// operands the `catch` handles.
    pub(crate) fn catch_around(
        &mut self,
        whole: &'a ast::Expr,
        first: &'a ast::Expr,
        binding: Option<&'a ast::Ident>,
        handler: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        // The loop run once would catch their jumps.
        let mut jumps = Jumps(false);
        jumps.expr(&mut whole.clone());
        if jumps.0 {
            return Err(self.unsupported(
                "`break` or `continue` inside a `catch` around operators",
                whole.span,
            ));
        }
        let own = self.read_error_type(first)?;
        let held = self.held_error(own);
        let error = self.new_local(held);
        let done = self.new_local(Type::Bool);
        self.catching.push(error);
        let value = self.expr(whole);
        self.catching.pop();
        let value = value?;
        let ok = value.ty;
        let ty = self.caught_type(ty, ok);
        let result = self.new_local(ok);
        let bool_of = |b: bool| ir::Expr {
            kind: K::Bool(b),
            ty: Type::Bool,
            line,
        };
        let mut body = vec![match ok {
            Type::Unit => Stmt::Expr(value),
            _ => Stmt::Let(result, value),
        }];
        body.extend([Stmt::Let(done, bool_of(true)), Stmt::Break]);
        let run = Stmt::While {
            cond: bool_of(true),
            body: Block {
                stmts: body,
                value: None,
            },
        };
        let mut on_error = Block::default();
        if let Some(name) = binding.filter(|b| b.name != "_") {
            let bound = self.new_local(own);
            self.bind(name, bound);
            let mut e = self.local_expr(error, line);
            if held != own {
                e = ir::Expr {
                    kind: K::Unwrap(Box::new(e)),
                    ty: own,
                    line,
                };
            }
            on_error.stmts.push(Stmt::Let(bound, e));
        }
        if ok == Type::Unit || crate::lower_body::leaves(handler) {
            self.expr_stmt(handler, &mut on_error.stmts)?;
        } else if matches!(handler.kind, ast::ExprKind::Fail(_)) {
            // `catch e => fail …` leaves the function: no value.
            let failed = self.expr(handler)?;
            on_error.stmts.push(Stmt::Expr(failed));
        } else {
            let handled = self.expr(handler)?;
            on_error.value = Some(Box::new(self.coerce(handled, ty)?));
        }
        let value = match ok {
            Type::Unit => None,
            _ => Some(Box::new(self.coerce(self.local_expr(result, line), ty)?)),
        };
        let on_success = Block {
            stmts: Vec::new(),
            value,
        };
        let not_done = ir::Expr {
            kind: K::Unary(UnOp::Not, Box::new(self.local_expr(done, line))),
            ty: Type::Bool,
            line,
        };
        let choice = ir::Expr {
            kind: K::If(Box::new(not_done), on_error, on_success),
            ty,
            line,
        };
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(done, bool_of(false)), run],
                value: Some(Box::new(choice)),
            }),
            ty,
            line,
        })
    }

    /// A failing operand of the `catch` being lowered (`catch_around`):
    /// its value, or, when it fails, its error kept and the loop left.
    pub(crate) fn caught_operand(&mut self, e: &'a ast::Expr) -> Lowered<ir::Expr> {
        let Some(&error) = self.catching.last() else {
            return Err(self.unsupported("this call", e.span));
        };
        let line = self.line(e.span);
        let o = self.outcome(e)?;
        let leave = Block {
            stmts: vec![
                Stmt::Let(error, self.local_expr(o.error, line)),
                Stmt::Break,
            ],
            value: None,
        };
        let check = ir::Expr {
            kind: K::If(
                Box::new(self.failed(o.error, line)),
                leave,
                Block::default(),
            ),
            ty: Type::Unit,
            line,
        };
        let value = (o.ok != Type::Unit).then(|| Box::new(self.local_expr(o.value, line)));
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![o.stmt, Stmt::Expr(check)],
                value,
            }),
            ty: o.ok,
            line,
        })
    }
}
