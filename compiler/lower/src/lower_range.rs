// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A range as the list of its numbers (spec 2.2): `(0..n).map(f)` reads
//! the list `[0, 1, …, n - 1]`, which a loop builds. The checker types a
//! range a list method is called on as that list. And `for i in
//! 0..infinity` (spec 4.4), which counts until the loop is left, and
//! `(a..infinity)[k:n]` (spec 1.8), a slice of it. A range in a type
//! wider than 64 bits counts with `BigInt`s (spec 2.1).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{Prim, Ty};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The list `lo..hi` (`lo..=hi` when `inclusive`) of type `ty`.
    pub(crate) fn range_list(
        &mut self,
        lo: &'a ast::Expr,
        hi: &'a ast::Expr,
        inclusive: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let (start, end) = (self.expr(lo)?, self.expr(hi)?);
        let (start, end) = (self.coerce(start, item)?, self.coerce(end, item)?);
        let wide = self.wide_bytes(lo).or_else(|| self.wide_bytes(hi));
        self.range_list_of(start, end, inclusive, ty, wide, line)
    }

    /// The bytes one number of `e` takes when it is wider than 64 bits:
    /// its width rounded up to whole 8-byte words (spec 5.6), 16 for 128
    /// bits. `e` is a number, a range or a list of them.
    pub(crate) fn wide_bytes(&self, e: &ast::Expr) -> Option<usize> {
        let t = self.c.expr_types.get(&(e.span.start, e.span.end))?;
        let t = match t {
            Ty::Range(item) | Ty::List(item) => item,
            t => t,
        };
        match self.narrow(t)? {
            Prim::Bits(n, _) if n > 64 => Some(usize::from(n).div_ceil(64) * 8),
            _ => None,
        }
    }

    /// The list `start..end` (`..=` when `inclusive`) of type `ty`, from
    /// its ends lowered already. `wide` is what `wide_bytes` gives for
    /// numbers wider than 64 bits: 16 when it isn't known.
    pub(crate) fn range_list_of(
        &mut self,
        start: ir::Expr,
        end: ir::Expr,
        inclusive: bool,
        ty: Type,
        wide: Option<usize>,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
            return Err(crate::Unsupported {
                feature: "this range".into(),
                line,
            });
        };
        let (acc, var) = (self.new_local(ty), self.new_local(item));
        let empty = self.at(K::List(Vec::new()), ty, line);
        let round = self.push_to(acc, self.local_expr(var, line));
        let mut stmts = Vec::new();
        if item.is_ref() {
            let (start, end) = self.held_ends(start, end, &mut stmts);
            let bytes = wide.unwrap_or(16);
            stmts.extend(self.wide_too_big_check(&start, &end, inclusive, bytes, line));
            stmts.push(Stmt::Let(acc, empty));
            stmts.extend(self.wide_count(var, start, end, inclusive, round, line));
        } else {
            let (start, end) = self.held_ends(start, end, &mut stmts);
            stmts.extend(self.too_big_check(&start, &end, inclusive, item, line));
            stmts.push(Stmt::Let(acc, empty));
            stmts.push(Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body: round,
            });
        }
        Ok(self.at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(acc, line))),
            }),
            ty,
            line,
        ))
    }

    /// The ends of a range, read more than once: as they are when both
    /// are constants or locals, otherwise each set once into a local.
    fn held_ends(
        &mut self,
        start: ir::Expr,
        end: ir::Expr,
        stmts: &mut Vec<Stmt>,
    ) -> (ir::Expr, ir::Expr) {
        let simple = |e: &ir::Expr| matches!(e.kind, K::Int(_) | K::Local(_));
        if simple(&start) && simple(&end) {
            return (start, end);
        }
        let mut hold = |me: &mut Self, e: ir::Expr| {
            let (ty, line) = (e.ty, e.line);
            let l = me.new_local(ty);
            stmts.push(Stmt::Let(l, e));
            me.local_expr(l, line)
        };
        (hold(self, start), hold(self, end))
    }

    /// The panic, as in the interpreter, when the list `start..end` (`..=`
    /// when `inclusive`) would take more than the 1 GB Kavach makes in one
    /// go (spec 5.6): `out of memory: a list of the N numbers of a range`.
    /// Nothing when its numbers are too narrow to count that far, or its
    /// constant ends fit. The count is a `UInt64` taken with a wrapping
    /// subtract, so even `Int.MIN..Int.MAX` is counted right.
    fn too_big_check(
        &mut self,
        start: &ir::Expr,
        end: &ir::Expr,
        inclusive: bool,
        item: Type,
        line: u32,
    ) -> Vec<Stmt> {
        if !matches!(item, Type::I32 | Type::U32 | Type::I64 | Type::U64) {
            return Vec::new();
        }
        let most = (kavach_runtime_core::MAX_REPEAT / (item.bits() / 8) as usize) as i128;
        if let (K::Int(a), K::Int(b)) = (&start.kind, &end.kind)
            && b - a + i128::from(inclusive) <= most
        {
            return Vec::new();
        }
        let at = |me: &Self, kind, ty| me.at(kind, ty, line);
        let as_int =
            |me: &Self, e: &ir::Expr| at(me, K::Convert(Box::new(e.clone()), false), Type::I64);
        let gap = K::Rt(
            RtOp::WrappingSub,
            vec![as_int(self, end), as_int(self, start)],
        );
        let gap = at(
            self,
            K::Convert(Box::new(at(self, gap, Type::I64)), false),
            Type::U64,
        );
        let held = self.new_local(Type::U64);
        let get = |me: &Self| me.local_expr(held, line);
        let (order, limit) = match inclusive {
            true => (ir::BinOp::Ge, most),
            false => (ir::BinOp::Gt, most + 1),
        };
        let ordered = K::Binary(order, Box::new(end.clone()), Box::new(start.clone()));
        let big = K::Binary(
            ir::BinOp::Ge,
            Box::new(get(self)),
            Box::new(at(self, K::Int(limit), Type::U64)),
        );
        let too_big = K::And(
            Box::new(at(self, ordered, Type::Bool)),
            Box::new(at(self, big, Type::Bool)),
        );
        // `..=` holds one number more; the widest one holds 2^64 of
        // them, shown as the largest `UInt64`, as the interpreter does.
        let count = match inclusive {
            false => get(self),
            true => {
                let largest = at(self, K::Int(u64::MAX.into()), Type::U64);
                let last = K::Binary(ir::BinOp::Eq, Box::new(get(self)), Box::new(largest));
                let one = at(self, K::Int(1), Type::U64);
                let more = K::Binary(ir::BinOp::Add, Box::new(get(self)), Box::new(one));
                let more = at(self, more, Type::U64);
                let kind = K::If(
                    Box::new(at(self, last, Type::Bool)),
                    crate::lower_expr::wrap(get(self), true),
                    crate::lower_expr::wrap(more, true),
                );
                at(self, kind, Type::U64)
            }
        };
        let text = self.str_type();
        let words = |w: &str| at(self, K::Str(w.into()), text);
        let message = K::Format(vec![
            words("out of memory: a list of the "),
            count,
            words(" numbers of a range"),
        ]);
        let panic = K::Rt(RtOp::PanicText, vec![at(self, message, text)]);
        let check = K::If(
            Box::new(at(self, too_big, Type::Bool)),
            crate::lower_expr::wrap(at(self, panic, Type::Unit), false),
            Block::default(),
        );
        vec![
            Stmt::Let(held, gap),
            Stmt::Expr(at(self, check, Type::Unit)),
        ]
    }

    /// `too_big_check` for a range of numbers wider than 64 bits, each
    /// counted at `bytes` (spec 5.6). Their count is a `BigInt`, worked
    /// out with plain `BigInt` arithmetic, so it never overflows; a range
    /// that ends before it starts counts below 0 and passes.
    fn wide_too_big_check(
        &mut self,
        start: &ir::Expr,
        end: &ir::Expr,
        inclusive: bool,
        bytes: usize,
        line: u32,
    ) -> Vec<Stmt> {
        let t = start.ty;
        let at = |me: &Self, kind, ty| me.at(kind, ty, line);
        let big = |me: &Self, n: usize| at(me, K::Decimal(n.to_string()), t);
        let gap = K::Binary(
            ir::BinOp::Sub,
            Box::new(end.clone()),
            Box::new(start.clone()),
        );
        let mut count = at(self, gap, t);
        if inclusive {
            let more = K::Binary(ir::BinOp::Add, Box::new(count), Box::new(big(self, 1)));
            count = at(self, more, t);
        }
        let held = self.new_local(t);
        let get = |me: &Self| me.local_expr(held, line);
        let most = big(self, kavach_runtime_core::MAX_REPEAT / bytes);
        let too_big = K::Binary(ir::BinOp::Gt, Box::new(get(self)), Box::new(most));
        let text = self.str_type();
        let words = |w: &str| at(self, K::Str(w.into()), text);
        let message = K::Format(vec![
            words("out of memory: a list of the "),
            get(self),
            words(" numbers of a range"),
        ]);
        let panic = K::Rt(RtOp::PanicText, vec![at(self, message, text)]);
        let check = K::If(
            Box::new(at(self, too_big, Type::Bool)),
            crate::lower_expr::wrap(at(self, panic, Type::Unit), false),
            Block::default(),
        );
        vec![
            Stmt::Let(held, count),
            Stmt::Expr(at(self, check, Type::Unit)),
        ]
    }

    /// `for var in start..end` (`..=` when `inclusive`) in a type wider
    /// than 64 bits, whose numbers are `BigInt`s (spec 2.1): a `while`
    /// that counts with a plain `BigInt` add, so `..=` up to the type's
    /// largest value ends without overflowing. `var` is set, and the next
    /// number made, before `body`, so a `continue` there moves on.
    pub(crate) fn wide_count(
        &mut self,
        var: ir::Local,
        start: ir::Expr,
        end: ir::Expr,
        inclusive: bool,
        body: Block,
        line: u32,
    ) -> Vec<Stmt> {
        let t = start.ty;
        let (next, last) = (self.new_local(t), self.new_local(t));
        let get = |me: &Self, l| me.local_expr(l, line);
        let op = if inclusive {
            ir::BinOp::Le
        } else {
            ir::BinOp::Lt
        };
        let cond = K::Binary(op, Box::new(get(self, next)), Box::new(get(self, last)));
        let one = self.at(K::Decimal("1".into()), t, line);
        let step = K::Binary(ir::BinOp::Add, Box::new(get(self, next)), Box::new(one));
        let step = K::Assign(next, Box::new(self.at(step, t, line)));
        let mut round = vec![
            Stmt::Let(var, get(self, next)),
            Stmt::Expr(self.at(step, Type::Unit, line)),
        ];
        round.extend(body.stmts);
        vec![
            Stmt::Let(next, start),
            Stmt::Let(last, end),
            Stmt::While {
                cond: self.at(cond, Type::Bool, line),
                body: Block {
                    stmts: round,
                    value: None,
                },
            },
        ]
    }

    /// `for i in lo..infinity` (spec 4.4): a loop with no end of its own.
    /// Each round but the first adds 1 to the count first, checked, so
    /// counting past the largest `Int` panics as `i + 1` would.
    pub(crate) fn endless_for(
        &mut self,
        pattern: &'a ast::Pattern,
        lo: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let line = self.line(lo.span);
        let start = self.expr(lo)?;
        let (var, started) = (self.new_local(Type::I64), self.new_local(Type::Bool));
        if let ast::PatternKind::Binding(id) = &pattern.kind {
            self.bind(id, var);
        }
        out.push(Stmt::Let(var, start));
        out.push(Stmt::Let(
            started,
            self.at(K::Bool(false), Type::Bool, line),
        ));
        let one = self.at(K::Int(1), Type::I64, line);
        let next = self.at(
            K::Binary(
                ir::BinOp::Add,
                Box::new(self.local_expr(var, line)),
                Box::new(one),
            ),
            Type::I64,
            line,
        );
        let set = |l: &Self, local, value| Block {
            stmts: vec![Stmt::Expr(l.at(
                K::Assign(local, Box::new(value)),
                Type::Unit,
                line,
            ))],
            value: None,
        };
        let first = self.at(K::Bool(true), Type::Bool, line);
        let step = K::If(
            Box::new(self.local_expr(started, line)),
            set(self, var, next),
            set(self, started, first),
        );
        let mut round = Block::default();
        round
            .stmts
            .push(Stmt::Expr(self.at(step, Type::Unit, line)));
        self.block_into(body, false, &mut round)?;
        out.push(Stmt::While {
            cond: self.at(K::Bool(true), Type::Bool, line),
            body: round,
        });
        Ok(())
    }

    /// `(lo..infinity)[k:n:step]` (spec 1.8): a loop that pushes the
    /// numbers at positions `k` up to `n`, counted from the start. The
    /// checker made sure `n` is written and nothing counts from the end.
    pub(crate) fn endless_slice(
        &mut self,
        lo: &'a ast::Expr,
        index: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let ast::ExprKind::Part { start, end, step } = &index.kind else {
            return Err(self.unsupported("this slice", index.span));
        };
        let (a, at) = (self.new_local(Type::I64), self.new_local(Type::I64));
        let (last, by) = (self.new_local(Type::I64), self.new_local(Type::I64));
        let acc = self.new_local(ty);
        let mut stmts = Vec::new();
        let parts = [
            (a, Some(lo), 0),
            (at, start.as_deref(), 0),
            (last, end.as_deref(), 0),
            (by, step.as_deref(), 1),
        ];
        for (local, x, missing) in parts {
            let value = match x {
                Some(x) => self.expr(x)?,
                None => self.at(K::Int(missing), Type::I64, line),
            };
            stmts.push(Stmt::Let(local, self.coerce(value, Type::I64)?));
        }
        let get = |me: &Self, l| me.local_expr(l, line);
        let bin = |me: &Self, op, l: ir::Expr, r: ir::Expr, t| {
            me.at(K::Binary(op, Box::new(l), Box::new(r)), t, line)
        };
        let int = |me: &Self, n| me.at(K::Int(n), Type::I64, line);
        if step.is_some() {
            stmts.push(Stmt::Check {
                cond: bin(self, ir::BinOp::Ge, get(self, by), int(self, 1), Type::Bool),
                message: "the step of a slice of a range that never ends must be 1 or more".into(),
                line,
            });
        }
        // A start below 0 is before the first number (spec 2.19).
        if start.is_some() {
            let below = bin(self, ir::BinOp::Lt, get(self, at), int(self, 0), Type::Bool);
            let clamp = K::If(
                Box::new(below),
                self.assign(at, int(self, 0)),
                Block::default(),
            );
            stmts.push(Stmt::Expr(self.at(clamp, Type::Unit, line)));
        }
        stmts.push(Stmt::Let(acc, self.at(K::List(Vec::new()), ty, line)));
        let number = bin(self, ir::BinOp::Add, get(self, a), get(self, at), Type::I64);
        let mut round = self.push_to(acc, number);
        // `last - at` is positive in the loop, so it never overflows, and
        // the next position never passes `last`.
        let left = bin(
            self,
            ir::BinOp::Sub,
            get(self, last),
            get(self, at),
            Type::I64,
        );
        let near = bin(self, ir::BinOp::Le, left, get(self, by), Type::Bool);
        let next = bin(
            self,
            ir::BinOp::Add,
            get(self, at),
            get(self, by),
            Type::I64,
        );
        let move_on = K::If(
            Box::new(near),
            self.assign(at, get(self, last)),
            self.assign(at, next),
        );
        round
            .stmts
            .push(Stmt::Expr(self.at(move_on, Type::Unit, line)));
        stmts.push(Stmt::While {
            cond: bin(
                self,
                ir::BinOp::Lt,
                get(self, at),
                get(self, last),
                Type::Bool,
            ),
            body: round,
        });
        Ok(self.at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(acc, line))),
            }),
            ty,
            line,
        ))
    }
}
