// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text constants read in a loop are made once, before the loop: each
//! read of `"label"` in native code makes a new text object, so a loop
//! that reads one made and freed an object every round. The constant
//! goes into a local of its own, set just before the outermost loop
//! that reads it, and each read becomes a read of that local. Text is a
//! value (spec 6.1): a change to a copy copies first, so nothing the
//! program sees changes.
//!
//! Only reads that make an object are replaced. A constant the native
//! code reads in place stays as it is: a part of `"…{x}…"`, a map or
//! JSON key, a short item pushed or stored into a list of text, the
//! name of a C symbol, and the value of a block or branch.

use kavach_kir::RtOp;
use kavach_kir::ir::*;
use kavach_kir::walk::{Part, parts, stmt_parts};

pub fn hoist_text_consts(f: &mut Function) {
    let mut locals = std::mem::take(&mut f.locals);
    in_block(&mut f.body, &mut locals);
    f.locals = locals;
}

/// Looks for loops in `b`, at any depth outside loops.
fn in_block(b: &mut Block, locals: &mut Vec<Type>) {
    let mut i = 0;
    while i < b.stmts.len() {
        let before = match &mut b.stmts[i] {
            Stmt::While { cond, body } => {
                let mut made = Vec::new();
                take(cond, &mut made, locals);
                in_loop(body, &mut made, locals);
                made
            }
            Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => {
                let mut made = Vec::new();
                in_loop(body, &mut made, locals);
                made
            }
            s => {
                stmt_parts(s, &mut |p| blocks_in(p, locals));
                Vec::new()
            }
        };
        let n = before.len();
        b.stmts
            .splice(i..i, before.into_iter().map(|(l, e)| Stmt::Let(l, e)));
        i += n + 1;
    }
    if let Some(v) = &mut b.value {
        blocks_in(Part::Expr(v), locals);
    }
}

/// The blocks in part `p` (of code outside loops), looked through by
/// `in_block`.
fn blocks_in(p: Part<'_>, locals: &mut Vec<Type>) {
    match p {
        Part::Block(b) => in_block(b, locals),
        Part::Expr(e) => parts(e, &mut |p| blocks_in(p, locals)),
    }
}

/// The constants made before a loop: each local and its constant.
type Made = Vec<(Local, Expr)>;

/// Replaces the text constants in `b`, a loop's body, at any depth.
fn in_loop(b: &mut Block, made: &mut Made, locals: &mut Vec<Type>) {
    for s in &mut b.stmts {
        match s {
            Stmt::Let(_, e) | Stmt::Return(Some(e)) => take(e, made, locals),
            _ => {}
        }
        stmt_parts(s, &mut |p| loop_part(p, made, locals));
    }
    if let Some(v) = &mut b.value {
        loop_part(Part::Expr(v), made, locals);
    }
}

fn loop_part(p: Part<'_>, made: &mut Made, locals: &mut Vec<Type>) {
    match p {
        Part::Block(b) => in_loop(b, made, locals),
        Part::Expr(e) => {
            if let Some(operands) = operands(e) {
                for x in operands {
                    take(x, made, locals);
                }
            }
            parts(e, &mut |p| loop_part(p, made, locals));
        }
    }
}

/// The operands of `e` that are read as text objects when they are
/// constants; `None` when a backend reads some constant operand in place.
fn operands(e: &mut Expr) -> Option<Vec<&mut Expr>> {
    Some(match &mut e.kind {
        ExprKind::Assign(_, x) | ExprKind::Some(x) => vec![&mut **x],
        ExprKind::Binary(_, a, b) => vec![&mut **a, &mut **b],
        ExprKind::List(items)
        | ExprKind::Tuple(items)
        | ExprKind::Call(_, items)
        | ExprKind::CallValue(_, items)
        | ExprKind::Record { fields: items, .. } => items.iter_mut().collect(),
        ExprKind::Rt(op, items) if !in_place(*op) => items.iter_mut().collect(),
        _ => return None,
    })
}

/// Ops a backend gives some text constant operand to without making an
/// object of it.
fn in_place(op: RtOp) -> bool {
    matches!(
        op,
        RtOp::CVariable
            | RtOp::CallC
            | RtOp::JsonGet
            | RtOp::MapGet
            | RtOp::MapGetOr
            | RtOp::ListPush
            | RtOp::ListSet
    )
}

/// `e`, when it is a text constant, becomes a read of a local made once.
fn take(e: &mut Expr, made: &mut Made, locals: &mut Vec<Type>) {
    let ExprKind::Str(text) = &e.kind else {
        return;
    };
    if !e.ty.is_ref() {
        return;
    }
    let found = made
        .iter()
        .find(|(_, c)| matches!(&c.kind, ExprKind::Str(t) if t == text) && c.ty == e.ty);
    let l = match found {
        Some((l, _)) => *l,
        None => {
            let l = locals.len() as Local;
            locals.push(e.ty);
            made.push((l, e.clone()));
            l
        }
    };
    e.kind = ExprKind::Local(l);
}

#[cfg(test)]
mod tests;
