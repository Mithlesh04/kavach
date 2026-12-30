// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `s[a:b:step]` on a stream in the loop that reads it (spec 2.22): a
//! count of the items read, and the place of the next one the slice
//! gives. The loop ends once that place is the slice's end, before it
//! reads another item.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Stmt, Type};
use kavach_runtime_core::slices::STREAM_STEP;

/// A slice's locals: the place of the next item read, the place of the
/// next one given, where the slice ends and its step.
#[derive(Clone, Copy)]
pub(crate) struct Slice {
    at: Local,
    wanted: Local,
    end: Local,
    step: Local,
}

impl<'a> Lowerer<'a> {
    /// The locals of slice `part`, set by statements in `setup`, which
    /// panic on a step below 1.
    pub(crate) fn slice_start(
        &mut self,
        part: &'a ast::Expr,
        line: u32,
        setup: &mut Vec<Stmt>,
    ) -> Lowered<Slice> {
        let ast::ExprKind::Part { start, end, step } = &part.kind else {
            return Err(self.unsupported("this slice", part.span));
        };
        let mut held = Vec::new();
        for (x, missing) in [(start, 0), (end, i64::MAX), (step, 1)] {
            let v = match x.as_deref() {
                Some(x) => self.expr(x)?,
                None => self.at(K::Int(i128::from(missing)), Type::I64, line),
            };
            let v = self.coerce(v, Type::I64)?;
            let l = self.new_local(Type::I64);
            setup.push(Stmt::Let(l, v));
            held.push(l);
        }
        let (wanted, end, step) = (held[0], held[1], held[2]);
        let at = self.new_local(Type::I64);
        setup.push(Stmt::Let(at, self.int_at(0, line)));
        // A step below 1 panics; a start below 0 is before the first item.
        let low = self.local_is(BinOp::Lt, step, 1, line);
        let stop = self.at(K::Panic(STREAM_STEP.to_string()), Type::Unit, line);
        setup.push(self.do_if(low, vec![Stmt::Expr(stop)], line));
        let before = self.local_is(BinOp::Lt, wanted, 0, line);
        let first = self.assign(wanted, self.int_at(0, line)).stmts;
        setup.push(self.do_if(before, first, line));
        Ok(Slice {
            at,
            wanted,
            end,
            step,
        })
    }

    /// `if wanted >= end { break }`.
    pub(crate) fn slice_ended(&mut self, s: Slice, line: u32) -> Stmt {
        let (wanted, end) = (
            self.local_expr(s.wanted, line),
            self.local_expr(s.end, line),
        );
        let ended = K::Binary(BinOp::Ge, Box::new(wanted), Box::new(end));
        let ended = self.at(ended, Type::Bool, line);
        self.do_if(ended, vec![Stmt::Break], line)
    }

    /// One item that reaches the slice: counted, and given to `inner` when
    /// the slice holds it. The items of one `flat_map` list come with no
    /// read between them, so the slice's end is looked for here too.
    pub(crate) fn slice_round(&mut self, s: Slice, inner: Block, line: u32) -> Block {
        let (at, wanted) = (self.local_expr(s.at, line), self.local_expr(s.wanted, line));
        let held = K::Binary(BinOp::Eq, Box::new(at.clone()), Box::new(wanted.clone()));
        let held = self.at(held, Type::Bool, line);
        let here = self.new_local(Type::Bool);
        let one = self.int_at(1, line);
        let next = K::Binary(BinOp::Add, Box::new(at), Box::new(one));
        let count = self.assign(s.at, self.at(next, Type::I64, line)).stmts;
        // The next place wanted, or the end when that is as far or nearer.
        let (end, step) = (self.local_expr(s.end, line), self.local_expr(s.step, line));
        let left = K::Binary(BinOp::Sub, Box::new(end.clone()), Box::new(wanted.clone()));
        let left = self.at(left, Type::I64, line);
        let last = K::Binary(BinOp::Le, Box::new(left), Box::new(step.clone()));
        let last = self.at(last, Type::Bool, line);
        let sum = K::Binary(BinOp::Add, Box::new(wanted), Box::new(step));
        let sum = self.at(sum, Type::I64, line);
        let value = |e| Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        };
        let moved = K::If(Box::new(last), value(end), value(sum));
        let mut given = self.assign(s.wanted, self.at(moved, Type::I64, line)).stmts;
        given.extend(inner.stmts);
        let mut stmts = vec![self.slice_ended(s, line), Stmt::Let(here, held)];
        stmts.extend(count);
        let here = self.local_expr(here, line);
        stmts.push(self.do_if(here, given, line));
        Block { stmts, value: None }
    }

    fn int_at(&self, n: i128, line: u32) -> ir::Expr {
        self.at(K::Int(n), Type::I64, line)
    }

    /// `local op n`.
    fn local_is(&self, op: BinOp, local: Local, n: i128, line: u32) -> ir::Expr {
        let (x, n) = (self.local_expr(local, line), self.int_at(n, line));
        self.at(K::Binary(op, Box::new(x), Box::new(n)), Type::Bool, line)
    }

    /// `if cond { stmts }`.
    fn do_if(&self, cond: ir::Expr, stmts: Vec<Stmt>, line: u32) -> Stmt {
        let then = Block { stmts, value: None };
        Stmt::Expr(self.at(
            K::If(Box::new(cond), then, Block::default()),
            Type::Unit,
            line,
        ))
    }
}
