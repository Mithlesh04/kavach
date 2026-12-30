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
use crate::lower_stream_loop::Failed;
use kavach_ast as ast;
use kavach_checker::{STREAM_SLICE, STREAM_STEPS, Ty};
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Stmt, Type};

/// A chain's steps, the last written first: each its call, its name and
/// its function (`enumerate` has none), or for a slice `STREAM_SLICE` and
/// its parts.
pub(crate) type Steps<'a> = Vec<(&'a ast::Expr, &'a str, Option<&'a ast::Expr>)>;

impl<'a> Lowerer<'a> {
    /// Whether the value of `e` is a stream, or a call that can fail
    /// opens one (spec 2.22).
    pub(crate) fn is_stream(&self, e: &ast::Expr) -> bool {
        match self.c.expr_types.get(&e.type_key()) {
            Some(Ty::Result(ok, _)) => kavach_checker::is_stream(ok),
            Some(t) => kavach_checker::is_stream(t),
            None => false,
        }
    }

    /// The steps of chain `e` over a stream, and the stream they read.
    pub(crate) fn stream_steps(&self, mut e: &'a ast::Expr) -> Lowered<(Steps<'a>, &'a ast::Expr)> {
        let mut steps = Vec::new();
        loop {
            // `s[a:b:step]`.
            if let ast::ExprKind::Index { base, index } = &e.kind
                && matches!(index.kind, ast::ExprKind::Part { .. })
                && self.is_stream(base)
            {
                steps.push((e, STREAM_SLICE, Some(&**index)));
                e = base;
                continue;
            }
            let ast::ExprKind::Call { callee, args, .. } = &e.kind else {
                break;
            };
            let ast::ExprKind::Field { base, name, .. } = &callee.kind else {
                break;
            };
            if !self.is_stream(base) || !STREAM_STEPS.contains(&name.name.as_str()) {
                break;
            }
            let f = match (name.name.as_str(), &args[..]) {
                ("enumerate", []) => None,
                ("map" | "filter" | "flat_map", [g]) => Some(&g.value),
                _ => return Err(self.unsupported(format!("`{}` on a stream", name.name), e.span)),
            };
            steps.push((e, name.name.as_str(), f));
            e = base;
        }
        Ok((steps, e))
    }

    /// The type of the items that leave `steps` over stream `root`.
    pub(crate) fn stream_item(&mut self, steps: &Steps<'a>, root: &'a ast::Expr) -> Lowered<Type> {
        let last = steps.first().map_or(root, |s| s.0);
        match self.ty_of(last).map(|t| self.shapes.shape(t).cloned())? {
            Some(ir::Shape::Reader(item) | ir::Shape::List(item)) => Ok(item),
            _ => Err(self.unsupported("this stream", last.span)),
        }
    }

    /// The error type a function of `steps` can fail with, if one can.
    fn step_error(&mut self, steps: &Steps<'a>) -> Lowered<Option<Type>> {
        for (_, name, f) in steps {
            if let (true, Some(f)) = (*name != STREAM_SLICE, f) {
                let ty = self.ty_of(f)?;
                if let Some(own) = self.fn_error(ty) {
                    return Ok(Some(own));
                }
            }
        }
        Ok(None)
    }

    /// Where a failed read of `root`, or a step that fails, goes when a
    /// method reads the stream: into the call's error (`pending_error`),
    /// kept in `error` or a new local, with the statement that starts it.
    /// `None` when none of them can fail.
    fn read_error(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        error: Option<Local>,
        line: u32,
    ) -> Lowered<Option<(Failed<'a>, Option<Stmt>)>> {
        let own = self.step_error(steps)?;
        if own.is_none() && !self.can_fail(root) {
            return Ok(None);
        }
        if let Some(e) = error {
            return Ok(Some((Failed::Into(e), None)));
        }
        let err = match own {
            Some(own) => own,
            None => self.read_error_type(root)?,
        };
        let held = self.held_error(err);
        let e = self.new_local(held);
        let start = Stmt::Let(e, self.at(K::None, held, line));
        Ok(Some((Failed::Into(e), Some(start))))
    }

    /// The error a reading method's call fails with, when its stream's
    /// opening can fail: `outcome` takes it (`pending_error`).
    fn reads_fail(&mut self, failed: &Option<(Failed<'a>, Option<Stmt>)>) {
        if let Some((Failed::Into(e), _)) = failed {
            self.pending_error = Some(*e);
        }
    }

    /// `s.steps….name(args)` on a stream `s`, a method that reads it: one
    /// loop. `None` when `base` is no stream.
    pub(crate) fn stream_call(
        &mut self,
        call: &'a ast::Expr,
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
        // A step kept as a value, not read here (`lower_stream_kept.rs`).
        if STREAM_STEPS.contains(&name) {
            return self.kept_steps(call).map(Some);
        }
        let (steps, root) = self.stream_steps(base)?;
        let item = self.stream_item(&steps, root)?;
        let ends = |m: &str| LIST_LOOPS.contains(&m) && !matches!(m, "map" | "filter" | "flat_map");
        let looped = match (name, args) {
            ("to_list", []) => {
                let (acc, var) = (self.new_local(ty), self.new_local(item));
                let pushed = self.push_to(acc, self.local_expr(var, line));
                let mut stmts = vec![Stmt::Let(acc, self.at(K::List(Vec::new()), ty, line))];
                let failed = self.read_error(&steps, root, None, line)?;
                let into = failed.as_ref().map(|f| f.0);
                stmts.extend(failed.as_ref().and_then(|f| f.1.clone()));
                stmts.extend(self.stream_loop(&steps, root, var, pushed, line, into)?);
                self.reads_fail(&failed);
                let value = Some(Box::new(self.local_expr(acc, line)));
                return Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)));
            }
            ("min" | "max", []) | ("join", [_]) => {
                let sep = args.first().map(|a| &a.value);
                return self
                    .stream_whole(&steps, root, item, name, sep, ty, line)
                    .map(Some);
            }
            ("contains" | "index_of", [v]) => {
                return (self.stream_find(&steps, root, item, name, &v.value, ty, line)).map(Some);
            }
            (m, [.., _]) if ends(m) => {
                let Some(f) = self.loop_fn(m, args) else {
                    return Err(self.unsupported(format!("`{name}` on a stream"), span));
                };
                let list = self.list_type(item);
                let none = self.at(K::List(Vec::new()), list, line);
                self.stream_stop = true;
                let looped = self.list_loop(m, none, f, ty, span);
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
        // A function given that can fail has set the call's error: a
        // failed read sets it too.
        let given = self.pending_error.take();
        let failed = self.read_error(&steps, root, given, line)?;
        let into = failed.as_ref().map(|f| f.0);
        read.extend(self.stream_loop(&steps, root, var, body, line, into)?);
        // The stream and its steps are worked out before the method's own
        // arguments.
        let each = read.pop();
        b.stmts.splice(i..i, each);
        b.stmts.splice(0..1, read);
        if let Some(start) = failed.as_ref().and_then(|f| f.1.clone()) {
            b.stmts.insert(0, start);
        }
        self.pending_error = given;
        self.reads_fail(&failed);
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
    pub(crate) fn stream_whole(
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
            let picked = if item.is_int() {
                let op = if name == "min" { BinOp::Lt } else { BinOp::Gt };
                let better = K::Binary(op, Box::new(x.clone()), Box::new(kept));
                let better = self.at(better, Type::Bool, line);
                let value = |e| Block {
                    stmts: Vec::new(),
                    value: Some(Box::new(e)),
                };
                let new = self.at(K::Some(Box::new(x.clone())), ty, line);
                let pick = K::If(Box::new(better), value(new), value(best.clone()));
                Ok(self.at(pick, ty, line))
            } else {
                let list = self.list_type(item);
                let two = self.at(K::List(vec![kept, x.clone()]), list, line);
                match self.more_method(name, vec![two], ty, line) {
                    Some(picked) => picked,
                    None => {
                        return Err(self.unsupported(format!("`{name}` on this stream"), root.span));
                    }
                }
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
        let failed = self.read_error(steps, root, None, line)?;
        let into = failed.as_ref().map(|f| f.0);
        stmts.extend(failed.as_ref().and_then(|f| f.1.clone()));
        stmts.extend(self.stream_loop(steps, root, var, round, line, into)?);
        self.reads_fail(&failed);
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
    /// over a receiver or a stream with no steps (`receive_loop`). A
    /// header with `try` or `catch` around a chain that opens the stream
    /// takes its failed open or read (14.3).
    pub(crate) fn stream_for(
        &mut self,
        pattern: &'a ast::Pattern,
        iter: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let chain = match &iter.kind {
            ast::ExprKind::Try { expr, .. } | ast::ExprKind::Catch { expr, .. } => expr,
            _ => iter,
        };
        let (steps, root) = self.stream_steps(chain)?;
        if steps.is_empty() {
            return self.receive_loop(pattern, iter, body, out);
        }
        let line = self.line(iter.span);
        // A step's error is kept, and the header takes it after the loop.
        let handled = !std::ptr::eq(chain, iter);
        let mut kept = None;
        if handled && let Some(own) = self.step_error(&steps)? {
            let held = self.held_error(own);
            let e = self.new_local(held);
            out.push(Stmt::Let(e, self.at(K::None, held, line)));
            kept = Some((e, (held != own).then_some(own)));
        }
        let failed = (handled && (kept.is_some() || self.can_fail(root)))
            .then_some(Failed::Header(iter, kept.map(|k| k.0)));
        let item = self.stream_item(&steps, root)?;
        let (var, b) = self.each_item(pattern, item, body)?;
        out.extend(self.stream_loop(&steps, root, var, b, line, failed)?);
        if let Some((e, plain)) = kept {
            // One round at most: the header's `catch` leaves with `break`.
            let cond = self.failed(e, line);
            let body = self.header_failed(iter, e, plain, line)?;
            out.push(Stmt::While { cond, body });
        }
        Ok(())
    }

    /// The body of a `for` whose items are read in the local it gives.
    pub(crate) fn each_item(
        &mut self,
        pattern: &'a ast::Pattern,
        item: Type,
        body: &'a ast::Block,
    ) -> Lowered<(Local, Block)> {
        let var = self.new_local(item);
        let mut b = Block::default();
        match &pattern.kind {
            ast::PatternKind::Binding(id) => self.bind(id, var),
            ast::PatternKind::Wildcard => {}
            _ => self.destructure(pattern, var, item, &mut b.stmts)?,
        }
        self.block_into(body, false, &mut b)?;
        Ok((var, b))
    }

    /// `contains(v)` or `index_of(v)` at the end of a stream's steps: the
    /// first item equal to `v` ends the loop, as on a list.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stream_find(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        name: &str,
        wanted: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        // `v` is worked out before the stream is read.
        let v = self.expr(wanted)?;
        let v = self.coerce(v, item)?;
        let w = self.new_local(item);
        let (var, count) = (self.new_local(item), self.new_local(Type::I64));
        let acc = self.new_local(ty);
        let (start, found) = match name {
            "contains" => (K::Bool(false), K::Bool(true)),
            _ => (K::None, K::Some(Box::new(self.local_expr(count, line)))),
        };
        let (x, wanted) = (self.local_expr(var, line), self.local_expr(w, line));
        let equal = if item.is_int() {
            K::Binary(BinOp::Eq, Box::new(x), Box::new(wanted))
        } else {
            // Equal as the list's own method finds it.
            let list = self.list_type(item);
            let one = self.at(K::List(vec![x]), list, line);
            let place = self.shapes_intern(ir::Shape::Optional(Type::I64));
            let at = K::Rt(kavach_kir::RtOp::ListIndexOf, vec![one, wanted]);
            K::IsSome(Box::new(self.at(at, place, line)))
        };
        let equal = self.at(equal, Type::Bool, line);
        let mut set = self.assign(acc, self.at(found, ty, line));
        set.stmts.push(Stmt::Break);
        let step = K::Binary(
            BinOp::Add,
            Box::new(self.local_expr(count, line)),
            Box::new(self.at(K::Int(1), Type::I64, line)),
        );
        let mut round = vec![Stmt::Expr(self.at(
            K::If(Box::new(equal), set, Block::default()),
            Type::Unit,
            line,
        ))];
        round.extend(self.assign(count, self.at(step, Type::I64, line)).stmts);
        let round = Block {
            stmts: round,
            value: None,
        };
        let mut stmts = vec![
            Stmt::Let(w, v),
            Stmt::Let(count, self.at(K::Int(0), Type::I64, line)),
            Stmt::Let(acc, self.at(start, ty, line)),
        ];
        let failed = self.read_error(steps, root, None, line)?;
        let into = failed.as_ref().map(|f| f.0);
        stmts.extend(failed.as_ref().and_then(|f| f.1.clone()));
        stmts.extend(self.stream_loop(steps, root, var, round, line, into)?);
        self.reads_fail(&failed);
        let value = Some(Box::new(self.local_expr(acc, line)));
        Ok(self.at(K::Block(Block { stmts, value }), ty, line))
    }
}
