// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `no_heap` check on small programs written as KIR. The CLI's
//! board tests check it on Kavach source (`tools/cli/tests/boards.rs`).

use super::*;
use crate::{Function, PrintPart};

fn at(kind: ExprKind, ty: Type, line: u32) -> Expr {
    Expr { kind, ty, line }
}

fn program(main: Vec<Stmt>, helper: Vec<Stmt>, path: &str) -> Program {
    let f = |name: &str, stmts, line| Function {
        name: name.into(),
        params: vec![],
        ret: Type::Unit,
        locals: vec![Type::I64, Type::Ref(0)],
        names: Vec::new(),
        body: Block { stmts, value: None },
        line,
        fails: false,
        external: None,
        variadic: false,
    };
    Program {
        path: path.into(),
        functions: vec![f("main", main, 1), f("helper", helper, 50)],
        entry: 0,
        exports: vec![],
        shapes: vec![Shape::List(Type::I64), Shape::Str],
        quiet_from: 2,
        notes: vec![],
        tracy: false,
        debug: false,
        approvals: false,
        cores: false,
        blobs: vec![],
        inlined: Vec::new(),
    }
}

fn list(line: u32) -> Stmt {
    Stmt::Let(
        1,
        at(
            ExprKind::List(vec![at(ExprKind::Int(1), Type::I64, line)]),
            Type::Ref(0),
            line,
        ),
    )
}

#[test]
fn numbers_and_printing_pass() {
    let print = Stmt::Print(vec![
        PrintPart::Text("n = ".into()),
        PrintPart::Value(at(ExprKind::Int(3), Type::I64, 2)),
    ]);
    let panic = Stmt::Expr(at(
        ExprKind::Rt(
            RtOp::PanicText,
            vec![at(
                ExprKind::Format(vec![
                    at(ExprKind::Str("too big ".into()), Type::Ref(1), 3),
                    at(ExprKind::Local(0), Type::I64, 3),
                ]),
                Type::Ref(1),
                3,
            )],
        ),
        Type::Unit,
        3,
    ));
    assert_eq!(
        check(&program(vec![print, panic], vec![], "1\tmain.kav")),
        vec![]
    );
}

#[test]
fn a_list_without_a_limit_is_an_error_at_its_line() {
    let found = check(&program(vec![list(4)], vec![], "1\tmain.kav"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, 4);
    assert!(
        found[0].1.starts_with("a list without a limit"),
        "{}",
        found[0].1
    );
}

#[test]
fn the_standard_librarys_need_shows_at_the_call() {
    let call = Stmt::Expr(at(ExprKind::Call(1, vec![]), Type::Unit, 7));
    let found = check(&program(
        vec![call],
        vec![list(52)],
        "1\tmain.kav\n40\tstd/x.kav\tstd",
    ));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, 7);
    assert!(
        found[0].1.starts_with("`helper` needs a list"),
        "{}",
        found[0].1
    );
}

#[test]
fn the_version_text_is_taken_out() {
    let version = Stmt::Expr(at(ExprKind::Rt(RtOp::CliVersion, vec![]), Type::Unit, 1));
    let mut p = program(vec![version], vec![], "1\tmain.kav");
    assert_eq!(check(&p).len(), 1);
    strip_start(&mut p);
    assert_eq!(check(&p), vec![]);
}
