// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::{Change, Hot, const_slots, run_hot};
use kavach_kir::{BinOp, Block, Expr, ExprKind, Function, Program, RtOp, Shape, Stmt, Type};
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Constants by name, each with its slot.
type Consts<'a> = &'a [(&'a str, i128)];

fn at(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 1 }
}

fn function(name: &str, ret: Type, body: Block) -> Function {
    Function {
        name: name.into(),
        params: Vec::new(),
        ret,
        locals: Vec::new(),
        names: Vec::new(),
        body,
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

/// `fn step() -> Int { step }` and `fn main() { while step() != 2 {} }`,
/// with the constants `consts`, each kept in its slot.
fn program(step: i128, consts: Consts) -> Program {
    let value = |e: Expr| Block {
        stmts: Vec::new(),
        value: Some(Box::new(e)),
    };
    let call = at(ExprKind::Call(0, Vec::new()), Type::I64);
    let two = at(ExprKind::Int(2), Type::I64);
    let cond = at(
        ExprKind::Binary(BinOp::Ne, Box::new(call), Box::new(two)),
        Type::Bool,
    );
    let main = Block {
        stmts: vec![Stmt::While {
            cond,
            body: Block::default(),
        }],
        value: None,
    };
    let mut functions = vec![
        function("step", Type::I64, value(at(ExprKind::Int(step), Type::I64))),
        function("main", Type::Unit, main),
    ];
    for (name, slot) in consts {
        let n = at(ExprKind::Int(*slot), Type::I64);
        let has = at(ExprKind::Rt(RtOp::ConstHas, vec![n]), Type::Bool);
        functions.push(function(&format!("const {name}"), Type::Bool, value(has)));
    }
    Program {
        path: "hot.kav".into(),
        quiet_from: functions.len() as u32,
        functions,
        entry: 1,
        exports: Vec::new(),
        shapes: vec![Shape::Str],
        notes: Vec::new(),
        tracy: false,
        debug: false,
        approvals: false,
        cores: false,
        blobs: Vec::new(),
        inlined: Vec::new(),
    }
}

#[test]
fn a_function_is_swapped_while_a_loop_calls_it() {
    let (changes, given) = mpsc::channel();
    let run = std::thread::spawn(move || run_hot(&program(1, &[]), &[], given));
    std::thread::sleep(Duration::from_millis(200));
    assert!(!run.is_finished(), "`step` gives 1, so the loop goes on");
    let (answer, said) = mpsc::channel();
    let change = |program| Change {
        program,
        answer: answer.clone(),
    };
    // Another kind of value can't be swapped in: the loop goes on.
    let mut other = program(2, &[]);
    other.shapes.push(Shape::Decimal);
    changes.send(change(other)).unwrap();
    let why = said.recv_timeout(Duration::from_secs(30)).unwrap();
    assert_eq!(why, Err("changed the kinds of values it makes".into()));
    std::thread::sleep(Duration::from_millis(100));
    assert!(!run.is_finished(), "still the old `step`");
    // The new `step` gives 2: the loop, still running, ends.
    changes.send(change(program(2, &[]))).unwrap();
    assert_eq!(said.recv_timeout(Duration::from_secs(30)).unwrap(), Ok(()));
    let start = Instant::now();
    while !run.is_finished() {
        assert!(start.elapsed() < Duration::from_secs(30), "never swapped");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(run.join().unwrap(), Ok(0));
}

#[test]
fn a_kept_constant_keeps_its_slot() {
    let hot = |consts: Consts| Hot {
        gens: Vec::new(),
        shapes: vec![Shape::Str],
        slots: const_slots(&program(1, consts)),
        cores: false,
    };
    let moved = Err("changed the constants it keeps (`b`)".to_string());
    // (kept before, kept by the change, swapped or why not)
    let table: [(Consts, Consts, Result<(), String>); 4] = [
        (&[("a", 0)], &[("a", 0)], Ok(())),
        (&[("a", 0)], &[("a", 0), ("b", 1)], Ok(())),
        (&[("a", 0), ("b", 1)], &[("b", 0)], moved.clone()),
        (&[("a", 0)], &[("b", 0)], moved),
    ];
    for (before, after, want) in table {
        assert_eq!(hot(before).swappable(&program(1, after)), want, "{after:?}");
    }
}

/// Only a program's start gives it a worker per core, so a change with
/// its first `spawn cores` runs it again.
#[test]
fn the_first_task_on_every_core_runs_the_program_again() {
    let new = Program {
        cores: true,
        ..program(1, &[])
    };
    for (cores, want) in [
        (true, Ok(())),
        (
            false,
            Err("spawns its first task on every core".to_string()),
        ),
    ] {
        let hot = Hot {
            gens: Vec::new(),
            shapes: vec![Shape::Str],
            slots: HashMap::new(),
            cores,
        };
        assert_eq!(hot.swappable(&new), want);
    }
}
