// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The slow half of fusing, and the checks around it. When a check fails
//! in a fused loop, the steps run again one at a time with no lists: the
//! first step alone, then the first two, …, then all of them with real
//! checks. So the failure is the first step's that fails on any item, at
//! its first such item, as running the steps in turn gives (spec 6.1),
//! and a chain over a range never builds the range's list.

use super::{Cx, Producer, defined};
use kavach_kir::ir::*;
use kavach_kir::walk::{self, Part, any_in_block, exprs_mut, locals_mut};

impl Cx<'_> {
    /// The slow block for `fast`, which fused producer `p` into
    /// `consumer`: `checks` (the steps before `p`'s last, from an earlier
    /// fusing), `p`'s loop with its list not built, then `fast` again.
    pub(super) fn slow(
        &mut self,
        p: &Producer,
        checks: &[Stmt],
        fast: &Block,
        consumer: &Expr,
    ) -> Block {
        let mut body = p.body.clone();
        exprs_mut(&mut body, &mut |e| {
            if let ExprKind::Assign(l, value) = &e.kind
                && let (true, ExprKind::Rt(RtOp::ListPush, args)) = (*l == p.acc, &value.kind)
            {
                let item = args[1].clone();
                e.kind = ExprKind::Block(Block {
                    stmts: vec![Stmt::Expr(item)],
                    value: None,
                });
            }
        });
        let mut stmts = p.head.to_vec();
        stmts.push(with_body(p.each, body));
        let alone = self.renamed(Block { stmts, value: None });
        let line = consumer.line;
        let mut out = checks.to_vec();
        out.push(Stmt::Expr(Expr {
            kind: ExprKind::Block(alone),
            ty: Type::Unit,
            line,
        }));
        let again = self.renamed(fast.clone());
        Block {
            stmts: out,
            value: Some(Box::new(Expr {
                kind: ExprKind::Block(again),
                ty: consumer.ty,
                line,
            })),
        }
    }

    /// `b` with new locals for those it sets up, and reads in place of
    /// moves: moves are worked out again later (`moves.rs`), and the code
    /// after may still need what `b` reads.
    pub(super) fn renamed(&mut self, mut b: Block) -> Block {
        exprs_mut(&mut b, &mut |e| {
            if let ExprKind::Move(l) = e.kind {
                e.kind = ExprKind::Local(l);
            }
        });
        let mut own = Vec::new();
        defined(&b, &mut own);
        let renamed: Vec<(Local, Local)> = own
            .iter()
            .map(|l| {
                self.locals.push(self.locals[*l as usize]);
                self.reads.push(0);
                (*l, (self.locals.len() - 1) as Local)
            })
            .collect();
        locals_mut(&mut b, &mut |l| {
            if let Some((_, to)) = renamed.iter().find(|(from, _)| from == l) {
                *l = *to;
            }
        });
        b
    }

    /// Whether running `b` may fail a check: integer arithmetic that may
    /// overflow, a division by what may be zero, a checked conversion, an
    /// index, a call. A producer's push onto its own list is no check.
    pub(super) fn can_panic(&self, b: &Block) -> bool {
        any_in_block(b, &mut |e| match &e.kind {
            ExprKind::Binary(op, _, y) if e.ty.is_int() => match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Shl | BinOp::Shr => true,
                BinOp::Div | BinOp::Rem => !matches!(y.kind, ExprKind::Int(n) if n != 0 && n != -1),
                _ => false,
            },
            ExprKind::Unary(UnOp::Neg, x) => x.ty.is_int(),
            ExprKind::Convert(_, checked) => *checked,
            // A part of a tuple is always there.
            ExprKind::Index(base, _) => !self.is_tuple(base.ty),
            ExprKind::Unwrap(_)
            | ExprKind::Panic(_)
            | ExprKind::Call(..)
            | ExprKind::CallValue(..)
            | ExprKind::Fail(_)
            | ExprKind::Parse(_) => true,
            ExprKind::Rt(op, _) => !matches!(
                op,
                RtOp::StrLen
                    | RtOp::StrIsEmpty
                    | RtOp::ListLen
                    | RtOp::ListIsEmpty
                    | RtOp::ListPush
            ),
            _ => false,
        })
    }
}

/// Loop statement `each` with `body` in place of its own.
pub(super) fn with_body(each: &Stmt, body: Block) -> Stmt {
    match each {
        Stmt::ForEach {
            var, index, list, ..
        } => Stmt::ForEach {
            var: *var,
            index: *index,
            list: *list,
            body,
        },
        Stmt::ForRange {
            var,
            start,
            end,
            inclusive,
            ..
        } => Stmt::ForRange {
            var: *var,
            start: start.clone(),
            end: end.clone(),
            inclusive: *inclusive,
            body,
        },
        _ => unreachable!("a producer's loop"),
    }
}

/// Whether `b` has a `break`: the consumer stops early.
pub(super) fn has_break(b: &Block) -> bool {
    !breaks_in(&mut b.clone(), true)
}

/// Whether fused block `b`'s `break`s all leave its loop, its last
/// statement: none is outside it or inside a loop of its own.
pub(super) fn breaks_leave(b: &Block) -> bool {
    let mut b = b.clone();
    let Some(Stmt::ForEach { body, .. } | Stmt::ForRange { body, .. }) = b.stmts.pop() else {
        return breaks_in(&mut b, true);
    };
    breaks_in(&mut b, true) && breaks_in(&mut body.clone(), false)
}

/// Whether `b` has no `break` where none may be: anywhere when `nested`,
/// else inside a loop of `b`'s own.
fn breaks_in(b: &mut Block, nested: bool) -> bool {
    let mut ok = true;
    for s in &mut b.stmts {
        let inner = nested
            || matches!(
                s,
                Stmt::While { .. } | Stmt::ForRange { .. } | Stmt::ForEach { .. }
            );
        ok &= !(nested && matches!(s, Stmt::Break));
        walk::stmt_parts(s, &mut |p| ok &= part_ok(p, inner));
    }
    if let Some(v) = &mut b.value {
        ok &= expr_ok(v, nested);
    }
    ok
}

fn part_ok(p: Part<'_>, nested: bool) -> bool {
    match p {
        Part::Expr(x) => expr_ok(x, nested),
        Part::Block(b) => breaks_in(b, nested),
    }
}

fn expr_ok(e: &mut Expr, nested: bool) -> bool {
    let mut ok = true;
    walk::parts(e, &mut |p| ok &= part_ok(p, nested));
    ok
}
