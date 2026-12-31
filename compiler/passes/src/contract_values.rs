// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A failed contract shows its values (spec 7.4) only where text can be
//! made: a GPU kernel's contracts keep their message alone.

use crate::caller_lines::on_the_gpu;
use kavach_kir::RtOp;
use kavach_kir::ir::*;
use kavach_kir::walk::{Part, parts, stmt_parts};

/// Takes the values out of the functions a GPU kernel may be made of.
pub fn none_on_the_gpu(functions: &mut [Function]) {
    let gpu = on_the_gpu(functions);
    for (f, _) in functions.iter_mut().zip(gpu).filter(|(_, gpu)| *gpu) {
        block(&mut f.body);
    }
}

fn block(b: &mut Block) {
    b.stmts.retain(|s| !notes_values(s));
    for s in &mut b.stmts {
        stmt_parts(s, &mut part);
    }
    if let Some(v) = &mut b.value {
        parts(v, &mut part);
    }
}

fn part(p: Part<'_>) {
    match p {
        Part::Expr(e) => parts(e, &mut part),
        Part::Block(b) => block(b),
    }
}

/// `if !holds { note its values }`, as `lower/src/contract_checks.rs`
/// writes it.
fn notes_values(s: &Stmt) -> bool {
    let Stmt::Expr(Expr {
        kind: ExprKind::If(_, then, _),
        ..
    }) = s
    else {
        return false;
    };
    let is_note = |s: &Stmt| matches!(s, Stmt::Expr(e) if matches!(e.kind, ExprKind::Rt(RtOp::ContractValues, _)));
    then.stmts.iter().any(is_note)
}
