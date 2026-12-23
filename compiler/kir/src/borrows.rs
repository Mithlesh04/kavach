// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A closure's function borrows its closure (`lower_closure.rs`): the
//! caller keeps its reference while the call runs, as a C++ program
//! calls a `std::function`, so a call through a function value changes
//! no reference count. The captures the function reads from its closure
//! at its start borrow too, when nothing in it gives them another value:
//! the closure holds them for the whole call. Both backends and the
//! runtime's callers (a task's start, a `drop`) keep to this.

use crate::ir::*;
use crate::walk::any_in_block;

/// Which functions are closures' functions: those a `Closure` holds (not
/// a C callback's, which has no closure: spec 10.7).
pub fn closure_functions(functions: &[Function]) -> Vec<bool> {
    let mut found = vec![false; functions.len()];
    for f in functions {
        any_in_block(&f.body, &mut |e| {
            if let ExprKind::Closure { func, env, .. } = e.kind
                && env != Type::Unit
                && let Some(slot) = found.get_mut(func as usize)
            {
                *slot = true;
            }
            false
        });
    }
    found
}

/// The locals of closure function `f` that borrow: its closure (its first
/// parameter), and each capture read from it at the start of its body
/// that nothing else gives a value. A move out of one only reads it.
pub fn borrowing_locals(f: &Function) -> Vec<Local> {
    let Some(&closure) = f.params.first() else {
        return Vec::new();
    };
    let mut out = vec![closure];
    for (i, s) in f.body.stmts.iter().enumerate() {
        let Stmt::Let(l, value) = s else {
            break;
        };
        let ExprKind::GetField(base, _) = &value.kind else {
            break;
        };
        if !matches!(base.kind, ExprKind::Local(c) | ExprKind::Move(c) if c == closure) {
            break;
        }
        let rest = Block {
            stmts: f.body.stmts[i + 1..].to_vec(),
            value: f.body.value.clone(),
        };
        if f.locals[*l as usize].is_ref() && !given(&rest, *l) && !f.params.contains(l) {
            out.push(*l);
        }
    }
    out
}

/// Whether a call may borrow `callee` when it is a place (a local, an
/// item of a list in one, a field): only when no argument gives the
/// local it is read through a new value, or moves it away. An argument
/// that is that local's last read moves it (`moves.rs`), and the list
/// freed with it would free the callee before the call runs:
/// `steps[1](steps[0](18))`, found by Valgrind
/// (`docs/architecture/memcheck.md`).
pub fn callee_kept(callee: &Expr, args: &[Expr]) -> bool {
    let Some(root) = place_root(callee) else {
        return true;
    };
    !args.iter().any(|a| {
        crate::walk::any_expr(
            a,
            &mut |x| matches!(x.kind, ExprKind::Assign(m, _) | ExprKind::Move(m) if m == root),
        )
    })
}

/// The local a place is read through.
fn place_root(e: &Expr) -> Option<Local> {
    match &e.kind {
        ExprKind::Local(l) | ExprKind::Move(l) => Some(*l),
        ExprKind::Index(base, _) | ExprKind::InRange(base, _) | ExprKind::GetField(base, _) => {
            place_root(base)
        }
        _ => None,
    }
}

/// Whether `block` gives local `l` a value: a `let`, an assignment or a
/// loop variable (not a move out of it).
fn given(block: &Block, l: Local) -> bool {
    fn in_stmts(block: &Block, l: Local) -> bool {
        block.stmts.iter().any(|s| match s {
            Stmt::Let(x, _) => *x == l,
            Stmt::LetResult { value, error, .. } => *value == l || *error == l,
            Stmt::ForRange { var, body, .. } => *var == l || in_stmts(body, l),
            Stmt::ForEach {
                var, index, body, ..
            } => *var == l || *index == l || in_stmts(body, l),
            Stmt::While { body, .. } => in_stmts(body, l),
            _ => false,
        })
    }
    in_stmts(block, l)
        || any_in_block(block, &mut |e| match &e.kind {
            ExprKind::Assign(x, _) => *x == l,
            ExprKind::If(_, then, otherwise) | ExprKind::Fallback(then, otherwise) => {
                in_stmts(then, l) || in_stmts(otherwise, l)
            }
            ExprKind::Block(b) => in_stmts(b, l),
            _ => false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(kind: ExprKind, ty: Type) -> Expr {
        Expr { kind, ty, line: 1 }
    }

    /// `x => inner(x) + 1`: its closure and `inner` borrow; a capture the
    /// body assigns doesn't.
    #[test]
    fn a_closure_and_its_unchanged_captures_borrow() {
        let (env, func) = (Type::Ref(0), Type::Ref(1));
        let read = |i| {
            e(
                ExprKind::GetField(Box::new(e(ExprKind::Local(0), env)), i),
                func,
            )
        };
        let f = Function {
            name: "lambda".into(),
            params: vec![0, 1],
            ret: Type::I64,
            locals: vec![env, Type::I64, func, func],
            names: Vec::new(),
            body: Block {
                stmts: vec![
                    Stmt::Let(2, read(1)),
                    Stmt::Let(3, read(2)),
                    Stmt::Expr(e(
                        ExprKind::Assign(3, Box::new(e(ExprKind::Local(2), func))),
                        Type::Unit,
                    )),
                ],
                value: None,
            },
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        };
        assert_eq!(borrowing_locals(&f), vec![0, 2]);
    }

    /// `steps[1](steps[0](18))`: the argument moves `steps`, so the call
    /// can't borrow the function read from it; reading `steps` without
    /// moving it leaves the borrow.
    #[test]
    fn a_callee_is_not_borrowed_from_a_local_an_argument_moves() {
        let (list, func) = (Type::Ref(0), Type::Ref(1));
        let item = |base: ExprKind, i| {
            e(
                ExprKind::Index(
                    Box::new(e(base, list)),
                    Box::new(e(ExprKind::Int(i), Type::I64)),
                ),
                func,
            )
        };
        let callee = item(ExprKind::Local(0), 1);
        let call = |base| {
            e(
                ExprKind::CallValue(
                    Box::new(item(base, 0)),
                    vec![e(ExprKind::Int(18), Type::I64)],
                ),
                Type::I64,
            )
        };
        assert!(!callee_kept(&callee, &[call(ExprKind::Move(0))]));
        assert!(callee_kept(&callee, &[call(ExprKind::Local(0))]));
    }
}
