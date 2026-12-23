// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The NaN watch (spec 5.9): with it on, each float operator and
//! `std.math` function the program's own code writes is worked out by
//! the runtime (`NanWatch`), which panics when it gives `NaN`. With it
//! off this pass doesn't run, so a program pays nothing.

use kavach_kir::RtOp;
use kavach_kir::ir::{BinOp, Expr, ExprKind, Function, Type};

/// The operators watched. `NanWatch`'s fourth operand is `-1 - place`
/// here, `-11 - place` on `Float32`s, or a `std.math` op's code, with
/// `1 << 16` added for an `fma` of `Float32`s; its first three are the
/// operation's operands.
pub const WATCHED: [BinOp; 5] = [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div, BinOp::Rem];

/// Watches `f`'s float operations on lines before `std_from`, the first
/// line of the standard library, whose code makes `NaN` on purpose.
pub fn watch_nan(f: &mut Function, std_from: u32) {
    kavach_kir::walk::exprs_mut(&mut f.body, &mut |e| {
        if kavach_kir::inlined::written(e.line) < std_from {
            watch(e);
        }
    });
}

/// `e` through `NanWatch`, when it is a watched float operation.
fn watch(e: &mut Expr) {
    let what = match &e.kind {
        ExprKind::Binary(op, _, _) if matches!(e.ty, Type::F64 | Type::F32) => {
            let Some(place) = WATCHED.iter().position(|o| o == op) else {
                return;
            };
            let narrow = if e.ty == Type::F32 { 10 } else { 0 };
            -1 - narrow - place as i128
        }
        ExprKind::Rt(op, args) if e.ty == Type::F64 && is_math(*op) => {
            // `fma`'s fourth operand is 1 for `Float32`s (`lower_power.rs`).
            let narrow = matches!(args.get(3).map(|a| &a.kind), Some(ExprKind::Int(1)));
            i128::from(op.code()) + if narrow { 1 << 16 } else { 0 }
        }
        _ => return,
    };
    let line = e.line;
    let int = |n: i128| Expr {
        kind: ExprKind::Int(n),
        ty: Type::I64,
        line,
    };
    let mut args = match std::mem::replace(&mut e.kind, ExprKind::None) {
        ExprKind::Binary(_, a, b) => vec![*a, *b],
        ExprKind::Rt(_, args) => args,
        _ => unreachable!("matched above"),
    };
    // `fma`'s fourth operand, a constant, is in `what` now.
    args.truncate(3);
    args.resize_with(3, || int(0));
    args.push(int(what));
    e.kind = ExprKind::Rt(RtOp::NanWatch, args);
}

/// `std.math`'s functions of floats (14.5), `round(x, places)` too.
fn is_math(op: RtOp) -> bool {
    op == RtOp::FloatRoundTo || format!("{op:?}").starts_with("Math")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn float(kind: ExprKind, ty: Type) -> Expr {
        Expr { kind, ty, line: 3 }
    }

    fn int(n: i128) -> Expr {
        float(ExprKind::Int(n), Type::I64)
    }

    /// Float operators and `std.math` calls go through the runtime, with
    /// four operands; other
    /// operations, and the standard library's lines, stay as they are.
    #[test]
    fn only_float_operations_of_the_program_are_watched() {
        let x = || Box::new(float(ExprKind::Float(1.0), Type::F64));
        let cases = [
            (
                float(ExprKind::Binary(BinOp::Div, x(), x()), Type::F64),
                10,
                Some(-4),
            ),
            (
                float(ExprKind::Binary(BinOp::Add, x(), x()), Type::F32),
                10,
                Some(-11),
            ),
            (
                float(ExprKind::Rt(RtOp::MathSqrt, vec![*x()]), Type::F64),
                10,
                Some(RtOp::MathSqrt.code() as i128),
            ),
            (
                float(
                    ExprKind::Rt(RtOp::MathFma, vec![*x(), *x(), *x(), int(1)]),
                    Type::F64,
                ),
                10,
                Some(RtOp::MathFma.code() as i128 + (1 << 16)),
            ),
            (
                float(
                    ExprKind::Rt(RtOp::FloatRoundTo, vec![*x(), int(2), int(0)]),
                    Type::F64,
                ),
                10,
                Some(RtOp::FloatRoundTo.code() as i128),
            ),
            (
                float(ExprKind::Binary(BinOp::Lt, x(), x()), Type::Bool),
                10,
                None,
            ),
            (
                float(ExprKind::Binary(BinOp::Add, x(), x()), Type::I64),
                10,
                None,
            ),
            (
                float(ExprKind::Binary(BinOp::Div, x(), x()), Type::F64),
                3,
                None,
            ),
        ];
        for (i, (e, std_from, want)) in cases.into_iter().enumerate() {
            let mut f = Function {
                name: "f".into(),
                params: Vec::new(),
                ret: Type::Unit,
                locals: Vec::new(),
                names: Vec::new(),
                body: kavach_kir::ir::Block {
                    stmts: vec![kavach_kir::ir::Stmt::Expr(e)],
                    value: None,
                },
                line: 1,
                fails: false,
                external: None,
                variadic: false,
            };
            watch_nan(&mut f, std_from);
            let kavach_kir::ir::Stmt::Expr(e) = &f.body.stmts[0] else {
                unreachable!()
            };
            let got = match &e.kind {
                ExprKind::Rt(RtOp::NanWatch, args) => match args[3].kind {
                    ExprKind::Int(n) => Some(n),
                    _ => None,
                },
                _ => None,
            };
            assert_eq!(got, want, "case {i}");
        }
    }
}
