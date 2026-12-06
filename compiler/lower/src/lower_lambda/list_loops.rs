// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list's methods that take a lambda, as one loop over the list (spec
//! 2.2, 14.2), for `lower_lambda.rs`. A sum of floats is exact: the
//! runtime keeps it (`exact_sums.rs`). A lambda that can fail is
//! inlined too: its error leaves the loop (spec 5.2, decision 0085).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type, UnOp};
use kavach_kir::walk::{self, Part};

impl<'a> Lowerer<'a> {
    /// `filter`, `map`, `flat_map`, `any`, `all` and `sum` with lambda `f`,
    /// as a loop over the list.
    pub(crate) fn list_loop(
        &mut self,
        method: &str,
        list: ir::Expr,
        f: &'a ast::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let Some(Shape::List(item_ty)) = self.shapes.shape(list.ty).cloned() else {
            return Err(self.unsupported(format!("`{method}` here"), span));
        };
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let src = self.new_local(list.ty);
        let (item, index, acc) = (
            self.new_local(item_ty),
            self.new_local(Type::I64),
            self.new_local(ty),
        );
        let start = match method {
            "filter" | "map" | "flat_map" => K::List(Vec::new()),
            "find" | "find_index" | "find_last_index" => K::None,
            "for_each" => K::Block(Block::default()),
            "any" => K::Bool(false),
            "all" => K::Bool(true),
            _ if ty.is_float() => K::Float(0.0),
            // `kv_dec_new` makes a `BigInt` too, by the type: a sum of
            // a type wider than 64 bits starts there (spec 2.1).
            _ if matches!(self.shapes.shape(ty), Some(Shape::Decimal | Shape::BigInt)) => {
                K::Decimal("0".into())
            }
            _ => K::Int(0),
        };
        // `on cores xs.sum(f)` (spec 14.2): each round a flat list of
        // statements, so `par.rs` can spread it; on the list's line, the
        // mark it looks for.
        let spread = method == "sum" && self.spread_sum == Some(span);
        let list = ir::Expr {
            line: if spread { line } else { list.line },
            ..list
        };
        let mut stmts = vec![Stmt::Let(src, list), Stmt::Let(acc, at(start, ty))];
        // A sum of floats is exact, rounded once (spec 14.2): the runtime
        // keeps it, and is given the values a few thousand at a time.
        let exact = (method == "sum" && ty.is_float()).then(|| self.exact_sum(&mut stmts, line));
        let item_value = self.local_expr(item, line);
        // A function that can fail ends the loop at its first error (spec
        // 5.2): a lambda written here is inlined, any other is called.
        let mut rounds = None;
        if !spread && self.passes.on("lambdas") {
            rounds = self.inlined_failing(f, item_value.clone())?;
        }
        if rounds.is_none() {
            rounds = self.failing_rounds(f, item_value.clone())?;
        }
        let (value, round) = match rounds {
            Some((setup, round, value)) => {
                stmts.extend(setup);
                (value, round)
            }
            None => (self.inline_lambda(f, vec![item_value], line)?, Vec::new()),
        };
        let (value, round) = match value.kind {
            K::Block(Block {
                stmts,
                value: Some(v),
            }) if spread && round.is_empty() => (*v, stmts),
            kind => (ir::Expr { kind, ..value }, round),
        };
        // A method that has its answer stops, when nothing can tell: its
        // function is quiet and can't fail or panic (spec 6.1).
        let stops =
            (self.c.chain_steps.get(&(span.start, span.end))).is_some_and(|s| !s.loud && !s.risky);
        let answered = |mut b: Block| {
            if stops {
                b.stmts.push(Stmt::Break);
            }
            b
        };
        let body = match method {
            "filter" => {
                let keep = self.push_to(acc, self.local_expr(item, line));
                at(K::If(Box::new(value), keep, Block::default()), Type::Unit)
            }
            "map" => {
                let pushed = self.push_to(acc, value);
                at(K::Block(pushed), Type::Unit)
            }
            "any" | "all" => {
                // Every item is visited, like the interpreter, so a lambda's
                // side effects happen the same way.
                let flip = method == "all";
                let cond = if flip {
                    at(K::Unary(UnOp::Not, Box::new(value)), Type::Bool)
                } else {
                    value
                };
                let flag = at(K::Bool(!flip), Type::Bool);
                let set = answered(self.assign(acc, flag));
                at(K::If(Box::new(cond), set, Block::default()), Type::Unit)
            }
            "count" => {
                let one = at(K::Int(1), ty);
                let total = self.local_expr(acc, line);
                let added = at(K::Binary(BinOp::Add, Box::new(total), Box::new(one)), ty);
                at(
                    K::If(Box::new(value), self.assign(acc, added), Block::default()),
                    Type::Unit,
                )
            }
            "find" => {
                // The first match is kept; every item is still visited, like
                // the interpreter, so a lambda's side effects match.
                let present = at(K::IsSome(Box::new(self.local_expr(acc, line))), Type::Bool);
                let first = at(K::Unary(UnOp::Not, Box::new(present)), Type::Bool);
                let cond = at(K::And(Box::new(value), Box::new(first)), Type::Bool);
                let found = self.coerce(self.local_expr(item, line), ty)?;
                let set = answered(self.assign(acc, found));
                at(K::If(Box::new(cond), set, Block::default()), Type::Unit)
            }
            "for_each" => value,
            "find_index" | "find_last_index" => {
                // The first match's index, or the last's; every item is
                // still visited.
                let cond = match method {
                    "find_index" => {
                        let acc_now = Box::new(self.local_expr(acc, line));
                        let present = at(K::IsSome(acc_now), Type::Bool);
                        let first = at(K::Unary(UnOp::Not, Box::new(present)), Type::Bool);
                        at(K::And(Box::new(value), Box::new(first)), Type::Bool)
                    }
                    _ => value,
                };
                let found = self.coerce(self.local_expr(index, line), ty)?;
                let set = match method {
                    "find_index" => answered(self.assign(acc, found)),
                    _ => self.assign(acc, found),
                };
                at(K::If(Box::new(cond), set, Block::default()), Type::Unit)
            }
            "sum" if let Some(sum) = exact => self.exact_add(sum, value, line),
            "sum" => {
                let total = self.local_expr(acc, line);
                let added = match self.whole_at(span) {
                    // A sum of `Int<bits: n>`s is checked at `n` bits (2.1).
                    Some(p) => self.whole_binary(ast::BinaryOp::Add, total, value, p, line),
                    None => at(K::Binary(BinOp::Add, Box::new(total), Box::new(value)), ty),
                };
                at(K::Block(self.assign(acc, added)), Type::Unit)
            }
            _ => self.flat_push(acc, value, line)?,
        };
        let mut each = round;
        match body.kind {
            K::Block(Block { stmts, value: None }) if spread => each.extend(stmts),
            kind => each.push(Stmt::Expr(ir::Expr { kind, ..body })),
        }
        stmts.push(Stmt::ForEach {
            var: item,
            index,
            list: src,
            body: Block {
                stmts: each,
                value: None,
            },
        });
        let result = match exact {
            Some(sum) => self.exact_end(sum, ty, line),
            None => self.local_expr(acc, line),
        };
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(result)),
            }),
            ty,
        ))
    }

    /// `(a..b).sum(f)` and the other loops of a list's methods over a
    /// range written where it is read: the loop counts through the range,
    /// so its list is never made (spec 6.1). `None` for numbers wider
    /// than 64 bits, a sum spread over cores, and methods that need an
    /// item's index.
    pub(crate) fn range_loop(
        &mut self,
        method: &str,
        range: &'a ast::Expr,
        f: &'a ast::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<Option<ir::Expr>> {
        let ast::ExprKind::Binary(
            op @ (ast::BinaryOp::Range | ast::BinaryOp::RangeInclusive),
            lo,
            hi,
        ) = &range.kind
        else {
            return Ok(None);
        };
        let list_ty = self.ty_of(range)?;
        let Some(Shape::List(item)) = self.shapes.shape(list_ty).cloned() else {
            return Ok(None);
        };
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

    /// For a loop over `item` with lambda `f` that can fail, as
    /// `failing_rounds` gives, but with `f` inlined: each `try` and `fail`
    /// of its own keeps the error as the loop's and leaves the loop. The
    /// round's value is kept in a local, so leaving never cuts short the
    /// statement that uses it. `None` when `f` can't fail, is not a lambda
    /// written here, has a `return` of its own, or fails inside a loop of
    /// its own, which a `break` would leave instead.
    #[allow(clippy::type_complexity)]
    fn inlined_failing(
        &mut self,
        f: &'a ast::Expr,
        item: ir::Expr,
    ) -> Lowered<Option<(Vec<Stmt>, Vec<Stmt>, ir::Expr)>> {
        let written = match &f.kind {
            ast::ExprKind::Lambda { body, .. } => !super::called::own_return(body),
            ast::ExprKind::DotLambda(_) => true,
            _ => false,
        };
        let fn_ty = self.ty_of(f)?;
        let (Some(own), true) = (self.fn_error(fn_ty), written) else {
            return Ok(None);
        };
        let line = item.line;
        let err = self.held_error(own);
        let loop_error = self.new_local(err);
        let mut value = self.inline_lambda(f, vec![item], line)?;
        if !fails_leave(&mut value, loop_error) {
            return Ok(None);
        }
        let none = ir::Expr {
            kind: K::None,
            ty: err,
            line,
        };
        let setup = vec![Stmt::Let(loop_error, none)];
        let (round, value) = if value.ty == Type::Unit {
            let nothing = K::Block(Block::default());
            let nothing = ir::Expr {
                kind: nothing,
                ty: Type::Unit,
                line,
            };
            (vec![Stmt::Expr(value)], nothing)
        } else {
            let held = self.new_local(value.ty);
            (vec![Stmt::Let(held, value)], self.local_expr(held, line))
        };
        self.pending_error = Some(loop_error);
        Ok(Some((setup, round, value)))
    }

    /// A block that sets local `acc` to `value`.
    pub(crate) fn assign(&self, acc: Local, value: ir::Expr) -> Block {
        let line = value.line;
        Block {
            stmts: vec![Stmt::Expr(ir::Expr {
                kind: K::Assign(acc, Box::new(value)),
                ty: Type::Unit,
                line,
            })],
            value: None,
        }
    }

    /// A block that pushes `value` onto the list in local `acc`.
    pub(crate) fn push_to(&self, acc: Local, value: ir::Expr) -> Block {
        let line = value.line;
        let list_ty = self.locals[acc as usize];
        let pushed = ir::Expr {
            kind: K::Rt(RtOp::ListPush, vec![self.local_expr(acc, line), value]),
            ty: list_ty,
            line,
        };
        self.assign(acc, pushed)
    }
}

/// Turns each `fail` in inlined lambda body `e` into keeping its error in
/// local `error` and leaving the loop around the body. False when one is
/// inside a loop of the body's own, which `Break` would leave instead.
fn fails_leave(e: &mut ir::Expr, error: Local) -> bool {
    let mut ok = true;
    walk::parts(e, &mut |p| {
        ok &= match p {
            Part::Expr(x) => fails_leave(x, error),
            Part::Block(b) => block_fails_leave(b, error),
        }
    });
    if let K::Fail(x) = &mut e.kind {
        let line = e.line;
        let none = ir::Expr {
            kind: K::None,
            ty: x.ty,
            line,
        };
        let kept = ir::Expr {
            kind: K::Assign(error, Box::new(std::mem::replace(&mut **x, none))),
            ty: Type::Unit,
            line,
        };
        e.kind = K::Block(Block {
            stmts: vec![Stmt::Expr(kept), Stmt::Break],
            value: None,
        });
    }
    ok
}

fn block_fails_leave(b: &mut Block, error: Local) -> bool {
    let mut ok = true;
    for s in &mut b.stmts {
        match s {
            Stmt::While { .. } | Stmt::ForRange { .. } | Stmt::ForEach { .. } => {
                ok &= !walk::any_in_stmt(s, &mut |x| matches!(x.kind, K::Fail(_)));
            }
            _ => walk::stmt_parts(s, &mut |p| {
                ok &= match p {
                    Part::Expr(x) => fails_leave(x, error),
                    Part::Block(b) => block_fails_leave(b, error),
                }
            }),
        }
    }
    if let Some(v) = &mut b.value {
        ok &= fails_leave(v, error);
    }
    ok
}
