// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `(a..b).map(f)` on the GPU (spec 15.2): the range's numbers are never
//! made into a list. `GpuMap` gets the range's ends as a tuple `(a, b,
//! inclusive)` of `Int32`s or `UInt32`s, and each thread works its number
//! out from the start and its place (`compiler/backend/wgsl`). Only the
//! CPU, when it runs the `map`, makes the list (`lower_range.rs`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_gpu::Source;
use kavach_ast::{self as ast, BinaryOp};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `(a..b).map(f)` that may run on the GPU, or `None` when `base`
    /// isn't such a range.
    pub(crate) fn gpu_range_map(
        &mut self,
        base: &'a ast::Expr,
        f: &'a ast::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<Option<ir::Expr>> {
        if self.gpu_range(base)?.is_none() {
            return Ok(None);
        }
        let closure = self.gpu_closure(f)?;
        let source = self.gpu_source(base)?;
        if !matches!(closure.kind, K::Closure { .. }) {
            // A function value: the CPU maps the range's list.
            let line = self.line(span);
            let cpu = self.list_loop("map", source.cpu, f, ty, span)?;
            let block = ir::Block {
                stmts: vec![source.hold],
                value: Some(Box::new(cpu)),
            };
            return Ok(Some(self.at(K::Block(block), ty, line)));
        }
        let op = RtOp::GpuMap;
        self.gpu_or_cpu(op, "map", source, closure, f, ty, span)
            .map(Some)
    }

    /// What a GPU `map` of `list` reads: the list, held in a local, or a
    /// range's ends of 32-bit whole numbers, with no list made.
    pub(crate) fn gpu_source(&mut self, list: &'a ast::Expr) -> Lowered<Source> {
        let line = self.line(list.span);
        let Some((lo, hi, inclusive, list_ty)) = self.gpu_range(list)? else {
            let list = self.expr(list)?;
            let held = self.new_local(list.ty);
            return Ok(Source {
                hold: Stmt::Let(held, list),
                gpu: self.local_expr(held, line),
                cpu: self.local_expr(held, line),
            });
        };
        let Some(Shape::List(item)) = self.shapes.shape(list_ty).cloned() else {
            return Err(self.unsupported("this range", list.span));
        };
        let start = self.expr(lo)?;
        let start = self.coerce(start, item)?;
        let end = self.expr(hi)?;
        let end = self.coerce(end, item)?;
        let ends = self.shapes_intern(Shape::Tuple(vec![item, item, Type::Bool]));
        let held = self.new_local(ends);
        let flag = self.at(K::Bool(inclusive), Type::Bool, line);
        let tuple = self.at(K::Tuple(vec![start, end, flag]), ends, line);
        let end_of = |me: &Self, k| {
            let get = K::GetField(Box::new(me.local_expr(held, line)), k);
            me.at(get, item, line)
        };
        let (start, end) = (end_of(self, 0), end_of(self, 1));
        let cpu = self.range_list_of(start, end, inclusive, list_ty, None, line)?;
        Ok(Source {
            hold: Stmt::Let(held, tuple),
            gpu: self.local_expr(held, line),
            cpu,
        })
    }

    /// `a..b` or `a..=b` as a list of `Int32`s or `UInt32`s: its ends,
    /// whether `..=`, and the list's type.
    fn gpu_range(
        &mut self,
        e: &'a ast::Expr,
    ) -> Lowered<Option<(&'a ast::Expr, &'a ast::Expr, bool, Type)>> {
        let ast::ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), lo, hi) =
            &e.kind
        else {
            return Ok(None);
        };
        if matches!(hi.kind, ast::ExprKind::Infinity) {
            return Ok(None);
        }
        let ty = self.ty_of(e)?;
        let item = match self.shapes.shape(ty) {
            Some(Shape::List(t)) => *t,
            _ => return Ok(None),
        };
        let inclusive = *op == BinaryOp::RangeInclusive;
        Ok(matches!(item, Type::I32 | Type::U32).then_some((&**lo, &**hi, inclusive, ty)))
    }
}
