// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Temporaries (spec 6.1): a `Drop` value made without a name drops at
//! the end of its statement. Native code lets go of a value read in
//! place (`lock("account").name`) right after the read, and a `drop`
//! waiting then would run at the next boundary: in a call later in the
//! statement (`pay(lock("account").name, 500)` ran `drop` before `pay`),
//! or between the statements one statement became (`print("x",
//! mk(1).n)` works its values out first). So lowering keeps each such
//! value in a local of its own (`hold`), which the statement lets go of
//! at its end; `drop_scopes` ends it too where the statement leaves.

use kavach_kir::ir::*;
use kavach_kir::walk::{Part, parts, stmt_parts};
use std::collections::HashSet;

/// Holds the temporaries of `stmts[from..]`, the statements one statement
/// of the program became: each value that `holds` says may be or hold a
/// `Drop` value, made in a statement and only read in place (a field, an
/// item, an operand), is kept in a local of `locals` until they end.
/// Its statements already held their own: a block in them was lowered
/// before them.
pub fn hold(
    stmts: &mut Vec<Stmt>,
    from: usize,
    locals: &mut Vec<Type>,
    holds: &dyn Fn(Type) -> bool,
) {
    let mut h = Hold {
        locals,
        holds,
        made: Vec::new(),
    };
    for s in &mut stmts[from..] {
        h.stmt(s);
    }
    // One that leaves can have nothing after it: `drop_scopes` ends them
    // there, as it does a block's variables.
    if stmts.last().is_some_and(super::leaves) {
        return;
    }
    // In the order they were made.
    for t in h.made {
        let ty = h.locals[t as usize];
        stmts.push(Stmt::Expr(Expr {
            kind: ExprKind::Move(t),
            ty,
            line: 0,
        }));
    }
}

/// The local that keeps a temporary, when `e` is the block `hold` makes
/// for it: `{ let t = value; { t } }`. The inner block tells it from the
/// `{ let h = value; h }` of a defaulted argument (`lower_calls.rs`),
/// which a backend reads through (the WGSL one's `peel`).
pub(super) fn holder(e: &Expr) -> Option<Local> {
    let ExprKind::Block(b) = &e.kind else {
        return None;
    };
    let ([Stmt::Let(t, _)], Some(read)) = (b.stmts.as_slice(), b.value.as_deref()) else {
        return None;
    };
    let ExprKind::Block(inner) = &read.kind else {
        return None;
    };
    match (inner.stmts.as_slice(), inner.value.as_deref()) {
        (
            [],
            Some(Expr {
                kind: ExprKind::Local(l),
                ..
            }),
        ) if l == t => Some(*t),
        _ => None,
    }
}

/// The locals that keep temporaries in `body`.
pub(super) fn holders_in(body: &Block) -> HashSet<Local> {
    let mut found = HashSet::new();
    kavach_kir::walk::any_in_block(body, &mut |e| {
        found.extend(holder(e));
        false
    });
    found
}

/// A value made without a name, marked so that it lives to its
/// statement's end: the base of a `with` (other `SetField`s change a value
/// that goes on in the new one), and what a built-in method reads.
pub fn marked_base(value: Expr) -> Expr {
    let (ty, line) = (value.ty, value.line);
    let kind = ExprKind::Block(Block {
        stmts: Vec::new(),
        value: Some(Box::new(value)),
    });
    Expr { kind, ty, line }
}

/// The value `x` marks, taken out of its mark.
fn take_marked(x: &mut Expr) -> Option<Expr> {
    match &mut x.kind {
        ExprKind::Block(b) if b.stmts.is_empty() => b.value.take().map(|v| *v),
        _ => None,
    }
}

fn base_made(x: &Expr) -> bool {
    matches!(&x.kind, ExprKind::Block(b) if b.stmts.is_empty())
}

struct Hold<'l> {
    locals: &'l mut Vec<Type>,
    holds: &'l dyn Fn(Type) -> bool,
    /// The locals made, in the order their values are made.
    made: Vec<Local>,
}

impl Hold<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        // A loop's head and body run again: what they make is held by
        // the statements of the body, or drops as the round starts.
        if matches!(
            s,
            Stmt::While { .. } | Stmt::ForRange { .. } | Stmt::ForEach { .. }
        ) {
            return;
        }
        stmt_parts(s, &mut |p| self.part(p));
    }

    fn part(&mut self, p: Part<'_>) {
        match p {
            Part::Expr(e) => self.expr(e),
            Part::Block(b) => {
                for s in &mut b.stmts {
                    self.stmt(s);
                }
                if let Some(v) = &mut b.value {
                    self.expr(v);
                }
            }
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        // Held already, with what it holds.
        if holder(e).is_some() {
            return;
        }
        // Marked by lowering: what reads it may be a loop, or a call.
        if let Some(value) = take_marked(e) {
            *e = value;
            self.keep(e);
        }
        match &mut e.kind {
            // A condition's values drop as its block starts (`drop_scopes`).
            ExprKind::If(_, then, otherwise) => {
                self.part(Part::Block(then));
                self.part(Part::Block(otherwise));
                return;
            }
            ExprKind::GetField(x, _)
            | ExprKind::Index(x, _)
            | ExprKind::InRange(x, _)
            | ExprKind::Unwrap(x)
            | ExprKind::IsSome(x)
            | ExprKind::HasVariant(x, _)
            | ExprKind::Unary(_, x) => self.keep(x),
            // `door("x") with { … }` is a copy: what it is made from ends
            // as any value without a name.
            ExprKind::SetField(x, ..) if base_made(x) => self.keep(x),
            ExprKind::Binary(_, a, b) => {
                self.keep(a);
                self.keep(b);
            }
            ExprKind::Format(shown) => {
                for x in shown {
                    self.keep(x);
                }
            }
            _ => {}
        }
        parts(e, &mut |p| self.part(p));
    }

    /// Keeps `x` in a local of its own when it is a value made here that
    /// may be or hold a `Drop` value.
    fn keep(&mut self, x: &mut Expr) {
        let made = !matches!(
            x.kind,
            ExprKind::Local(_)
                | ExprKind::Move(_)
                | ExprKind::GetField(..)
                | ExprKind::Index(..)
                | ExprKind::InRange(..)
                | ExprKind::Unwrap(_)
        );
        if !made || !(self.holds)(x.ty) || holder(x).is_some() {
            return;
        }
        let (ty, line) = (x.ty, x.line);
        let t = self.locals.len() as Local;
        self.locals.push(ty);
        let mut value = std::mem::replace(
            x,
            Expr {
                kind: ExprKind::Local(t),
                ty,
                line,
            },
        );
        // What it is made of first: it is made first.
        self.expr(&mut value);
        let read = std::mem::replace(&mut x.kind, ExprKind::Int(0));
        let read = Expr {
            kind: read,
            ty,
            line,
        };
        x.kind = ExprKind::Block(Block {
            stmts: vec![Stmt::Let(t, value)],
            value: Some(Box::new(Expr {
                kind: ExprKind::Block(Block {
                    stmts: Vec::new(),
                    value: Some(Box::new(read)),
                }),
                ty,
                line,
            })),
        });
        self.made.push(t);
    }
}
