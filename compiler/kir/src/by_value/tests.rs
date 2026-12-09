// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values kept by value, on small programs written as KIR. The board
//! tests run whole programs in QEMU (`tools/cli/tests/boards.rs`).

use super::*;
use crate::{FieldShape, PrintPart, Shape};

fn at(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 2 }
}

fn point() -> Shape {
    let field = |name: &str| FieldShape {
        name: name.into(),
        ty: Type::I32,
        secret: false,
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
        cores: false,
        blobs: vec![],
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
