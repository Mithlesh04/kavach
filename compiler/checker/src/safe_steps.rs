// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whether a chain step's function can fail or panic (spec 6.1). When in
//! doubt it can.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{BinaryOp, Block, Expr, ExprKind, StmtKind, StrPart, UnaryOp};

/// Methods of text that only read it, whatever it and their arguments are.
const TEXT_READS: [&str; 7] = [
    "len",
    "is_empty",
    "trim",
    "trim_start",
    "trim_end",
    "starts_with",
    "ends_with",
];

impl Checker<'_> {
    /// Whether `e` surely neither fails nor panics: it reads names, fields
    /// and literals, compares, picks with `if` and `??`, divides by a
    /// constant, calculates with floats, makes one of a number, writes built-in values in text, and calls a few methods
    /// of text.
    pub(crate) fn safe(&self, e: &Expr) -> bool {
        let own_op = |a: &Expr, b: &Expr| self.user_ops.contains_key(&(a.span.start, b.span.end));
        match &e.kind {
            ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Char(_)
            | ExprKind::Bool(_)
            | ExprKind::None
            | ExprKind::Name(_)
            | ExprKind::It
            | ExprKind::SelfValue => true,
            ExprKind::Str(parts) => parts.iter().all(|p| match p {
                StrPart::Text(_) => true,
                StrPart::Expr(x) => self.is_prim(x) && self.safe(x),
            }),
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => self.safe(base),
            ExprKind::Unary(UnaryOp::Not, x) => self.safe(x),
            ExprKind::Unary(UnaryOp::Neg, x) => self.holds_float(x) && self.safe(x),
            ExprKind::Tuple(xs) | ExprKind::List(xs) => xs.iter().all(|x| self.safe(x)),
            ExprKind::Binary(op, a, b) => {
                let compares = matches!(
                    op,
                    BinaryOp::Eq
                        | BinaryOp::NotEq
                        | BinaryOp::Lt
                        | BinaryOp::Le
                        | BinaryOp::Gt
                        | BinaryOp::Ge
                        | BinaryOp::And
                        | BinaryOp::Or
                        | BinaryOp::Default
                );
                // `i % 7`: a constant other than 0 (and -1, which isn't
                // written as one number) can't fail.
                let by_constant = matches!(op, BinaryOp::Rem | BinaryOp::Div)
                    && matches!(b.kind, ExprKind::Int(n) if n != 0);
                // Floats never overflow into a panic: `1.0 / 0.0` is `inf`.
                let floats = matches!(
                    op,
                    BinaryOp::Add
                        | BinaryOp::Sub
                        | BinaryOp::Mul
                        | BinaryOp::Div
                        | BinaryOp::Rem
                        | BinaryOp::Pow
                ) && self.holds_float(a)
                    && self.holds_float(b);
                (compares || by_constant || floats) && !own_op(a, b) && self.safe(a) && self.safe(b)
            }
            ExprKind::Compare(first, links) => {
                let mut left = &**first;
                for (_, x) in links {
                    if own_op(left, x) || !self.safe(x) {
                        return false;
                    }
                    left = x;
                }
                self.safe(first)
            }
            ExprKind::If {
                cond,
                then,
                otherwise: Some(other),
            } => self.safe(cond) && self.safe_block(then) && self.safe(other),
            ExprKind::Block(b) => self.safe_block(b),
            ExprKind::Call { callee, args, .. } => {
                // `Float(x)` of a number: the nearest one.
                if let (ExprKind::Name(n), [x]) = (&callee.kind, &args[..])
                    && matches!(n.name.as_str(), "Float" | "Float32")
                {
                    let number = (self.holds_float(&x.value))
                        || matches!(self.noted_type(&x.value), Some(Ty::Prim(p)) if p.is_int());
                    return number && self.safe(&x.value);
                }
                let ExprKind::Field {
                    base,
                    name,
                    optional: false,
                } = &callee.kind
                else {
                    return false;
                };
                let known = match self.noted_type(base) {
                    Some(Ty::Prim(Prim::String)) => TEXT_READS.contains(&name.name.as_str()),
                    Some(Ty::List(_)) => matches!(name.name.as_str(), "len" | "is_empty"),
                    _ => false,
                };
                known && self.safe(base) && args.iter().all(|a| self.safe(&a.value))
            }
            _ => false,
        }
    }

    /// Whether `b` is one safe expression.
    fn safe_block(&self, b: &Block) -> bool {
        matches!(&b.stmts[..], [s] if matches!(&s.kind, StmtKind::Expr(e) if self.safe(e)))
    }

    fn holds_float(&self, e: &Expr) -> bool {
        let t = self.noted_type(e);
        matches!(t, Some(Ty::Prim(Prim::Float | Prim::Float32)))
    }

    /// Whether `e` is a number, text, a `Bool` or a `Char`: writing one in
    /// text runs no code of the program's.
    fn is_prim(&self, e: &Expr) -> bool {
        matches!(self.noted_type(e), Some(Ty::Prim(_)))
    }

    /// The type `e` was just found to have.
    pub(crate) fn noted_type(&self, e: &Expr) -> Option<Ty> {
        let at = e.type_span();
        let found = self.expr_types.iter().rev().find(|(s, _)| *s == at);
        found.map(|(_, t)| self.inf.resolve(t))
    }
}
