// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::fuse_loops;
use kavach_kir::ir::*;

const LIST: Type = Type::Ref(0);

fn e(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 1 }
}

fn local(l: Local, ty: Type) -> Expr {
    e(ExprKind::Local(l), ty)
}

fn assign(l: Local, value: Expr) -> Stmt {
    Stmt::Expr(e(ExprKind::Assign(l, Box::new(value)), Type::Unit))
}

/// `{ const src = <from>; let acc = <start>; for let in src { <body> }; acc }`
fn list_loop(from: Local, src: Local, acc: Local, var: Local, start: Expr, body: Stmt) -> Expr {
    list_loop_over(local(from, LIST), src, acc, var, start, body)
}

fn list_loop_over(from: Expr, src: Local, acc: Local, var: Local, start: Expr, body: Stmt) -> Expr {
    let ty = start.ty;
    e(
        ExprKind::Block(Block {
            stmts: vec![
                Stmt::Let(src, from),
                Stmt::Let(acc, start),
                Stmt::ForEach {
                    var,
                    index: var + 1,
                    list: src,
                    body: Block {
                        stmts: vec![body],
                        value: None,
                    },
                },
            ],
            value: Some(Box::new(local(acc, ty))),
        }),
        ty,
    )
}

/// Locals: 0 `items`, 1 `doubled`, 2–5 the `map` loop, 6 `total`,
/// 7–10 the `sum` loop.
/// `const doubled = items.map(x => x * 2); const total = doubled.sum(y => y)`,
/// then `extra`.
fn pipeline(sum_body: Stmt, extra: Vec<Stmt>) -> Function {
    pipeline_of(BinOp::Mul, sum_body, extra)
}

/// `pipeline`, with `x <op> 2` in place of `x * 2`.
fn pipeline_of(op: BinOp, sum_body: Stmt, extra: Vec<Stmt>) -> Function {
    let twice = e(
        ExprKind::Binary(
            op,
            Box::new(local(4, Type::I64)),
            Box::new(e(ExprKind::Int(2), Type::I64)),
        ),
        Type::I64,
    );
    let push = e(
        ExprKind::Rt(RtOp::ListPush, vec![local(3, LIST), twice]),
        LIST,
    );
    let map = list_loop(0, 2, 3, 4, e(ExprKind::List(vec![]), LIST), assign(3, push));
    let sum = list_loop(1, 7, 8, 9, e(ExprKind::Int(0), Type::I64), sum_body);
    let mut stmts = vec![Stmt::Let(1, map), Stmt::Let(6, sum)];
    stmts.extend(extra);
    let i = Type::I64;
    Function {
        name: "main".into(),
        params: vec![0],
        ret: Type::Unit,
        locals: vec![LIST, LIST, LIST, LIST, i, i, i, LIST, i, i, i],
        names: Vec::new(),
        body: Block { stmts, value: None },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

/// `total = total + y`
fn add_up() -> Stmt {
    let sum = e(
        ExprKind::Binary(
            BinOp::Add,
            Box::new(local(8, Type::I64)),
            Box::new(local(9, Type::I64)),
        ),
        Type::I64,
    );
    assign(8, sum)
}

fn fuse(mut f: Function) -> Function {
    fuse_loops(&mut f, &[Shape::List(Type::I64)], &Default::default());
    f
}

fn pushes(b: &Block) -> bool {
    kavach_kir::walk::any_in_block(b, &mut |e| {
        matches!(e.kind, ExprKind::Rt(RtOp::ListPush, _))
    })
}

#[test]
fn map_then_sum_becomes_one_loop_whose_steps_run_again_without_lists() {
    let f = fuse(pipeline(add_up(), vec![]));
    let [Stmt::Let(6, value)] = &f.body.stmts[..] else {
        panic!("one statement");
    };
    let ExprKind::Fallback(fast, slow) = &value.kind else {
        panic!("a fallback");
    };
    // Neither block pushes: the slow one runs the `map` alone, then both
    // steps again (spec 6.1).
    assert!(!pushes(fast) && !pushes(slow));
    assert!(matches!(slow.stmts[..], [Stmt::Expr(_)]));
    assert!(matches!(
        slow.value.as_deref().map(|v| &v.kind),
        Some(ExprKind::Block(_))
    ));
    // Their own locals are new ones.
    for b in [fast, slow] {
        assert!(!kavach_kir::walk::sets_local(b, 2) && !kavach_kir::walk::sets_local(b, 8));
    }
}

#[test]
fn a_loop_over_a_range_fuses_with_the_next() {
    // `(0..10).map(x => x * 2).sum(y => y)`, the map counting through
    // the range: `{ let acc = []; for x in 0..10 { acc.push(x * 2) }; acc }`.
    let mut f = pipeline(add_up(), vec![]);
    let Stmt::Let(_, map) = &mut f.body.stmts[0] else {
        panic!("the map");
    };
    let ExprKind::Block(b) = &mut map.kind else {
        panic!("a block");
    };
    let Some(Stmt::ForEach { var, body, .. }) = b.stmts.pop() else {
        panic!("a loop");
    };
    let int = |n| e(ExprKind::Int(n), Type::I64);
    b.stmts.remove(0);
    b.stmts.push(Stmt::ForRange {
        var,
        start: int(0),
        end: int(10),
        inclusive: false,
        body,
    });
    let f = fuse(f);
    let [Stmt::Let(6, value)] = &f.body.stmts[..] else {
        panic!("one statement");
    };
    let ExprKind::Fallback(fast, _) = &value.kind else {
        panic!("a fallback");
    };
    assert!(!pushes(fast));
    assert!(matches!(fast.stmts.last(), Some(Stmt::ForRange { .. })));
}

#[test]
fn a_loop_that_stops_early_fuses_only_after_steps_that_cant_fail() {
    // `x * 2` may overflow, so its every item must still run: not fused.
    let f = fuse(pipeline(Stmt::Break, vec![]));
    assert_eq!(f.body.stmts.len(), 2);
    // `x % 2` can't fail: fused, and the `break` leaves the one loop.
    let f = fuse(pipeline_of(BinOp::Rem, Stmt::Break, vec![]));
    assert_eq!(f.body.stmts.len(), 1);
}

#[test]
fn a_chain_written_as_one_expression_still_fuses() {
    // `const total = items.map(x => x * 2).sum(y => y)`: the map's block
    // nested inside the sum's first `const`, not its own statement.
    let twice = e(
        ExprKind::Binary(
            BinOp::Mul,
            Box::new(local(4, Type::I64)),
            Box::new(e(ExprKind::Int(2), Type::I64)),
        ),
        Type::I64,
    );
    let push = e(
        ExprKind::Rt(RtOp::ListPush, vec![local(3, LIST), twice]),
        LIST,
    );
    let map = list_loop(0, 2, 3, 4, e(ExprKind::List(vec![]), LIST), assign(3, push));
    let sum = list_loop_over(map, 7, 8, 9, e(ExprKind::Int(0), Type::I64), add_up());
    let i = Type::I64;
    let f = fuse(Function {
        name: "main".into(),
        params: vec![0],
        ret: Type::Unit,
        locals: vec![LIST, LIST, LIST, LIST, i, i, i, LIST, i, i, i],
        names: Vec::new(),
        body: Block {
            stmts: vec![Stmt::Let(6, sum)],
            value: None,
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    });
    let [Stmt::Let(6, value)] = &f.body.stmts[..] else {
        panic!("one statement");
    };
    let ExprKind::Fallback(fast, _) = &value.kind else {
        panic!("a fallback");
    };
    assert!(!kavach_kir::walk::any_in_block(fast, &mut |e| {
        matches!(e.kind, ExprKind::Rt(RtOp::ListPush, _))
    }));
}

#[test]
fn a_list_that_is_read_again_is_kept() {
    let again = Stmt::Expr(local(1, LIST));
    let f = fuse(pipeline(add_up(), vec![again]));
    assert_eq!(f.body.stmts.len(), 3);
}

#[test]
fn a_loop_that_prints_is_not_fused() {
    let print = Stmt::Print(vec![PrintPart::Value(local(9, Type::I64))]);
    let f = fuse(pipeline(print, vec![]));
    assert_eq!(f.body.stmts.len(), 2);
}

#[test]
fn a_loop_that_changes_an_outside_local_is_not_fused() {
    let f = fuse(pipeline(assign(6, local(9, Type::I64)), vec![]));
    assert_eq!(f.body.stmts.len(), 2);
}

/// Each block of a long `if` chain (a `match`) is read once: the `let`s
/// of every arm are found at once (it took time doubling with each arm).
#[test]
fn the_locals_of_a_long_if_chain_are_found_at_once() {
    let mut rest = Block::default();
    for arm in 0..200 {
        let lets = Block {
            stmts: vec![Stmt::Let(arm, e(ExprKind::Int(1), Type::I64))],
            value: None,
        };
        let cond = Box::new(e(ExprKind::Bool(true), Type::Bool));
        rest = Block {
            stmts: Vec::new(),
            value: Some(Box::new(e(ExprKind::If(cond, lets, rest), Type::Unit))),
        };
    }
    let mut out = Vec::new();
    super::defined(&rest, &mut out);
    assert_eq!(out, (0..200).collect::<Vec<Local>>());
}
