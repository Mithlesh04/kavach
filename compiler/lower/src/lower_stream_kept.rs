// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A stream's steps kept as a value in native code (spec 2.22): given to
//! a function, held in a variable or returned, as in
//! `json.items(src.map(f))`, rather than read where they are written. The
//! steps become a closure that gives the next item, or `none` at the
//! end, and the stream the runtime makes from it calls it for each item
//! (`RtOp::ReaderFromFn`, `runtime/native/src/rt_streams.rs`). A slice,
//! and the lists a `flat_map`'s function gives, keep a place between
//! items, so each is a stream of the runtime's own over the steps before
//! it (`RtOp::ReaderSlice`, `RtOp::ReaderFlat`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_streams::Steps;
use kavach_ast as ast;
use kavach_checker::STREAM_SLICE;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type, UnOp};

/// What a kept step does with each item.
#[derive(Clone, Copy, PartialEq)]
enum Kept {
    Map,
    Filter,
    /// `enumerate`: pairs it with the next item of a stream of counts.
    Count,
}

impl<'a> Lowerer<'a> {
    /// The chain of steps `call` as a stream value. Its source and the
    /// steps' functions are worked out here, once; a source opened by a
    /// call that can fail sends a failed open to the `try` or `catch`
    /// around `call` (`pending_error`), and a failed read later panics.
    pub(crate) fn kept_steps(&mut self, call: &'a ast::Expr) -> Lowered<ir::Expr> {
        let line = self.line(call.span);
        let (mut steps, mut root) = self.stream_steps(call)?;
        // The steps before the last slice or `flat_map` are a stream of
        // their own; one written last is made from them below.
        let own = |name: &str| name == STREAM_SLICE || name == "flat_map";
        let last = steps.first().copied().filter(|s| own(s.1));
        let from = usize::from(last.is_some());
        if let Some(i) = steps[from..].iter().position(|s| own(s.1)) {
            root = steps[from + i].0;
            steps.truncate(from + i);
        }
        steps.drain(..from);
        let ty = self.ty_of(call)?;
        let Some(Shape::Reader(out)) = self.shapes.shape(ty).cloned() else {
            return Err(self.unsupported("this stream", call.span));
        };
        let opened = match self.can_fail(root) {
            true => Some(self.outcome(root)?),
            false => None,
        };
        let reader = match &opened {
            Some(o) => self.local_expr(o.value, line),
            None => self.expr(root)?,
        };
        let Some(Shape::Reader(item)) = self.shapes.shape(reader.ty).cloned() else {
            return Err(self.unsupported("this stream", root.span));
        };
        let made = match last {
            Some((_, STREAM_SLICE, Some(part))) => {
                let reader = self.steps_closure(reader, item, &steps, None, call.span)?;
                let words = self.part_words(part, line)?;
                self.at(K::Rt(RtOp::ReaderSlice, vec![reader, words]), ty, line)
            }
            Some((_, _, Some(g))) => {
                let flat = Some((g, self.list_type(out)));
                let f = self.steps_closure(reader, item, &steps, flat, call.span)?;
                self.at(K::Rt(RtOp::ReaderFlat, vec![f]), ty, line)
            }
            _ => self.steps_closure(reader, item, &steps, None, call.span)?,
        };
        let Some(o) = opened else {
            let mut own = None;
            let fns = steps.iter().chain(&last).filter(|s| s.1 != STREAM_SLICE);
            for f in fns.filter_map(|s| s.2) {
                let ty = self.ty_of(f)?;
                own = own.or(self.fn_error(ty));
            }
            return Ok(match own {
                Some(own) => self.never_fails_here(made, own),
                None => made,
            });
        };
        // The open failed: no stream, and the error is the call's.
        let none = Block {
            stmts: Vec::new(),
            value: Some(Box::new(self.zero_of(ty, line))),
        };
        let some = Block {
            stmts: Vec::new(),
            value: Some(Box::new(made)),
        };
        let choice = self.at(
            K::If(Box::new(self.failed(o.error, line)), none, some),
            ty,
            line,
        );
        self.pending_error = Some(o.error);
        Ok(self.at(
            K::Block(Block {
                stmts: vec![o.stmt],
                value: Some(Box::new(choice)),
            }),
            ty,
            line,
        ))
    }

    /// Stream `reader` of items of type `item` with `steps` (`map`,
    /// `filter` and `enumerate`, the last written first), as a stream:
    /// `reader` itself with none. With `flat`, a `flat_map`'s function and
    /// the type of its lists, the closure that gives its next list.
    fn steps_closure(
        &mut self,
        reader: ir::Expr,
        item: Type,
        steps: &Steps<'a>,
        flat: Option<(&'a ast::Expr, Type)>,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        if steps.is_empty() && flat.is_none() {
            return Ok(reader);
        }
        let mut captures = vec![reader];
        let mut kinds = Vec::new();
        let mut out = item;
        for (step, name, g) in steps.iter().rev() {
            out = match self.ty_of(step).map(|t| self.shapes.shape(t).cloned())? {
                Some(Shape::Reader(t)) => t,
                _ => return Err(self.unsupported("this stream", step.span)),
            };
            let (kind, f) = match (*name, g) {
                ("map", Some(g)) => (Kept::Map, self.expr(g)?),
                ("filter", Some(g)) => (Kept::Filter, self.expr(g)?),
                // The counts are a stream of their own, read with it.
                ("enumerate", None) => (Kept::Count, self.counts(line)),
                _ => return Err(self.unsupported("this stream", step.span)),
            };
            kinds.push((kind, f.ty, out));
            captures.push(f);
        }
        if let Some((g, list)) = flat {
            out = list;
            let f = self.expr(g)?;
            kinds.push((Kept::Map, f.ty, list));
            captures.push(f);
        }
        let func = self.next_item_fn(&captures, &kinds, item, out, line, span)?;
        let env = self.shapes_intern(Shape::Closure(captures.iter().map(|c| c.ty).collect()));
        let opt = self.shapes_intern(Shape::Optional(out));
        let fn_ty = self.shapes_intern(Shape::Func(Vec::new(), opt, None));
        let closure = self.at(
            K::Closure {
                func,
                env,
                captures,
            },
            fn_ty,
            line,
        );
        if flat.is_some() {
            return Ok(closure);
        }
        let ty = self.shapes_intern(Shape::Reader(out));
        Ok(self.at(K::Rt(RtOp::ReaderFromFn, vec![closure]), ty, line))
    }

    /// Kept stream `made`, with a step that can fail with `own`: the
    /// `try` or `catch` around it finds no error, as no step has run.
    fn never_fails_here(&mut self, made: ir::Expr, own: Type) -> ir::Expr {
        let (line, ty, err) = (made.line, made.ty, self.held_error(own));
        let error = self.new_local(err);
        self.pending_error = Some(error);
        let none = Stmt::Let(error, self.at(K::None, err, line));
        let block = Block {
            stmts: vec![none],
            value: Some(Box::new(made)),
        };
        self.at(K::Block(block), ty, line)
    }

    /// `call` of a kept step's function, which can fail with `own`: its
    /// value, after the statements that make it. The stream is read after
    /// the `try` or `catch` around its steps ended, so an error is a
    /// panic (spec 2.22).
    fn or_panic(&mut self, call: ir::Expr, own: Type, round: &mut Vec<Stmt>) -> ir::Expr {
        let (line, ret, err) = (call.line, call.ty, self.held_error(own));
        let (value, error) = (self.new_local(ret), self.new_local(err));
        let why = vec![
            self.text_expr("a step of this stream failed: ", line),
            self.local_expr(error, line),
        ];
        let text = self.str_type();
        let why = self.at(K::Format(why), text, line);
        let panic = self.at(K::Rt(RtOp::PanicText, vec![why]), Type::Unit, line);
        let check = K::If(
            Box::new(self.failed(error, line)),
            crate::lower_expr::wrap(panic, false),
            Block::default(),
        );
        round.push(Stmt::LetResult { value, error, call });
        round.push(Stmt::Expr(self.at(check, Type::Unit, line)));
        self.local_expr(value, line)
    }

    /// The stream 0, 1, 2 and on.
    fn counts(&mut self, line: u32) -> ir::Expr {
        let range = self.range_type(Type::I64);
        let end = K::Int(i128::from(i64::MAX));
        let fields = vec![
            self.at(K::Int(0), Type::I64, line),
            self.at(end, Type::I64, line),
            self.at(K::Bool(false), Type::Bool, line),
        ];
        let range = self.at(K::Record { variant: 0, fields }, range, line);
        let ty = self.shapes_intern(Shape::Reader(Type::I64));
        self.at(K::Rt(RtOp::ReaderOf, vec![range]), ty, line)
    }

    /// The closure function that gives the next item of a kept chain: it
    /// reads the reader (capture 0) and runs each item through the step
    /// functions (the captures after it; `kinds` says for each what it
    /// does, its type and the type of the items it gives).
    fn next_item_fn(
        &mut self,
        captures: &[ir::Expr],
        kinds: &[(Kept, Type, Type)],
        item: Type,
        out: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::FuncId> {
        let opt = self.shapes_intern(Shape::Optional(out));
        let env_ty = self.shapes_intern(Shape::Closure(captures.iter().map(|c| c.ty).collect()));
        let item_opt = self.shapes_intern(Shape::Optional(item));
        let saved = self.save_function(opt);
        let env = self.new_local(env_ty);
        let field = |me: &Self, i: usize, t: Type| {
            me.at(
                K::GetField(Box::new(me.local_expr(env, line)), i as u32 + 1),
                t,
                line,
            )
        };
        let got = self.new_local(item_opt);
        let next = K::Rt(RtOp::ReaderNext, vec![field(self, 0, captures[0].ty)]);
        let present = self.at(
            K::IsSome(Box::new(self.local_expr(got, line))),
            Type::Bool,
            line,
        );
        let ended = self.at(K::Unary(UnOp::Not, Box::new(present)), Type::Bool, line);
        let end = Block {
            stmts: vec![Stmt::Return(Some(self.at(K::None, opt, line)))],
            value: None,
        };
        let mut x = self.new_local(item);
        let mut round = vec![
            Stmt::Let(got, self.at(next, item_opt, line)),
            Stmt::Expr(self.at(
                K::If(Box::new(ended), end, Block::default()),
                Type::Unit,
                line,
            )),
            Stmt::Let(
                x,
                self.at(K::Unwrap(Box::new(self.local_expr(got, line))), item, line),
            ),
        ];
        for (i, (kind, f_ty, made)) in kinds.iter().enumerate() {
            if *kind == Kept::Count {
                let opt = self.shapes_intern(Shape::Optional(Type::I64));
                let next = K::Rt(RtOp::ReaderNext, vec![field(self, i + 1, *f_ty)]);
                let next = K::Unwrap(Box::new(self.at(next, opt, line)));
                let count = self.at(next, Type::I64, line);
                let pair = K::Tuple(vec![count, self.local_expr(x, line)]);
                let y = self.new_local(*made);
                round.push(Stmt::Let(y, self.at(pair, *made, line)));
                x = y;
                continue;
            }
            let (params, ret) = self.fn_parts(*f_ty, span)?;
            let mut arg = self.local_expr(x, line);
            if let Some(p) = params.first() {
                arg = self.coerce(arg, *p)?;
            }
            let called = K::CallValue(Box::new(field(self, i + 1, *f_ty)), vec![arg]);
            let mut called = self.at(called, ret, line);
            if let Some(own) = self.fn_error(*f_ty) {
                called = self.or_panic(called, own, &mut round);
            }
            if *kind == Kept::Filter {
                let skip = Block {
                    stmts: vec![Stmt::Continue],
                    value: None,
                };
                let dropped = self.at(K::Unary(UnOp::Not, Box::new(called)), Type::Bool, line);
                let dropped = K::If(Box::new(dropped), skip, Block::default());
                round.push(Stmt::Expr(self.at(dropped, Type::Unit, line)));
            } else {
                let y = self.new_local(*made);
                round.push(Stmt::Let(y, self.coerce(called, *made)?));
                x = y;
            }
        }
        let given = self.coerce(self.local_expr(x, line), out)?;
        round.push(Stmt::Return(Some(self.at(
            K::Some(Box::new(given)),
            opt,
            line,
        ))));
        let cond = self.at(K::Bool(true), Type::Bool, line);
        let body = Block {
            stmts: vec![Stmt::While {
                cond,
                body: Block {
                    stmts: round,
                    value: None,
                },
            }],
            value: Some(Box::new(self.at(K::None, opt, line))),
        };
        let f = ir::Function {
            name: "a stream's next item".into(),
            params: vec![env],
            ret: opt,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line,
            fails: false,
            external: None,
            variadic: false,
        };
        self.restore_function(saved);
        Ok(self.add_function(f))
    }
}
