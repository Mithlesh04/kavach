// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A printed line comes out whole (spec 9.8): the values of a `print`
//! that can wait (a wait, or a call that can wait, as `cancel.rs` finds)
//! are all worked out first, in order, and only then is the line written.
//! Otherwise its first pieces would be out while a later one waited, and
//! another task's line would land in the middle; the interpreter builds
//! the whole line before it prints. A value that can print itself (a call
//! of a function that prints, as `Printing` finds) is worked out first
//! the same way, so its line comes before the `print`'s, as spec 3.10
//! says: a call's arguments come before the call. Other prints stay as
//! they are, so a GPU `map` printed at once still runs as one.

use kavach_kir::RtOp;
use kavach_kir::ir::*;
use kavach_kir::walk::{any_expr, any_in_block, blocks_mut};

/// Which functions can print: one that prints itself (a `print`, or a
/// line written with `io.write`'s op), calls one that can, or calls a
/// function value while some function used as a value can.
pub struct Printing {
    can_print: Vec<bool>,
    values_print: bool,
}

impl Printing {
    /// `values` says which functions are used as values.
    pub fn new(functions: &[Function], values: &[bool]) -> Printing {
        let n = functions.len();
        let mut p = Printing {
            can_print: vec![false; n],
            values_print: false,
        };
        loop {
            p.values_print = (0..n).any(|i| values[i] && p.can_print[i]);
            let mut changed = false;
            for (i, f) in functions.iter().enumerate() {
                if !p.can_print[i]
                    && (f.body.stmts.iter().any(prints)
                        || any_in_block(&f.body, &mut |e| p.prints(e)))
                {
                    p.can_print[i] = true;
                    changed = true;
                }
            }
            if !changed {
                return p;
            }
        }
    }

    /// Whether `e` itself can print: a call that can, a line written, or
    /// a `print` among the statements of its own blocks.
    pub fn prints(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Rt(RtOp::IoWrite, _) => true,
            ExprKind::Call(g, _) => self.can_print[*g as usize],
            ExprKind::CallValue(..) => self.values_print,
            ExprKind::Block(b) => b.stmts.iter().any(prints),
            ExprKind::If(_, a, b) | ExprKind::Fallback(a, b) => {
                a.stmts.iter().any(prints) || b.stmts.iter().any(prints)
            }
            _ => false,
        }
    }
}

/// Whether `s` is a `print`, or a loop with one among its statements.
fn prints(s: &Stmt) -> bool {
    match s {
        Stmt::Print(_) => true,
        Stmt::While { body, .. } | Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => {
            body.stmts.iter().any(prints)
        }
        _ => false,
    }
}

/// For each `print` in `f` with a value for which `waits` holds of some
/// part of it (a wait, or a value that can print).
pub fn print_whole_lines(f: &mut Function, waits: &mut impl FnMut(&Expr) -> bool) {
    let mut locals = std::mem::take(&mut f.locals);
    blocks_mut(&mut f.body, &mut |b| {
        let mut i = 0;
        while i < b.stmts.len() {
            let lets = hoist(&mut b.stmts[i], &mut locals, waits);
            let n = lets.len();
            b.stmts.splice(i..i, lets);
            i += n + 1;
        }
    });
    f.locals = locals;
}

/// For a `print` with a value that can wait: its values moved into
/// locals, set just before it, which are given back.
fn hoist(s: &mut Stmt, locals: &mut Vec<Type>, waits: &mut impl FnMut(&Expr) -> bool) -> Vec<Stmt> {
    let Stmt::Print(parts) = s else {
        return Vec::new();
    };
    let mut wait = |e: &Expr| any_expr(e, &mut *waits);
    if !parts
        .iter()
        .any(|p| matches!(p, PrintPart::Value(e) if wait(e)))
    {
        return Vec::new();
    }
    let mut lets = Vec::new();
    for p in parts.iter_mut() {
        let PrintPart::Value(e) = p else {
            continue;
        };
        let (ty, line) = (e.ty, e.line);
        let l = locals.len() as Local;
        locals.push(ty);
        let value = std::mem::replace(
            e,
            Expr {
                kind: ExprKind::Local(l),
                ty,
                line,
            },
        );
        lets.push(Stmt::Let(l, value));
    }
    lets
}

#[cfg(test)]
mod tests {
    use super::{Printing, print_whole_lines};
    use kavach_kir::ir::*;

    fn e(kind: ExprKind) -> Expr {
        Expr {
            kind,
            ty: Type::I64,
            line: 1,
        }
    }

    fn printing(value: Expr) -> Function {
        Function {
            name: "f".into(),
            params: Vec::new(),
            ret: Type::Unit,
            locals: Vec::new(),
            names: Vec::new(),
            body: Block {
                stmts: vec![Stmt::Print(vec![
                    PrintPart::Text("result ".into()),
                    PrintPart::Value(value),
                ])],
                value: None,
            },
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        }
    }

    /// `print("result {f()}")`, `f` able to wait: the call is made first,
    /// then the line.
    #[test]
    fn a_print_that_calls_works_out_its_values_first() {
        let mut f = printing(e(ExprKind::Call(0, Vec::new())));
        print_whole_lines(&mut f, &mut |x| matches!(x.kind, ExprKind::Call(..)));
        assert!(
            matches!(f.body.stmts[0], Stmt::Let(0, _)),
            "{:?}",
            f.body.stmts
        );
        assert!(
            matches!(&f.body.stmts[1], Stmt::Print(p) if matches!(&p[1], PrintPart::Value(Expr { kind: ExprKind::Local(0), .. })))
        );
    }

    /// `print("result {g()}")`, `g` printing a line of its own: the call
    /// is made first, so `g`'s line comes before this one, and so is a
    /// value whose block prints (`g` inlined). A call of `h`, which
    /// doesn't print, is left in the line.
    #[test]
    fn a_value_that_prints_is_worked_out_before_the_line() {
        let g = printing(e(ExprKind::Int(1)));
        let inlined = ExprKind::Block(g.body.clone());
        let h = Function {
            body: Block {
                stmts: Vec::new(),
                value: Some(Box::new(e(ExprKind::Int(3)))),
            },
            ..printing(e(ExprKind::Int(3)))
        };
        let p = Printing::new(&[g, h], &[false, false]);
        for value in [ExprKind::Call(0, Vec::new()), inlined] {
            let mut f = printing(e(value));
            print_whole_lines(&mut f, &mut |x| p.prints(x));
            assert!(
                matches!(f.body.stmts[0], Stmt::Let(0, _)),
                "{:?}",
                f.body.stmts
            );
        }
        let mut f = printing(e(ExprKind::Call(1, Vec::new())));
        print_whole_lines(&mut f, &mut |x| p.prints(x));
        assert_eq!(f.body.stmts.len(), 1);
    }

    /// `print("result {n}")`, which can't wait, is left as it is.
    #[test]
    fn a_print_of_plain_values_is_left_alone() {
        let mut f = printing(e(ExprKind::Int(3)));
        print_whole_lines(&mut f, &mut |x| matches!(x.kind, ExprKind::Call(..)));
        assert_eq!(f.body.stmts.len(), 1);
    }
}
