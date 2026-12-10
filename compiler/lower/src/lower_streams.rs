// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Streams in native code (spec 2.22): a stream is a reader, as a file's
//! lines are, and a list, a range or a receiver given where one is
//! expected becomes one (`RtOp::ReaderOf`, `lower_body.rs`). A chain of
//! steps that ends in a method that reads it, or in a `for`, is one loop
//! that takes each item from the reader and runs it through every step
//! before the next: the list method's own loop (`list_loops.rs`), with
//! the reader in place of the list, which stops at its answer.

use crate::lower::{Lowered, Lowerer};
use crate::lower_lambda::LIST_LOOPS;
use kavach_ast as ast;
use kavach_checker::STREAM_STEPS;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type, UnOp};

/// A chain's steps, the last written first: each its call, its name and
/// its function.
type Steps<'a> = Vec<(&'a ast::Expr, &'a str, &'a ast::Expr)>;

impl<'a> Lowerer<'a> {
    /// Whether the value of `e` is a stream.
    fn is_stream(&self, e: &ast::Expr) -> bool {
        (self.c.expr_types.get(&(e.span.start, e.span.end))).is_some_and(kavach_checker::is_stream)
    }

    /// The steps of chain `e` over a stream, and the stream they read.
    fn stream_steps(&self, mut e: &'a ast::Expr) -> Lowered<(Steps<'a>, &'a ast::Expr)> {
        let mut steps = Vec::new();
        while let ast::ExprKind::Call { callee, args, .. } = &e.kind
            && let ast::ExprKind::Field { base, name, .. } = &callee.kind
            && self.is_stream(base)
            && STREAM_STEPS.contains(&name.name.as_str())
        {
            let (true, [g]) = (matches!(name.name.as_str(), "map" | "filter"), &args[..]) else {
                return Err(self.unsupported(format!("`{}` on a stream", name.name), e.span));
            };
            steps.push((e, name.name.as_str(), &g.value));
            e = base;
        }
        Ok((steps, e))
    }

    /// The type of the items that leave `steps` over stream `root`.
    fn stream_item(&mut self, steps: &Steps<'a>, root: &'a ast::Expr) -> Lowered<Type> {
        let last = steps.first().map_or(root, |s| s.0);
        match self.ty_of(last).map(|t| self.shapes.shape(t).cloned())? {
            Some(Shape::Reader(item)) => Ok(item),
            _ => Err(self.unsupported("this stream", last.span)),
        }
    }

    /// A loop that takes each item of stream `root`, runs it through
    /// `steps`, and then `body`, which reads it in `var`.
    fn stream_loop(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        var: Local,
        body: Block,
        line: u32,
    ) -> Lowered<Vec<Stmt>> {
        let reader = self.expr(root)?;
        let Some(Shape::Reader(item)) = self.shapes.shape(reader.ty).cloned() else {
            return Err(self.unsupported("this stream", root.span));
        };
        let (n, inner) = self.through_steps(steps, var, body, item, line)?;
        let (r, opt) = (
            self.new_local(reader.ty),
            self.shapes_intern(Shape::Optional(item)),
        );
        let o = self.new_local(opt);
        let next = K::Rt(RtOp::ReaderNext, vec![self.local_expr(r, line)]);
        let present = self.at(
            K::IsSome(Box::new(self.local_expr(o, line))),
            Type::Bool,
            line,
        );
        let ended = self.at(K::Unary(UnOp::Not, Box::new(present)), Type::Bool, line);
        let leave = Block {
            stmts: vec![Stmt::Break],
            value: None,
        };
        let taken = K::Unwrap(Box::new(self.local_expr(o, line)));
        let mut stmts = vec![
            Stmt::Let(o, self.at(next, opt, line)),
            Stmt::Expr(self.at(
                K::If(Box::new(ended), leave, Block::default()),
                Type::Unit,
                line,
            )),
            Stmt::Let(n, self.at(taken, item, line)),
        ];
        stmts.extend(inner.stmts);
        let body = Block { stmts, value: None };
        let cond = self.at(K::Bool(true), Type::Bool, line);
        Ok(vec![Stmt::Let(r, reader), Stmt::While { cond, body }])
    }

    /// `s.steps….name(args)` on a stream `s`, a method that reads it: one
    /// loop. `None` when `base` is no stream.
    pub(crate) fn stream_call(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        span: ast::Span,
    ) -> Lowered<Option<ir::Expr>> {
        if !self.is_stream(base) {
            return Ok(None);
        }
        let line = self.line(span);
        let (steps, root) = self.stream_steps(base)?;
        let item = self.stream_item(&steps, root)?;
        let ends = |m: &str| LIST_LOOPS.contains(&m) && !matches!(m, "map" | "filter" | "flat_map");
        let looped = match (name, args) {
            ("to_list", []) => {
                let (acc, var) = (self.new_local(ty), self.new_local(item));
                let pushed = self.push_to(acc, self.local_expr(var, line));
                let mut stmts = vec![Stmt::Let(acc, self.at(K::List(Vec::new()), ty, line))];
                stmts.extend(self.stream_loop(&steps, root, var, pushed, line)?);
                let value = Some(Box::new(self.local_expr(acc, line)));
                return Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)));
            }
            ("min" | "max", []) | ("join", [_]) => {
                let sep = args.first().map(|a| &a.value);
                return self
                    .stream_whole(&steps, root, item, name, sep, ty, line)
                    .map(Some);
            }
            (m, [f]) if ends(m) => {
                let list = self.list_type(item);
                let none = self.at(K::List(Vec::new()), list, line);
                self.stream_stop = true;
                let looped = self.list_loop(m, none, &f.value, ty, span);
                self.stream_stop = false;
                looped?
            }
            _ => return Err(self.unsupported(format!("`{name}` on a stream"), span)),
        };
        // The list's loop, with the stream's in place of its `for`.
        let K::Block(mut b) = looped.kind else {
            return Err(self.unsupported("this stream", span));
        };
        let at_loop = (b.stmts.iter()).position(|s| matches!(s, Stmt::ForEach { .. }));
        let (Some(i), Some(Stmt::Let(..))) = (at_loop, b.stmts.first()) else {
            return Err(self.unsupported("this stream", span));
        };
        let Stmt::ForEach {
            var,
            index,
            mut body,
            ..
        } = b.stmts.remove(i)
        else {
            unreachable!("found above")
        };
        // The list's `for` counts its items in `index`; the stream's
        // counts each item that reaches the method, after the steps, so
        // `find_index` gives its place (spec 2.22).
        let mut read = Vec::new();
        if matches!(name, "find_index" | "find_last_index") {
            read.push(Stmt::Let(index, self.at(K::Int(-1), Type::I64, line)));
            let one = Box::new(self.at(K::Int(1), Type::I64, line));
            let now = Box::new(self.local_expr(index, line));
            let next = self.at(K::Binary(BinOp::Add, now, one), Type::I64, line);
            let mut counted = self.assign(index, next).stmts;
            counted.append(&mut body.stmts);
            body.stmts = counted;
        }
        read.extend(self.stream_loop(&steps, root, var, body, line)?);
        b.stmts.splice(i..i, read);
        b.stmts.remove(0);
        Ok(Some(ir::Expr {
            kind: K::Block(b),
            ..looped
        }))
    }

    /// `min`, `max` or `join(sep)` at the end of a stream's steps. `min`
    /// and `max` keep the best item so far, and pick from it and the next
    /// as the list's method picks from two, so a tie keeps the first.
    /// `join` keeps the items, as its text holds them all anyway.
    #[allow(clippy::too_many_arguments)]
    fn stream_whole(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        name: &str,
        sep: Option<&'a ast::Expr>,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let var = self.new_local(item);
        let x = self.local_expr(var, line);
        let (acc, start, round) = if sep.is_some() {
            let list = self.list_type(item);
            let acc = self.new_local(list);
            (acc, K::List(Vec::new()), self.push_to(acc, x))
        } else {
            let acc = self.new_local(ty);
            let best = self.local_expr(acc, line);
            let kept = self.at(K::Unwrap(Box::new(best.clone())), item, line);
            let list = self.list_type(item);
            let two = self.at(K::List(vec![kept, x.clone()]), list, line);
            let Some(picked) = self.more_method(name, vec![two], ty, line) else {
                return Err(self.unsupported(format!("`{name}` on this stream"), root.span));
            };
            let first = Block {
                stmts: Vec::new(),
                value: Some(Box::new(self.at(K::Some(Box::new(x)), ty, line))),
            };
            let picked = Block {
                stmts: Vec::new(),
                value: Some(Box::new(picked?)),
            };
            let held = self.at(K::IsSome(Box::new(best)), Type::Bool, line);
            let next = self.at(K::If(Box::new(held), picked, first), ty, line);
            (acc, K::None, self.assign(acc, next))
        };
        // The separator is worked out before the stream is read, as a
        // method's arguments are.
        let mut stmts = Vec::new();
        let sep = match sep {
            Some(e) => {
                let e = self.expr(e)?;
                let s = self.new_local(e.ty);
                stmts.push(Stmt::Let(s, e));
                Some(self.local_expr(s, line))
            }
            None => None,
        };
        let acc_ty = self.locals[acc as usize];
        stmts.push(Stmt::Let(acc, self.at(start, acc_ty, line)));
        stmts.extend(self.stream_loop(steps, root, var, round, line)?);
        let mut value = self.local_expr(acc, line);
        if let Some(sep) = sep {
            match self.more_method("join", vec![value, sep], ty, line) {
                Some(joined) => value = joined?,
                None => return Err(self.unsupported("`join` on this stream", root.span)),
            }
        }
        let value = Some(Box::new(value));
        Ok(self.at(K::Block(Block { stmts, value }), ty, line))
    }

    /// `for pattern in s.steps…` over a stream (spec 2.22), or a `for`
    /// over a receiver or a stream with no steps (`receive_loop`).
    pub(crate) fn stream_for(
        &mut self,
        pattern: &'a ast::Pattern,
        iter: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let (steps, root) = self.stream_steps(iter)?;
        if steps.is_empty() {
            return self.receive_loop(pattern, iter, body, out);
        }
        let item = self.stream_item(&steps, root)?;
        let var = self.new_local(item);
        let mut b = Block::default();
        match &pattern.kind {
            ast::PatternKind::Binding(id) => self.bind(id, var),
            ast::PatternKind::Wildcard => {}
            _ => self.destructure(pattern, var, item, &mut b.stmts)?,
        }
        self.block_into(body, false, &mut b)?;
        let line = self.line(iter.span);
        out.extend(self.stream_loop(&steps, root, var, b, line)?);
        Ok(())
    }
}
