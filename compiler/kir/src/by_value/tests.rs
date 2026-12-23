// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values kept by value, on small programs written as KIR. The board
//! tests run whole programs in QEMU (`tools/cli/tests/boards.rs`).

use super::*;
use crate::{FieldShape, PrintPart, RtOp, Shape};

fn at(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 2 }
}

fn point() -> Shape {
    let field = |name: &str| FieldShape {
        name: name.into(),
        ty: Type::I32,
        secret: false,
        json: Vec::new(),
    };
    Shape::Record {
        name: "Point".into(),
        fields: vec![field("x"), field("y")],
        drop: false,
        columns: false,
    }
}

fn program(main: Vec<Stmt>) -> Program {
    Program {
        path: "1\tmain.kav".into(),
        functions: vec![Function {
            name: "main".into(),
            params: vec![],
            ret: Type::Unit,
            locals: vec![Type::Ref(0)],
            names: Vec::new(),
            body: Block {
                stmts: main,
                value: None,
            },
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        }],
        entry: 0,
        exports: vec![],
        shapes: vec![point()],
        quiet_from: 1,
        notes: vec![],
        tracy: false,
        debug: false,
        approvals: false,
        cores: false,
        blobs: vec![],
        inlined: Vec::new(),
    }
}

/// Whether any expression of `p`'s functions is a heap value.
fn any_ref(p: &Program) -> bool {
    p.functions
        .iter()
        .any(|f| crate::walk::any_in_block(&f.body, &mut |e| e.ty.is_ref()))
}

#[test]
fn a_record_becomes_its_fields() {
    let make = at(
        ExprKind::Record {
            variant: 0,
            fields: vec![
                at(ExprKind::Int(1), Type::I32),
                at(ExprKind::Int(2), Type::I32),
            ],
        },
        Type::Ref(0),
    );
    let y = at(
        ExprKind::GetField(Box::new(at(ExprKind::Local(0), Type::Ref(0))), 1),
        Type::I32,
    );
    let mut p = program(vec![
        Stmt::Let(0, make),
        Stmt::Print(vec![PrintPart::Value(y)]),
        Stmt::Print(vec![PrintPart::Value(at(ExprKind::Local(0), Type::Ref(0)))]),
    ]);
    assert_eq!(run(&mut p), vec![]);
    assert!(!any_ref(&p));
    let prints: Vec<&Stmt> = (p.functions[0].body.stmts.iter())
        .filter(|s| matches!(s, Stmt::Print(_)))
        .collect();
    let Stmt::Print(whole) = prints[1] else {
        unreachable!()
    };
    let texts: Vec<&str> = (whole.iter())
        .filter_map(|p| match p {
            PrintPart::Text(t) => Some(t.as_str()),
            PrintPart::Value(_) => None,
        })
        .collect();
    assert_eq!(texts, ["Point(x: ", ", y: ", ")"]);
}

#[test]
fn a_type_that_holds_text_stays_on_the_heap() {
    let mut layouts = layout::Layouts::new(&[Shape::Str]);
    assert!(!layouts.split(Type::Ref(0)));
    let shapes = [point()];
    let mut layouts = layout::Layouts::new(&shapes);
    assert_eq!(
        layouts.leaves(Type::Ref(0)),
        Some(vec![Type::I32, Type::I32])
    );
    assert_eq!(layouts.field(Type::Ref(0), 1, Type::I32), Some((1, 1)));
}

/// `let s = <text>` for a text local `s`, then `print(s)`, rewritten.
fn text_program(value: Expr) -> Program {
    let text = Type::Ref(1);
    let mut p = program(vec![
        Stmt::Let(0, value),
        Stmt::Print(vec![PrintPart::Value(at(ExprKind::Local(0), text))]),
    ]);
    p.shapes.push(Shape::Str);
    p.functions[0].locals = vec![text];
    p
}

#[test]
fn text_given_to_a_limit_is_written_into_a_room() {
    let text = Type::Ref(1);
    let made = at(
        ExprKind::Format(vec![
            at(ExprKind::Str("n = ".into()), text),
            at(ExprKind::Int(4), Type::I64),
        ]),
        text,
    );
    let fit = at(
        ExprKind::Rt(RtOp::StrFit, vec![made, at(ExprKind::Int(8), Type::I64)]),
        text,
    );
    let mut p = text_program(fit);
    assert_eq!(run(&mut p), vec![]);
    assert!(!any_ref(&p));
    let ops = |op: RtOp| {
        let mut n = 0;
        crate::walk::any_in_block(&p.functions[0].body, &mut |e| {
            n += usize::from(matches!(e.kind, ExprKind::Rt(o, _) if o == op));
            false
        });
        n
    };
    assert_eq!(ops(RtOp::BoardBuffer), 1);
    assert_eq!(ops(RtOp::BoardCapture), 1);
    assert_eq!(ops(RtOp::BoardText), 1);
}

#[test]
fn text_made_with_no_limit_is_refused() {
    let text = Type::Ref(1);
    let made = at(
        ExprKind::Format(vec![
            at(ExprKind::Str("n = ".into()), text),
            at(ExprKind::Int(4), Type::I64),
        ]),
        text,
    );
    let mut p = text_program(made);
    let problems = run(&mut p);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].1.contains("text made while running"));
}

#[test]
fn text_and_records_inside_values_have_their_places() {
    let field = |name: &str, ty: Type| FieldShape {
        name: name.into(),
        ty,
        secret: false,
        json: Vec::new(),
    };
    let shapes = [
        point(),
        Shape::Str,
        Shape::Record {
            name: "Pump".into(),
            fields: vec![field("flow", Type::I32), field("name", Type::Ref(1))],
            drop: false,
            columns: false,
        },
        Shape::Optional(Type::Ref(2)),
        Shape::List(Type::Ref(0)),
        Shape::List(Type::Ref(2)),
    ];
    let mut layouts = layout::Layouts::new(&shapes);
    // A text field is its length and address; an optional's come after
    // whether it is there.
    let table: [(u32, Option<usize>, Vec<usize>); 4] = [
        (2, Some(3), vec![1]),
        (3, Some(4), vec![2]),
        (1, None, vec![0]),
        (0, Some(2), vec![]),
    ];
    for (id, leaves, pairs) in table {
        let t = Type::Ref(id);
        assert_eq!(layouts.leaves(t).map(|l| l.len()), leaves, "{id}");
        assert_eq!(layouts.pairs(t), pairs, "{id}");
    }
    assert_eq!(layouts.field(Type::Ref(2), 1, Type::Ref(1)), Some((1, 2)));
    // A list of records of numbers is kept by value; of text, not yet.
    assert!(layouts.split(Type::Ref(4)));
    assert!(!layouts.split(Type::Ref(5)));
}
