// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A stream's steps kept as a value in native code (spec 2.22): given to
//! a function, held in a variable or returned, as in
//! `json.items(src.map(f))`, rather than read where they are written. The
//! steps become a closure that gives the next item, or `none` at the
//! end, and the stream the runtime makes from it calls it for each item
//! (`RtOp::ReaderFromFn`, `runtime/native/src/rt_streams.rs`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type, UnOp};

impl<'a> Lowerer<'a> {
    /// The chain of steps `call` as a stream value. Its source and the
    /// steps' functions are worked out here, once; a source opened by a
    /// call that can fail sends a failed open to the `try` or `catch`
    /// around `call` (`pending_error`), and a failed read later panics.
    pub(crate) fn kept_steps(&mut self, call: &'a ast::Expr) -> Lowered<ir::Expr> {
        let line = self.line(call.span);
        let (steps, root) = self.stream_steps(call)?;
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
        let mut captures = vec![reader];
        let mut kinds = Vec::new();
        for (step, name, g) in steps.iter().rev() {
            let ("map" | "filter", Some(g)) = (*name, g) else {
                let what = format!("`{name}` on a stream kept as a value");
                return Err(self.unsupported(what, step.span));
            };
            let f = self.expr(g)?;
            if self.fn_error(f.ty).is_some() {
                let what = "a function that can fail, on a stream kept as a value";
                return Err(self.unsupported(what, g.span));
            }
            let made = match self.ty_of(step).map(|t| self.shapes.shape(t).cloned())? {
                Some(Shape::Reader(t)) => t,
                _ => return Err(self.unsupported("this stream", step.span)),
            };
            kinds.push((*name == "filter", f.ty, made));
            captures.push(f);
        }
        let func = self.next_item_fn(&captures, &kinds, item, out, line, call.span)?;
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
        let made = self.at(K::Rt(RtOp::ReaderFromFn, vec![closure]), ty, line);
        let Some(o) = opened else {
            return Ok(made);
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

    /// The closure function that gives the next item of a kept chain: it
    /// reads the reader (capture 0) and runs each item through the step
    /// functions (the captures after it; `kinds` says for each whether
    /// it is a `filter`, its type and the type of the items it gives).
    fn next_item_fn(
        &mut self,
        captures: &[ir::Expr],
        kinds: &[(bool, Type, Type)],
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
        for (i, (filter, f_ty, made)) in kinds.iter().enumerate() {
            let (params, ret) = self.fn_parts(*f_ty, span)?;
            let mut arg = self.local_expr(x, line);
            if let Some(p) = params.first() {
                arg = self.coerce(arg, *p)?;
            }
            let called = K::CallValue(Box::new(field(self, i + 1, *f_ty)), vec![arg]);
            let called = self.at(called, ret, line);
            if *filter {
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
