// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The small pieces of code fusing reads and makes.

use kavach_kir::ir::*;
use kavach_kir::walk::{any_expr, any_in_block};

/// Whether `e` is what a loop's result starts as: a constant, an empty
/// list or a new exact sum (spec 14.2).
pub(super) fn starts(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::List(items) => items.is_empty(),
        kind => matches!(
            kind,
            ExprKind::Int(_)
                | ExprKind::Float(_)
                | ExprKind::Bool(_)
                | ExprKind::None
                | ExprKind::Rt(RtOp::ExactNew, _)
        ),
    }
}

/// Whether `lets` start an exact sum.
pub(super) fn sums_exactly(lets: &[Stmt]) -> bool {
    let new = |e: &Expr| matches!(e.kind, ExprKind::Rt(RtOp::ExactNew, _));
    lets.iter().any(|s| matches!(s, Stmt::Let(_, e) if new(e)))
}

/// Whether `b` assigns `l`.
pub(super) fn assigned(b: &Block, l: Local) -> bool {
    any_in_block(
        b,
        &mut |e| matches!(e.kind, ExprKind::Assign(x, _) if x == l),
    )
}

pub(super) fn int(n: i128, line: u32) -> Expr {
    Expr {
        kind: ExprKind::Int(n),
        ty: Type::I64,
        line,
    }
}

pub(super) fn read(l: Local, ty: Type, line: u32) -> Expr {
    Expr {
        kind: ExprKind::Local(l),
        ty,
        line,
    }
}

/// `l = l + 1`, for a count of a list's items, which can't overflow.
pub(super) fn next(l: Local, line: u32) -> Stmt {
    let one = Box::new(int(1, line));
    let sum = ExprKind::Fast(FastOp::Add, Box::new(read(l, Type::I64, line)), one);
    let sum = Expr {
        kind: sum,
        ty: Type::I64,
        line,
    };
    Stmt::Expr(Expr {
        kind: ExprKind::Assign(l, Box::new(sum)),
        ty: Type::Unit,
        line,
    })
}

/// Whether `b` reads, moves or assigns any of `ls`.
pub(super) fn mentions(b: &Block, ls: &[Local]) -> bool {
    any_in_block(b, &mut |e| touches(e, ls))
}

pub(super) fn mentions_expr(e: &Expr, ls: &[Local]) -> bool {
    any_expr(e, &mut |e| touches(e, ls))
}

fn touches(e: &Expr, ls: &[Local]) -> bool {
    matches!(e.kind, ExprKind::Local(l) | ExprKind::Move(l) | ExprKind::Assign(l, _) if ls.contains(&l))
}
