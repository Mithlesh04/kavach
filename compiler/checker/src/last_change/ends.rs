// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a function ends: its body's last expression, followed into the
//! blocks and arms of an `if`, an `if let` and a `match`, and each
//! `return`. Nothing of the function runs after one, so its variables
//! can let go of what they hold there.

use kavach_ast::{Block, Expr, ExprKind, Stmt, StmtKind};

/// The blocks that function body `stmts` ends with: itself, or one in it
/// for each way out.
pub fn ends(stmts: &[Stmt]) -> Vec<&[Stmt]> {
    let mut found = Vec::new();
    of_block(stmts, true, &mut found);
    found
}

/// The same for a lambda whose body is `body`.
pub fn lambda_ends(body: &Expr) -> Vec<&[Stmt]> {
    let mut found = Vec::new();
    of(body, true, &mut found);
    found
}

/// The expressions whose value function body `stmts` gives, one for each
/// way out at its end: nothing of the function runs after one.
pub fn given_at_ends(stmts: &[Stmt]) -> Vec<&Expr> {
    let last = stmts.last().map(|s| &s.kind);
    match last {
        Some(StmtKind::Expr(e)) => lambda_gives(e),
        _ => Vec::new(),
    }
}

/// The same for a lambda whose body is `body`.
pub fn lambda_gives(body: &Expr) -> Vec<&Expr> {
    match &body.kind {
        ExprKind::Block(b) => given_at_ends(&b.stmts),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => {
            let mut found = given_at_ends(&then.stmts);
            found.extend(otherwise.iter().flat_map(|o| lambda_gives(o)));
            found
        }
        ExprKind::Match { arms, .. } => (arms.iter().flat_map(|a| lambda_gives(&a.body))).collect(),
        ExprKind::Return(Some(x)) => lambda_gives(x),
        _ => vec![body],
    }
}

/// `last`: the function gives what the block gives.
fn of_block<'a>(stmts: &'a [Stmt], last: bool, out: &mut Vec<&'a [Stmt]>) {
    let Some((end, before)) = stmts.split_last() else {
        return;
    };
    for s in before {
        of_stmt(s, false, out);
    }
    let found = out.len();
    of_stmt(end, last, out);
    if last && out.len() == found {
        out.push(stmts);
    }
}

fn of_stmt<'a>(s: &'a Stmt, last: bool, out: &mut Vec<&'a [Stmt]>) {
    match &s.kind {
        StmtKind::Expr(e) => of(e, last, out),
        StmtKind::For { body, .. } | StmtKind::While { body, .. } => {
            of_block(&body.stmts, false, out);
        }
        _ => {}
    }
}

fn of<'a>(e: &'a Expr, last: bool, out: &mut Vec<&'a [Stmt]>) {
    match &e.kind {
        ExprKind::Block(b) => of_block(&b.stmts, last, out),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => {
            of_block(&then.stmts, last, out);
            if let Some(o) = otherwise {
                of(o, last, out);
            }
        }
        ExprKind::Match { arms, .. } => arms.iter().for_each(|a| of(&a.body, last, out)),
        ExprKind::Return(Some(x)) => of(x, true, out),
        _ => {}
    }
}

/// Runs `made` on each expression the function gives, `b` its body; when
/// it gives statements, they take the expression's place.
pub(super) fn each_end(b: &mut Block, made: &mut dyn FnMut(&Expr) -> Option<Vec<Stmt>>) {
    in_block(b, true, made);
}

/// The same for a lambda's body `e` that isn't the expression itself.
pub(super) fn each_end_in(e: &mut Expr, made: &mut dyn FnMut(&Expr) -> Option<Vec<Stmt>>) {
    let branches = matches!(
        e.kind,
        ExprKind::Block(_) | ExprKind::If { .. } | ExprKind::IfLet { .. } | ExprKind::Match { .. }
    );
    if branches {
        in_expr(e, true, made);
    }
}

fn in_block(b: &mut Block, last: bool, made: &mut dyn FnMut(&Expr) -> Option<Vec<Stmt>>) {
    let count = b.stmts.len();
    for (k, s) in b.stmts.iter_mut().enumerate() {
        match &mut s.kind {
            StmtKind::Expr(e) if !(last && k + 1 == count) => in_expr(e, false, made),
            StmtKind::For { body, .. } | StmtKind::While { body, .. } => {
                in_block(body, false, made);
            }
            _ => {}
        }
    }
    if !last {
        return;
    }
    if let Some(Stmt {
        kind: StmtKind::Expr(e),
        ..
    }) = b.stmts.last_mut()
    {
        if let Some(stmts) = made(e) {
            b.stmts.pop();
            b.stmts.extend(stmts);
        } else {
            in_expr(e, true, made);
        }
    }
}

fn in_expr(e: &mut Expr, last: bool, made: &mut dyn FnMut(&Expr) -> Option<Vec<Stmt>>) {
    match &mut e.kind {
        ExprKind::Block(b) => in_block(b, last, made),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => {
            in_block(then, last, made);
            if let Some(o) = otherwise {
                in_expr(o, last, made);
            }
        }
        ExprKind::Match { arms, .. } => {
            arms.iter_mut().for_each(|a| given(&mut a.body, last, made));
        }
        ExprKind::Return(Some(x)) => given(x, true, made),
        _ => {}
    }
}

/// An arm's body, or what a `return` gives: no block of its own yet.
fn given(x: &mut Expr, last: bool, made: &mut dyn FnMut(&Expr) -> Option<Vec<Stmt>>) {
    match last.then(|| made(x)).flatten() {
        Some(stmts) => {
            let span = x.span;
            x.kind = ExprKind::Block(Block { stmts, span });
        }
        None => in_expr(x, last, made),
    }
}
