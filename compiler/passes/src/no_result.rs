// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! No result is read that wasn't given. The checker refuses a program
//! with a path that comes to the end of a function, or of a block whose
//! value is used, without a value (spec 4.1). Should it ever miss one,
//! the program stops there with a message, instead of going on with a
//! made-up value. Runs on every function, before the other passes.

use kavach_kir::RtOp;
use kavach_kir::ir::{Block, Expr, ExprKind, Function, Stmt, Type};
use kavach_kir::walk::{Part, exprs_mut, parts, stmt_parts};

const MESSAGE: &str =
    "internal compiler error: the code came to its end without the value it must give";

/// Makes every path of `f` that gives no value where one is needed stop.
pub fn stop_without_result(f: &mut Function) {
    if f.external.is_some() {
        return;
    }
    exprs_mut(&mut f.body, &mut |e| {
        let (ty, line) = (e.ty, e.line);
        match &mut e.kind {
            ExprKind::If(_, a, b) | ExprKind::Fallback(a, b) => {
                give_or_stop(a, ty, line);
                give_or_stop(b, ty, line);
            }
            ExprKind::Block(b) => give_or_stop(b, ty, line),
            _ => {}
        }
    });
    give_or_stop(&mut f.body, f.ret, f.line);
}

/// `block` must give a `ty`: stops at its end when it comes there
/// without one.
fn give_or_stop(block: &mut Block, ty: Type, line: u32) {
    let given = block.value.as_ref().is_some_and(|v| v.ty != Type::Unit);
    if ty == Type::Unit || given || leaves(block) {
        return;
    }
    let value = block.value.take().map(|v| Stmt::Expr(*v));
    block.stmts.extend(value);
    block.stmts.push(Stmt::Expr(Expr {
        kind: ExprKind::Panic(MESSAGE.into()),
        ty: Type::Unit,
        line,
    }));
}

/// Whether the code after `block` is never reached from its end.
fn leaves(block: &Block) -> bool {
    let last = match (block.value.as_deref(), block.stmts.last()) {
        (Some(v), _) | (None, Some(Stmt::Expr(v))) => v,
        (None, Some(Stmt::While { cond, body })) => {
            return matches!(cond.kind, ExprKind::Bool(true)) && !breaks(&mut body.clone());
        }
        (None, s) => return matches!(s, Some(Stmt::Return(_) | Stmt::Break | Stmt::Continue)),
    };
    match &last.kind {
        ExprKind::Panic(_)
        | ExprKind::Fail(_)
        | ExprKind::Rt(RtOp::PanicText | RtOp::CliExit, _) => true,
        ExprKind::If(_, a, b) | ExprKind::Fallback(a, b) => leaves(a) && leaves(b),
        ExprKind::Block(b) => leaves(b),
        _ => false,
    }
}

/// Whether a `break` in `block` leaves the loop it is the body of.
fn breaks(block: &mut Block) -> bool {
    let mut found = false;
    for s in &mut block.stmts {
        match s {
            Stmt::Break => found = true,
            // A `break` inside is that loop's own; one in its condition or
            // bounds leaves this one.
            Stmt::While { cond, .. } => found |= breaks_in(Part::Expr(cond)),
            Stmt::ForRange { start, end, .. } => {
                found |= breaks_in(Part::Expr(start)) | breaks_in(Part::Expr(end));
            }
            Stmt::ForEach { .. } => {}
            s => stmt_parts(s, &mut |p| found |= breaks_in(p)),
        }
    }
    found | (block.value.as_mut()).is_some_and(|v| breaks_in(Part::Expr(v)))
}

fn breaks_in(p: Part<'_>) -> bool {
    let mut found = false;
    match p {
        Part::Block(b) => return breaks(b),
        Part::Expr(e) => parts(e, &mut |p| found |= breaks_in(p)),
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(kind: ExprKind, ty: Type) -> Expr {
        Expr { kind, ty, line: 1 }
    }

    fn block(stmts: Vec<Stmt>) -> Block {
        Block { stmts, value: None }
    }

    fn endless(body: Vec<Stmt>) -> Stmt {
        Stmt::While {
            cond: e(ExprKind::Bool(true), Type::Bool),
            body: block(body),
        }
    }

    /// `if true { a } else { b }`, whose value is a `ty`.
    fn choose(a: Block, b: Block, ty: Type) -> Expr {
        let cond = Box::new(e(ExprKind::Bool(true), Type::Bool));
        e(ExprKind::If(cond, a, b), ty)
    }

    /// How many stops the pass adds to a function that gives a `ret`.
    fn stops(body: Block, ret: Type) -> usize {
        let mut f = Function {
            name: "f".into(),
            params: Vec::new(),
            ret,
            locals: Vec::new(),
            names: Vec::new(),
            body,
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        };
        stop_without_result(&mut f);
        let mut n = 0;
        kavach_kir::walk::any_in_block(&f.body, &mut |x| {
            n += usize::from(matches!(&x.kind, ExprKind::Panic(m) if m == MESSAGE));
            false
        });
        n
    }

    #[test]
    fn only_a_path_that_ends_without_its_value_stops() {
        let one = || Some(Box::new(e(ExprKind::Int(1), Type::I64)));
        let back = || block(vec![Stmt::Return(one().map(|v| *v))]);
        let valued = |v: Expr| Block {
            stmts: Vec::new(),
            value: Some(Box::new(v)),
        };
        let gives = || valued(e(ExprKind::Int(1), Type::I64));
        let nothing = || valued(e(ExprKind::Block(block(Vec::new())), Type::Unit));
        let leave_loop = || choose(block(vec![Stmt::Break]), block(Vec::new()), Type::Unit);
        let cases = [
            ("a value", gives(), 0),
            ("a return", back(), 0),
            ("nothing", block(Vec::new()), 1),
            ("a value of no type", nothing(), 1),
            (
                "an if with no else",
                valued(choose(back(), block(Vec::new()), Type::I64)),
                1,
            ),
            ("both leave", valued(choose(back(), back(), Type::I64)), 0),
            (
                "both leave, as a statement",
                block(vec![Stmt::Expr(choose(back(), back(), Type::Unit))]),
                0,
            ),
            ("an endless loop", block(vec![endless(Vec::new())]), 0),
            ("a loop left", block(vec![endless(vec![Stmt::Break])]), 1),
            (
                "a loop left inside a value",
                block(vec![endless(vec![Stmt::Let(0, leave_loop())])]),
                1,
            ),
            (
                "a loop inside left",
                block(vec![endless(vec![endless(vec![Stmt::Break])])]),
                0,
            ),
            (
                "left from the condition of a loop inside",
                block(vec![endless(vec![Stmt::While {
                    cond: valued(leave_loop()).value.map(|v| *v).expect("a value"),
                    body: block(Vec::new()),
                }])]),
                1,
            ),
        ];
        for (name, body, want) in cases {
            assert_eq!(stops(body, Type::I64), want, "{name}");
        }
        assert_eq!(stops(block(Vec::new()), Type::Unit), 0, "no value needed");
    }
}
