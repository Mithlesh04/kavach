// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list method's loop over a range written where it is read, with the
//! quiet steps before it that can't fail (spec 6.1): the loop counts
//! through the range, so no list is made, whichever passes are on.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `(a..b).sum(f)` and the other loops of a list's methods over a
    /// range written where it is read: the loop counts through the range,
    /// so its list is never made (spec 6.1). The `map` and `filter` steps
    /// before it that are quiet and can't fail join it here, so such a
    /// chain builds no list even with every optional pass off. `None` for
    /// numbers wider than 64 bits, a sum spread over cores, and methods
    /// that need an item's index.
    pub(crate) fn range_loop(
        &mut self,
        method: &str,
        base: &'a ast::Expr,
        f: &'a ast::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<Option<ir::Expr>> {
        // Kept from the loops in the range's ends.
        let from = self.fold_from.take();
        let mut steps = Vec::new();
        let mut range = base;
        while let ast::ExprKind::Call { callee, args, .. } = &range.kind
            && let ast::ExprKind::Field {
                base: inner, name, ..
            } = &callee.kind
            && let [g] = &args[..]
            && matches!(name.name.as_str(), "map" | "filter")
            && let key = (range.span.start, range.span.end)
            && !self.c.gpu_maps.contains(&key)
            && (self.c.chain_steps.get(&key)).is_some_and(|s| !s.loud && !s.risky)
        {
            steps.push((range, name.name.as_str(), &g.value));
            range = inner;
        }
        let ast::ExprKind::Binary(
            op @ (ast::BinaryOp::Range | ast::BinaryOp::RangeInclusive),
            lo,
            hi,
        ) = &range.kind
        else {
            return Ok(None);
        };
        let Some(Shape::List(item)) = self.ty_of(range).map(|t| self.shapes.shape(t).cloned())?
        else {
            return Ok(None);
        };
        let list_ty = self.ty_of(base)?;
        if item.is_ref() || method.ends_with("index") || self.spread_sum == Some(span) {
            return Ok(None);
        }
        let line = self.line(span);
        // A range inside its ends sets no error of this one's.
        let error = self.range_error.take();
        let ends = self.expr(lo).and_then(|lo| Ok((lo, self.expr(hi)?)));
        self.range_error = error;
        let (start, end) = ends?;
        let (start, end) = (self.coerce(start, item)?, self.coerce(end, item)?);
        let mut head = Vec::new();
        let (start, end) = self.held_ends(start, end, &mut head);
        // The method's loop over a list never made: `let src = []` goes,
        // and `for item in src` counts through the range instead.
        let none = self.at(K::List(Vec::new()), list_ty, line);
        self.fold_from = from;
        let mut looped = self.list_loop(method, none, f, ty, span)?;
        let K::Block(b) = &mut looped.kind else {
            return Err(self.unsupported("this range", span));
        };
        let at_loop = (b.stmts.iter()).position(|s| matches!(s, Stmt::ForEach { .. }));
        let (Some(i), Some(Stmt::Let(..))) = (at_loop, b.stmts.first()) else {
            return Err(self.unsupported("this range", span));
        };
        let Stmt::ForEach { var, body, .. } = b.stmts.remove(i) else {
            unreachable!("found above")
        };
        let (var, body) = self.through_steps(&steps, var, body, item, line, &mut head)?;
        let inclusive = *op == ast::BinaryOp::RangeInclusive;
        b.stmts.insert(
            i,
            Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body,
            },
        );
        b.stmts.remove(0);
        head.append(&mut b.stmts);
        b.stmts = head;
        Ok(Some(looped))
    }

    /// A range loop's body for the number in a new local, run through
    /// `steps` (written last first) before `body`, which reads `var`: each
    /// `map` gives the next value, each `filter` keeps the rest to its
    /// items; a stream's steps too (`lower_streams.rs`). Gives the loop's
    /// variable and body; what goes before the loop goes in `before`.
    pub(crate) fn through_steps(
        &mut self,
        steps: &[(&'a ast::Expr, &str, &'a ast::Expr)],
        var: Local,
        body: Block,
        item: Type,
        line: u32,
        before: &mut Vec<Stmt>,
    ) -> Lowered<(Local, Block)> {
        if steps.is_empty() {
            return Ok((var, body));
        }
        let n = self.new_local(item);
        let mut cur = n;
        let mut layers = Vec::new();
        for (call, name, g) in steps.iter().rev() {
            let v = self.each_round(g, vec![self.local_expr(cur, line)], line, before)?;
            if *name == "filter" {
                layers.push(Err(v));
                continue;
            }
            let Some(Shape::List(want) | Shape::Reader(want)) =
                self.ty_of(call).map(|t| self.shapes.shape(t).cloned())?
            else {
                return Err(self.unsupported("this chain", call.span));
            };
            let l = self.new_local(want);
            layers.push(Ok(Stmt::Let(l, self.coerce(v, want)?)));
            cur = l;
        }
        let mut stmts = vec![Stmt::Let(var, self.local_expr(cur, line))];
        stmts.extend(body.stmts);
        let mut inner = Block { stmts, value: None };
        for layer in layers.into_iter().rev() {
            inner = match layer {
                Ok(set) => Block {
                    stmts: std::iter::once(set).chain(inner.stmts).collect(),
                    value: None,
                },
                Err(keep) => {
                    let kept = K::If(Box::new(keep), inner, Block::default());
                    Block {
                        stmts: vec![Stmt::Expr(self.at(kept, Type::Unit, line))],
                        value: None,
                    }
                }
            };
        }
        Ok((n, inner))
    }
}
