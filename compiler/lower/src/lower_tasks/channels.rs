// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `for v in receive` (spec 9.4): a loop that takes from the channel
//! until it is closed and empty. And `x.timeout(d)` (spec 9.6): a wait
//! with a time limit, or any other call run as a task with one.

use super::{at, local};
use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `for v in receive` (spec 9.4): `while true { let o = take(); if o
    /// is none { break }; v = o.unwrap(); … }`.
    pub(crate) fn receive_loop(
        &mut self,
        pattern: &'a ast::Pattern,
        iter: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let channel = self.expr(iter)?;
        let line = channel.line;
        // A channel's values, or a file's lines or pieces (spec 14.3).
        let (item_ty, next) = match self.shapes.shape(channel.ty).cloned() {
            Some(Shape::Channel(t)) => (t, RtOp::ChanTake),
            Some(Shape::Reader(t)) => (t, RtOp::ReaderNext),
            _ => return Err(self.unsupported("`for` over this", iter.span)),
        };
        let chan_ty = channel.ty;
        let chan = self.new_local(chan_ty);
        out.push(Stmt::Let(chan, channel));
        let opt_ty = self.shapes_intern(Shape::Optional(item_ty));
        let (taken, var) = (self.new_local(opt_ty), self.new_local(item_ty));
        // A reader whose header has `try` or `catch` sends a failed read
        // there (spec 14.3).
        let handled = match &iter.kind {
            ast::ExprKind::Try { expr, .. } | ast::ExprKind::Catch { expr, .. }
                if next == RtOp::ReaderNext =>
            {
                Some(expr)
            }
            _ => None,
        };
        let next = if handled.is_some() {
            RtOp::ReaderTryNext
        } else {
            next
        };
        let take = K::Rt(next, vec![local(chan, chan_ty, line)]);
        let mut first = Vec::new();
        if next == RtOp::ChanTake {
            // The value comes back as itself, with no optional made for
            // it, and `ChanEnded` says when there was none: a sent `none`
            // is a value (decision 0097).
            first.push(Stmt::Let(
                var,
                at(
                    K::Rt(RtOp::ChanTakeValue, vec![local(chan, chan_ty, line)]),
                    item_ty,
                    line,
                ),
            ));
            let ended = at(K::Rt(RtOp::ChanEnded, vec![]), Type::Bool, line);
            first.push(Stmt::Expr(at(
                K::If(
                    Box::new(ended),
                    Block {
                        stmts: vec![Stmt::Break],
                        value: None,
                    },
                    Block::default(),
                ),
                Type::Unit,
                line,
            )));
            return self.receive_body(pattern, body, first, var, item_ty, line, out);
        }
        match handled {
            Some(call) => {
                let err = self.read_error_type(call)?;
                let error = self.new_local(err);
                first.push(Stmt::LetResult {
                    value: taken,
                    error,
                    call: at(take, opt_ty, line),
                });
                let on_error = self.header_failed(iter, error, err, line)?;
                first.push(Stmt::Expr(at(
                    K::If(
                        Box::new(self.failed(error, line)),
                        on_error,
                        Block::default(),
                    ),
                    Type::Unit,
                    line,
                )));
            }
            None => first.push(Stmt::Let(taken, at(take, opt_ty, line))),
        }
        let present = at(
            K::IsSome(Box::new(local(taken, opt_ty, line))),
            Type::Bool,
            line,
        );
        let closed = K::If(
            Box::new(at(
                K::Unary(ir::UnOp::Not, Box::new(present)),
                Type::Bool,
                line,
            )),
            Block {
                stmts: vec![Stmt::Break],
                value: None,
            },
            Block::default(),
        );
        first.push(Stmt::Expr(at(closed, Type::Unit, line)));
        first.push(Stmt::Let(
            var,
            at(
                K::Unwrap(Box::new(local(taken, opt_ty, line))),
                item_ty,
                line,
            ),
        ));
        self.receive_body(pattern, body, first, var, item_ty, line, out)
    }

    /// The loop of `for pattern in …`, its body after `first`, which takes
    /// the next item into `var` or leaves the loop.
    #[allow(clippy::too_many_arguments)]
    fn receive_body(
        &mut self,
        pattern: &'a ast::Pattern,
        body: &'a ast::Block,
        first: Vec<Stmt>,
        var: ir::Local,
        item_ty: Type,
        line: u32,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let mut b = Block {
            stmts: first,
            value: None,
        };
        match &pattern.kind {
            ast::PatternKind::Binding(id) => self.bind(id, var),
            ast::PatternKind::Wildcard => {}
            _ => self.destructure(pattern, var, item_ty, &mut b.stmts)?,
        }
        self.block_into(body, false, &mut b)?;
        out.push(Stmt::While {
            cond: at(K::Bool(true), Type::Bool, line),
            body: b,
        });
        Ok(())
    }

    /// `x.timeout(d)` (spec 9.6), where `x` is `task.wait()`,
    /// `receive.take()` or `send.put(v)`: that wait, for at most `d`, as
    /// the interpreter runs it (`d` first). Any other call runs as a task
    /// with a time limit (`timed_call`). `None` when `x` is no call.
    pub(crate) fn timeout(
        &mut self,
        x: &'a ast::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let ast::ExprKind::Call {
            callee,
            args: inner,
            ..
        } = &x.kind
        else {
            return Ok(None);
        };
        let ast::ExprKind::Field { base, name, .. } = &callee.kind else {
            return self.timed_call(x, args, ty, line).map(Some);
        };
        if !self.waits_with_limit(base, &name.name) {
            return self.timed_call(x, args, ty, line).map(Some);
        }
        let op = match name.name.as_str() {
            "wait" => RtOp::TaskWaitFor,
            "take" => RtOp::ChanTakeFor,
            "put" => RtOp::ChanPutFor,
            "accept" | "read" | "write" | "send" | "receive" | "read_stream" | "write_stream"
            | "connect" | "connect_tls" | "connect_quic" | "start_tls" | "accept_tls"
            | "accept_stream" => RtOp::NetDeadline,
            _ => return Ok(None),
        };
        let Some(d) = args.first() else {
            return Ok(None);
        };
        let d = self.expr(&d.value)?;
        let ms = at(K::GetField(Box::new(d), 0), Type::I64, line);
        if op == RtOp::NetDeadline {
            return self.net_timeout(x, ms, ty, line);
        }
        let target = self.expr(base)?;
        let mut operands = vec![target];
        if op == RtOp::ChanPutFor {
            let Some(Shape::Channel(item)) = self.shapes.shape(operands[0].ty).cloned() else {
                return Ok(None);
            };
            let Some(v) = inner.first() else {
                return Ok(None);
            };
            let v = self.expr(&v.value)?;
            operands.push(self.coerce(v, item)?);
        }
        operands.push(ms);
        Ok(Some(at(K::Rt(op, operands), ty, line)))
    }

    /// Whether `base.name(…)` is a wait `.timeout` limits itself (spec
    /// 9.6), as the checker found.
    fn waits_with_limit(&self, base: &ast::Expr, name: &str) -> bool {
        let recv = self.c.expr_types.get(&(base.span.start, base.span.end));
        kavach_checker::waits_with_limit(recv, name)
    }

    /// `x.timeout(d)` on any other call (spec 9.6): `x` runs as a task
    /// that stops once `d` has passed, and this waits for it, as `(spawn
    /// x within d).wait()`: `{ let t = ms; let w = TaskWithin(spawn x,
    /// t); TaskWait(w) }`, `d` first, as the interpreter runs it.
    fn timed_call(
        &mut self,
        x: &'a ast::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(d) = args.first() else {
            return Err(self.unsupported("this `timeout`", x.span));
        };
        let d = self.expr(&d.value)?;
        let ms = at(K::GetField(Box::new(d), 0), Type::I64, line);
        let t = self.new_local(Type::I64);
        let task_ty = self.shapes_intern(Shape::Task(ty));
        let task = self.spawn(ast::SpawnKind::Coroutine, x, task_ty, line)?;
        let within = K::Rt(RtOp::TaskWithin, vec![task, local(t, Type::I64, line)]);
        let w = self.new_local(task_ty);
        let wait = K::Rt(RtOp::TaskWait, vec![local(w, task_ty, line)]);
        let block = Block {
            stmts: vec![Stmt::Let(t, ms), Stmt::Let(w, at(within, task_ty, line))],
            value: Some(Box::new(at(wait, ty, line))),
        };
        Ok(at(K::Block(block), ty, line))
    }

    /// `x.timeout(d)` for a network wait `x` (spec 14.10): `{ let t = ms;
    /// let a = …; NetDeadline(t); op(a, …) }`, so the deadline is set
    /// right before the op, after anything its operands do.
    fn net_timeout(
        &mut self,
        x: &'a ast::Expr,
        ms: ir::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let call = self.expr(x)?;
        let K::Rt(op, operands) = call.kind else {
            return Ok(None);
        };
        let t = self.new_local(Type::I64);
        let mut stmts = vec![Stmt::Let(t, ms)];
        let mut values = Vec::new();
        for v in operands {
            let (l, vt) = (self.new_local(v.ty), v.ty);
            stmts.push(Stmt::Let(l, v));
            values.push(local(l, vt, line));
        }
        let deadline = K::Rt(RtOp::NetDeadline, vec![local(t, Type::I64, line)]);
        stmts.push(Stmt::Expr(at(deadline, Type::Unit, line)));
        let block = Block {
            stmts,
            value: Some(Box::new(at(K::Rt(op, values), ty, line))),
        };
        Ok(Some(at(K::Block(block), ty, line)))
    }
}
