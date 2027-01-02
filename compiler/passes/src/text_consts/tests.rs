// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::hoist_text_consts;
use kavach_kir::ir::*;

const TEXT: Type = Type::Ref(0);

fn e(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 1 }
}

fn text(s: &str) -> Expr {
    e(ExprKind::Str(s.into()), TEXT)
}

/// `fn main() { <before>; for i in 0..3 { <each statement of body> } }`,
/// with local 0 the loop's variable and local 1 a text local.
fn looping(before: Vec<Stmt>, body: Vec<Stmt>) -> Function {
    let mut stmts = before;
    stmts.push(Stmt::ForRange {
        var: 0,
        start: e(ExprKind::Int(0), Type::I64),
        end: e(ExprKind::Int(3), Type::I64),
        inclusive: false,
        body: Block {
            stmts: body,
            value: None,
        },
    });
    Function {
        name: "main".into(),
        params: Vec::new(),
        ret: Type::Unit,
        locals: vec![Type::I64, TEXT],
        names: Vec::new(),
        body: Block { stmts, value: None },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

/// The text constants left anywhere in `f`, and whether any is in a loop.
fn constants(f: &Function) -> (usize, bool) {
    let mut all = 0;
    kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        all += matches!(x.kind, ExprKind::Str(_)) as usize;
        false
    });
    let in_loop = f.body.stmts.iter().any(|s| match s {
        Stmt::ForRange { body, .. } => {
            kavach_kir::walk::any_in_block(body, &mut |x| matches!(x.kind, ExprKind::Str(_)))
        }
        _ => false,
    });
    (all, in_loop)
}

#[test]
fn a_constant_read_in_a_loop_is_made_once_before_it() {
    // `let t = "a" + "a"` in the loop: one local, set before the loop.
    let sum = e(
        ExprKind::Binary(BinOp::Add, Box::new(text("a")), Box::new(text("a"))),
        TEXT,
    );
    let mut f = looping(Vec::new(), vec![Stmt::Let(1, sum)]);
    hoist_text_consts(&mut f);
    assert_eq!(constants(&f), (1, false));
    assert!(matches!(
        &f.body.stmts[0],
        Stmt::Let(l, Expr { kind: ExprKind::Str(s), .. }) if *l == 2 && s == "a"
    ));
    assert_eq!(f.locals.len(), 3);
}

#[test]
fn constants_read_in_place_stay() {
    // A part of `"…{i}"`, and a constant outside any loop.
    let format = e(
        ExprKind::Format(vec![text("n = "), e(ExprKind::Local(0), Type::I64)]),
        TEXT,
    );
    let mut f = looping(vec![Stmt::Let(1, text("b"))], vec![Stmt::Let(1, format)]);
    hoist_text_consts(&mut f);
    assert_eq!(constants(&f), (2, true));
    assert_eq!(f.locals.len(), 2);
}

#[test]
fn a_compared_constant_stays() {
    // `let b = t == "a"` in the loop, `t` a text made before it.
    let t = e(ExprKind::Local(1), TEXT);
    let same = e(
        ExprKind::Binary(BinOp::Eq, Box::new(t), Box::new(text("a"))),
        Type::Bool,
    );
    let mut f = looping(vec![Stmt::Let(1, text("b"))], vec![Stmt::Expr(same)]);
    hoist_text_consts(&mut f);
    assert_eq!(constants(&f), (2, true));
    assert_eq!(f.locals.len(), 2);
}
