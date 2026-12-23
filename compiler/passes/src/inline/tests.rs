// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::{inline_calls, lift_returns};
use kavach_kir::ir::*;

fn e(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 1 }
}

fn int(n: i128) -> Expr {
    e(ExprKind::Int(n), Type::I64)
}

fn local(l: Local) -> Expr {
    e(ExprKind::Local(l), Type::I64)
}

/// `fn fib(n) { if n < 2 { return n }; fib(n - 1) + fib(n - 2) }`
fn fib() -> Function {
    let call = |k| {
        let arg = e(
            ExprKind::Binary(BinOp::Sub, Box::new(local(0)), Box::new(int(k))),
            Type::I64,
        );
        e(ExprKind::Call(0, vec![arg]), Type::I64)
    };
    let early = e(
        ExprKind::If(
            Box::new(e(
                ExprKind::Binary(BinOp::Lt, Box::new(local(0)), Box::new(int(2))),
                Type::Bool,
            )),
            Block {
                stmts: vec![Stmt::Return(Some(local(0)))],
                value: None,
            },
            Block::default(),
        ),
        Type::Unit,
    );
    Function {
        name: "fib".into(),
        params: vec![0],
        ret: Type::I64,
        locals: vec![Type::I64],
        names: Vec::new(),
        body: Block {
            stmts: vec![Stmt::Expr(early)],
            value: Some(Box::new(e(
                ExprKind::Binary(BinOp::Add, Box::new(call(1)), Box::new(call(2))),
                Type::I64,
            ))),
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

#[test]
fn an_early_return_becomes_if_else() {
    let mut f = fib();
    lift_returns(&mut f.body, f.ret);
    assert!(f.body.stmts.is_empty());
    let value = f.body.value.as_ref().expect("a value");
    let ExprKind::If(_, then, otherwise) = &value.kind else {
        panic!("an if");
    };
    assert!(matches!(
        then.value.as_deref().map(|v| &v.kind),
        Some(ExprKind::Local(0))
    ));
    assert!(matches!(
        otherwise.value.as_deref().map(|v| &v.kind),
        Some(ExprKind::Binary(BinOp::Add, ..))
    ));
}

#[test]
fn a_recursive_function_is_inlined_into_itself_two_levels() {
    let mut functions = vec![fib()];
    inline_calls(&mut functions, &[], &[], &[]);
    let f = &functions[0];
    // Each level replaces every call with a copy of the body as it is so
    // far: 2 calls become 4, then 16. Each call left is behind its own
    // copy of the quick exit.
    let (mut calls, mut guarded) = (0, 0);
    kavach_kir::walk::any_in_block(&f.body, &mut |e| {
        calls += matches!(e.kind, ExprKind::Call(0, _)) as usize;
        if let ExprKind::If(_, then, otherwise) = &e.kind {
            let early = matches!(
                then.value.as_deref().map(|v| &v.kind),
                Some(ExprKind::Local(_))
            );
            let call = matches!(
                otherwise.value.as_deref().map(|v| &v.kind),
                Some(ExprKind::Call(0, _))
            );
            guarded += (early && call) as usize;
        }
        false
    });
    assert_eq!((calls, guarded), (16, 16));
}

#[test]
fn a_quick_exit_that_could_panic_is_not_copied() {
    // `if n - 1 < 2 { return n }`: the subtraction can overflow, so the
    // test stays inside the function and no call gets a copy.
    let mut f = fib();
    let Stmt::Expr(early) = &mut f.body.stmts[0] else {
        panic!("an early return");
    };
    let ExprKind::If(test, ..) = &mut early.kind else {
        panic!("an if");
    };
    let minus = e(
        ExprKind::Binary(BinOp::Sub, Box::new(local(0)), Box::new(int(1))),
        Type::I64,
    );
    **test = e(
        ExprKind::Binary(BinOp::Lt, Box::new(minus), Box::new(int(2))),
        Type::Bool,
    );
    let mut functions = vec![f];
    inline_calls(&mut functions, &[], &[], &[]);
    assert_eq!(guarded_calls(&functions[0]), 0);
}

/// The calls of `fib` that stand behind a copy of its quick exit:
/// `if test { early } else { fib(…) }`.
fn guarded_calls(f: &Function) -> usize {
    let mut guarded = 0;
    kavach_kir::walk::any_in_block(&f.body, &mut |e| {
        if let ExprKind::If(_, _, otherwise) = &e.kind {
            let call = matches!(
                otherwise.value.as_deref().map(|v| &v.kind),
                Some(ExprKind::Call(0, _))
            );
            guarded += call as usize;
        }
        false
    });
    guarded
}

/// `fn twice(x) { x + x }` and `fn main() { twice(<arg>) }`.
fn twice_of(arg: Expr) -> Vec<Function> {
    let ty = arg.ty;
    let read = || e(ExprKind::Local(0), ty);
    let twice = Function {
        name: "twice".into(),
        params: vec![0],
        ret: ty,
        locals: vec![ty],
        names: Vec::new(),
        body: Block {
            stmts: Vec::new(),
            value: Some(Box::new(e(
                ExprKind::Binary(BinOp::Add, Box::new(read()), Box::new(read())),
                ty,
            ))),
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    let main = Function {
        name: "main".into(),
        params: Vec::new(),
        ret: ty,
        locals: Vec::new(),
        names: Vec::new(),
        body: Block {
            stmts: Vec::new(),
            value: Some(Box::new(e(ExprKind::Call(0, vec![arg]), ty))),
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    vec![twice, main]
}

/// The `const`s of the block `main`'s call became.
fn inlined_lets(functions: &[Function]) -> usize {
    match functions[1].body.value.as_deref().map(|v| &v.kind) {
        Some(ExprKind::Block(b)) => b.stmts.len(),
        _ => panic!("an inlined call"),
    }
}

#[test]
fn a_constant_argument_is_written_in_place_of_the_parameter() {
    let mut functions = twice_of(int(21));
    inline_calls(&mut functions, &[], &[], &[]);
    assert_eq!(inlined_lets(&functions), 0);
}

#[test]
fn text_read_twice_keeps_its_let() {
    // Each read of a text constant would make a new text object.
    let mut functions = twice_of(e(ExprKind::Str("ab".into()), Type::Ref(0)));
    inline_calls(&mut functions, &[], &[], &[]);
    assert_eq!(inlined_lets(&functions), 1);
}

/// `fn down(n) = if n == 0 { 7 } else { n + down(n - 1) }`, which
/// `unrecurse.rs` turns into a loop, and `fn main() = down(5)`.
fn down_and_main() -> Vec<Function> {
    let bin = |op: BinOp, a: Expr, b: Expr, ty: Type| {
        e(ExprKind::Binary(op, Box::new(a), Box::new(b)), ty)
    };
    let call = e(
        ExprKind::Call(0, vec![bin(BinOp::Sub, local(0), int(1), Type::I64)]),
        Type::I64,
    );
    let body = e(
        ExprKind::If(
            Box::new(bin(BinOp::Eq, local(0), int(0), Type::Bool)),
            Block {
                stmts: vec![],
                value: Some(Box::new(int(7))),
            },
            Block {
                stmts: vec![],
                value: Some(Box::new(bin(BinOp::Add, local(0), call, Type::I64))),
            },
        ),
        Type::I64,
    );
    let f = |name: &str, params: Vec<Local>, locals: Vec<Type>, value: Expr| Function {
        name: name.into(),
        params,
        ret: Type::I64,
        locals,
        names: Vec::new(),
        body: Block {
            stmts: vec![],
            value: Some(Box::new(value)),
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    let mut down = f("down", vec![0], vec![Type::I64], body);
    crate::unrecurse::unrecurse(0, &mut down);
    let main = f(
        "main",
        vec![],
        vec![],
        e(ExprKind::Call(0, vec![int(5)]), Type::I64),
    );
    vec![down, main]
}

/// A recursion turned loop is inlined as its loop, falling back to a call,
/// so the caller's arguments bound the loop; but never into its own code
/// as written, which would run the loop again at every level.
#[test]
fn a_recursion_turned_loop_is_inlined_as_its_loop() {
    let mut fs = down_and_main();
    inline_calls(&mut fs, &[], &[], &[]);
    let fallback = |f: &Function| match f.body.value.as_deref().map(|v| &v.kind) {
        Some(ExprKind::Block(b)) => match b.value.as_deref().map(|v| &v.kind) {
            Some(ExprKind::Fallback(fast, slow)) => Some((fast.clone(), slow.clone())),
            _ => None,
        },
        Some(ExprKind::Fallback(fast, slow)) => Some((fast.clone(), slow.clone())),
        _ => None,
    };
    let calls = |b: &Block| {
        kavach_kir::walk::any_in_block(b, &mut |x| matches!(x.kind, ExprKind::Call(0, _)))
    };
    let (fast, slow) = fallback(&fs[1]).expect("main holds the loop");
    assert!(!calls(&fast) && calls(&slow));
    let (_, own_slow) = fallback(&fs[0]).expect("down is still a loop");
    assert!(!kavach_kir::walk::any_in_block(
        &own_slow,
        &mut |x| matches!(x.kind, ExprKind::Fallback(..))
    ));
}

/// A function of one `Int` parameter whose body is `value` (reading the
/// parameter as local 0).
fn unary(name: &str, value: Expr) -> Function {
    Function {
        name: name.into(),
        params: vec![0],
        ret: Type::I64,
        locals: vec![Type::I64],
        names: Vec::new(),
        body: Block {
            stmts: Vec::new(),
            value: Some(Box::new(value)),
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

fn plus(a: Expr, b: Expr) -> Expr {
    e(
        ExprKind::Binary(BinOp::Add, Box::new(a), Box::new(b)),
        Type::I64,
    )
}

fn call(f: FuncId, arg: Expr) -> Expr {
    e(ExprKind::Call(f, vec![arg]), Type::I64)
}

fn calls_left(f: &Function) -> usize {
    let mut n = 0;
    kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        n += matches!(x.kind, ExprKind::Call(..)) as usize;
        false
    });
    n
}

/// `a(x) = b(x) + 1`, `b(x) = c(x) + 2`, `c(x) = x * 2`, listed callers
/// first: `a` ends with no call, as callees are inlined first.
#[test]
fn a_chain_of_calls_flattens() {
    let mut functions = vec![
        unary("a", plus(call(1, local(0)), int(1))),
        unary("b", plus(call(2, local(0)), int(2))),
        unary(
            "c",
            e(
                ExprKind::Binary(BinOp::Mul, Box::new(local(0)), Box::new(int(2))),
                Type::I64,
            ),
        ),
    ];
    inline_calls(&mut functions, &[], &[], &[]);
    assert_eq!(calls_left(&functions[0]), 0);
    assert_eq!(calls_left(&functions[1]), 0);
}

/// `big(x)`, over the usual size, is inlined where it is called from one
/// place only; called from two places, it stays a call.
#[test]
fn a_function_called_once_is_inlined_up_to_a_larger_size() {
    let big = || {
        let value = (0..30).fold(local(0), |acc, k| plus(acc, int(k)));
        unary("big", value)
    };
    let mut once = vec![big(), unary("main", call(0, int(1)))];
    inline_calls(&mut once, &[], &[], &[]);
    assert_eq!(calls_left(&once[1]), 0);
    let mut twice = vec![big(), unary("main", plus(call(0, int(1)), call(0, int(2))))];
    inline_calls(&mut twice, &[], &[], &[]);
    assert_eq!(calls_left(&twice[1]), 2);
    // A `gpu fn` keeps it a call: the GPU's backend may know it.
    let mut on_gpu = vec![big(), unary("shade", call(0, int(1)))];
    inline_calls(&mut on_gpu, &[], &[false, true], &[]);
    assert_eq!(calls_left(&on_gpu[1]), 1);
}

/// A small function of `std.vec` stays a call in a `gpu fn`, where the
/// WGSL backend makes it the GPU's own `length`, and is inlined elsewhere.
#[test]
fn std_vec_stays_a_call_in_a_gpu_fn() {
    let length = || unary("std.vec Vec3.length", local(0));
    let mut on_gpu = vec![length(), unary("shade", call(0, int(1)))];
    inline_calls(&mut on_gpu, &[], &[false, true], &[]);
    assert_eq!(calls_left(&on_gpu[1]), 1);
    let mut on_cpu = vec![length(), unary("main", call(0, int(1)))];
    inline_calls(&mut on_cpu, &[], &[], &[]);
    assert_eq!(calls_left(&on_cpu[1]), 0);
}

/// `add(n, { n = 5; 1 })`, where `add` gives its first parameter: the
/// first argument is kept before the second sets `n`; with a second that
/// sets nothing, the name is read in place, with no copy.
#[test]
fn an_argument_a_later_one_sets_is_read_first() {
    for sets in [true, false] {
        let mut add = fib();
        add.name = "add".into();
        add.params = vec![0, 1];
        add.locals = vec![Type::I64, Type::I64];
        add.body = Block {
            stmts: Vec::new(),
            value: Some(Box::new(e(
                ExprKind::Binary(BinOp::Add, Box::new(local(0)), Box::new(local(1))),
                Type::I64,
            ))),
        };
        let set = Stmt::Expr(e(ExprKind::Assign(0, Box::new(int(5))), Type::Unit));
        let second = Block {
            stmts: if sets { vec![set] } else { Vec::new() },
            value: Some(Box::new(int(1))),
        };
        let second = e(ExprKind::Block(second), Type::I64);
        let mut main = fib();
        main.name = "main".into();
        main.params = Vec::new();
        main.body = Block {
            stmts: vec![Stmt::Let(0, int(3))],
            value: Some(Box::new(e(
                ExprKind::Call(0, vec![local(0), second]),
                Type::I64,
            ))),
        };
        let mut functions = vec![add, main];
        inline_calls(&mut functions, &[], &[false, false], &[]);
        let value = functions[1].body.value.as_ref().expect("a value");
        let ExprKind::Block(b) = &value.kind else {
            panic!("inlined: {value:?}");
        };
        let kept = |s: &Stmt| matches!(s, Stmt::Let(_, x) if matches!(x.kind, ExprKind::Local(0)));
        assert_eq!(b.stmts.iter().any(kept), sets, "{b:?}");
    }
}
