// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Straight arithmetic on small records of numbers, such as `std.vec`'s
//! `Mat4.product`: inlined up to a larger size. A call makes an object
//! for each record it takes and gives, which costs more than the
//! arithmetic; inlined, `sroa` splits the records into numbers, and LLVM
//! puts the four parts of a `Vec4<Float32>` side by side in one vector
//! register (spec 14.28).

use kavach_kir::ir::*;
use kavach_kir::walk::any_expr;

/// The size up to which such a function is inlined. `Mat4.product` is
/// about 640 expressions once its four `@`s are inlined into it.
pub(super) const MAX_PLAIN_SIZE: usize = 800;

/// Whether `f` takes or gives a record, every parameter and its result
/// are numbers or records of numbers, and its body has no loop and no
/// call left in it.
pub(super) fn straight_on_records(f: &Function, shapes: &[Shape]) -> bool {
    let none = std::collections::HashSet::new();
    let plain = |t: Type| crate::sroa::plain(t, shapes, &none, crate::sroa::DEPTH);
    let types = || {
        f.params
            .iter()
            .map(|p| f.locals[*p as usize])
            .chain([f.ret])
    };
    types().any(|t| t.is_ref()) && types().all(plain) && straight(&f.body)
}

/// A block of `let`s, assignments and checks of arithmetic, with no
/// loop, call, or object other than a record.
fn straight(b: &Block) -> bool {
    b.stmts.iter().all(|s| match s {
        Stmt::Let(_, e) | Stmt::Expr(e) => straight_expr(e),
        Stmt::Check { cond, .. } => straight_expr(cond),
        _ => false,
    }) && b.value.as_deref().is_none_or(straight_expr)
}

fn straight_expr(e: &Expr) -> bool {
    !any_expr(e, &mut |x| match &x.kind {
        ExprKind::If(_, a, b) => !straight(a) || !straight(b),
        ExprKind::Block(b) => !straight(b),
        ExprKind::Local(_)
        | ExprKind::Move(_)
        | ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Bool(_)
        | ExprKind::Char(_)
        | ExprKind::Binary(..)
        | ExprKind::Fast(..)
        | ExprKind::Unary(..)
        | ExprKind::Convert(..)
        | ExprKind::And(..)
        | ExprKind::Or(..)
        | ExprKind::GetField(..)
        | ExprKind::SetField(..)
        | ExprKind::Record { .. }
        | ExprKind::Assign(..) => false,
        _ => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(kind: ExprKind, ty: Type) -> Expr {
        Expr { kind, ty, line: 1 }
    }

    /// `fn f(p: P) -> P { P(x: p.x + 1.0, y: body) }`, with shapes
    /// 0 `P { x, y: Float32 }` and 1 `[Float32]`.
    fn f(param: Type, y: Expr) -> (Function, Vec<Shape>) {
        let field = |name: &str| FieldShape {
            name: name.into(),
            ty: Type::F32,
            secret: false,
            json: Vec::new(),
        };
        let shapes = vec![
            Shape::Record {
                drop: false,
                columns: false,
                name: "P".into(),
                fields: vec![field("x"), field("y")],
            },
            Shape::List(Type::F32),
        ];
        let x = e(
            ExprKind::GetField(Box::new(e(ExprKind::Local(0), param)), 0),
            Type::F32,
        );
        let one = e(ExprKind::Float(1.0), Type::F32);
        let x = e(
            ExprKind::Binary(BinOp::Add, Box::new(x), Box::new(one)),
            Type::F32,
        );
        let body = e(
            ExprKind::Record {
                variant: 0,
                fields: vec![x, y],
            },
            Type::Ref(0),
        );
        let f = Function {
            name: "f".into(),
            params: vec![0],
            ret: Type::Ref(0),
            locals: vec![param],
            names: Vec::new(),
            body: Block {
                stmts: Vec::new(),
                value: Some(Box::new(body)),
            },
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        };
        (f, shapes)
    }

    #[test]
    fn arithmetic_on_records_of_numbers_is_straight() {
        let (f, shapes) = f(Type::Ref(0), e(ExprKind::Float(2.0), Type::F32));
        assert!(straight_on_records(&f, &shapes));
    }

    #[test]
    fn a_call_a_list_or_a_runtime_op_is_not() {
        let call = e(ExprKind::Call(0, Vec::new()), Type::F32);
        let (f1, shapes) = f(Type::Ref(0), call);
        assert!(!straight_on_records(&f1, &shapes));
        let rt = e(ExprKind::Rt(RtOp::ListLen, Vec::new()), Type::F32);
        let (f2, shapes) = f(Type::Ref(0), rt);
        assert!(!straight_on_records(&f2, &shapes));
        let (f3, shapes) = f(Type::Ref(1), e(ExprKind::Float(2.0), Type::F32));
        assert!(!straight_on_records(&f3, &shapes), "a list parameter");
    }
}
