// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Decimal<digits: d, places: p>` in native code (spec 2.1). Its values
//! are `Decimal`s; each result in the type is rounded to `p` places, a
//! half away from zero (`DecRound`), and one whose size reaches 10 to the
//! `d - p` panics with the interpreter's words, or under `try` and
//! `catch` sets the `SizeError` `outcome` reads.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{Prim, Ty};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Shape, Stmt};
use kavach_resolver::DefId;

/// The operator method `name` is (spec 2.16): `a.add(b)` is `a + b`.
pub(crate) fn operator(name: &str) -> Option<BinOp> {
    Some(match name {
        "add" => BinOp::Add,
        "sub" => BinOp::Sub,
        "mul" => BinOp::Mul,
        "div" => BinOp::Div,
        "rem" => BinOp::Rem,
        _ => return None,
    })
}

impl<'a> Lowerer<'a> {
    /// The `Decimal<digits: d, places: p>` the checker gave `span`, if it
    /// gave one.
    pub(crate) fn places_at(&self, span: ast::Span) -> Option<Prim> {
        let p = match self.c.expr_types.get(&(span.start, span.end))? {
            Ty::Prim(p) => *p,
            Ty::Param(d) => return self.places_param(*d),
            // Or the one `m[k] op= x` changes under its key.
            Ty::Result(ok, _) | Ty::Optional(ok) => match **ok {
                Ty::Prim(p) => p,
                _ => return None,
            },
            _ => return None,
        };
        matches!(p, Prim::Places(..)).then_some(p)
    }

    /// The `Decimal<digits: d, places: p>` type parameter `def` stands
    /// for in the copy being made, if it is one (spec 2.9).
    pub(crate) fn places_param(&self, def: DefId) -> Option<Prim> {
        match self.wholes.get(&def)? {
            Ty::Prim(p @ Prim::Places(..)) => Some(*p),
            _ => None,
        }
    }

    /// `l op r`, both `Decimal`s, in type `p`: the result rounded, and a
    /// panic when it doesn't fit, as overflow is (spec 5.6).
    pub(crate) fn places_binary(
        &mut self,
        op: BinOp,
        l: ir::Expr,
        r: ir::Expr,
        p: Prim,
        line: u32,
    ) -> ir::Expr {
        let ty = l.ty;
        let (x, y) = (self.new_local(ty), self.new_local(ty));
        let made = self.at(
            K::Binary(
                op,
                Box::new(self.local_expr(x, line)),
                Box::new(self.local_expr(y, line)),
            ),
            ty,
            line,
        );
        let symbol = op.symbol();
        let why = vec![
            self.text_expr("decimal overflow: ", line),
            self.local_expr(x, line),
            self.text_expr(&format!(" {symbol} "), line),
            self.local_expr(y, line),
        ];
        let stmts = vec![Stmt::Let(x, l), Stmt::Let(y, r)];
        self.places_fit(stmts, made, why, p, false, line)
    }

    /// Call `e` lowered as `made`: when it is `d.round(n)`,
    /// `d.round_even(n)` or `xs.sum(f)` giving a `Decimal<digits: d,
    /// places: p>`, a result with more digits than it holds panics
    /// (spec 2.1, 5.6).
    pub(crate) fn places_call(
        &mut self,
        e: &ast::Expr,
        callee: &ast::Expr,
        made: ir::Expr,
    ) -> ir::Expr {
        let ast::ExprKind::Field { name, .. } = &callee.kind else {
            return made;
        };
        if !matches!(name.name.as_str(), "round" | "round_even" | "sum") {
            return made;
        }
        let Some(p) = self.places_at(e.span) else {
            return made;
        };
        let line = made.line;
        let held = self.new_local(made.ty);
        let value = self.local_expr(held, line);
        let why = vec![
            self.text_expr("decimal overflow: ", line),
            self.local_expr(held, line),
        ];
        self.places_fit(vec![Stmt::Let(held, made)], value, why, p, false, line)
    }

    /// `Decimal<digits: d, places: p>(arg)`, from any number: rounded, and
    /// a panic when it doesn't fit, or with `checked` a `SizeError`.
    pub(crate) fn places_convert(
        &mut self,
        arg: &'a ast::Expr,
        p: Prim,
        checked: bool,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let value = self.expr(arg)?;
        let from = value.ty;
        let held = self.new_local(from);
        let dec = self.decimal_type();
        let made = match self.shapes.shape(from) {
            Some(Shape::Decimal) => self.local_expr(held, line),
            _ => self.at(
                K::Convert(Box::new(self.local_expr(held, line)), true),
                dec,
                line,
            ),
        };
        let why = vec![self.local_expr(held, line)];
        Ok(self.places_fit(vec![Stmt::Let(held, value)], made, why, p, checked, line))
    }

    /// After `stmts`, `made` rounded to `p`'s places; when it doesn't fit,
    /// `why` and the type's name are the panic's text or the error's.
    fn places_fit(
        &mut self,
        mut stmts: Vec<Stmt>,
        made: ir::Expr,
        mut why: Vec<ir::Expr>,
        p: Prim,
        checked: bool,
        line: u32,
    ) -> ir::Expr {
        let Prim::Places(digits, places) = p else {
            return made;
        };
        let ty = self.decimal_type();
        let int = |me: &Self, n: i128| me.at(K::Int(n), ir::Type::I64, line);
        let rounded = self.at(
            K::Rt(
                RtOp::DecRound,
                vec![made, int(self, i128::from(places)), int(self, 0)],
            ),
            ty,
            line,
        );
        let t = self.new_local(ty);
        stmts.push(Stmt::Let(t, rounded));
        // The first size that doesn't fit: 10 to the `digits - places`.
        let limit = format!("1{}", "0".repeat(usize::from(digits - places)));
        let past = |me: &Self, op: BinOp, bound: String| {
            let bound = me.at(K::Decimal(bound), ty, line);
            let held = me.local_expr(t, line);
            me.at(
                K::Binary(op, Box::new(held), Box::new(bound)),
                ir::Type::Bool,
                line,
            )
        };
        let above = past(self, BinOp::Ge, limit.clone());
        let below = past(self, BinOp::Le, format!("-{limit}"));
        let bad = self.at(
            K::Or(Box::new(above), Box::new(below)),
            ir::Type::Bool,
            line,
        );
        why.push(self.text_expr(&format!(" doesn't fit in {}", p.name()), line));
        let text_ty = self.str_type();
        let why = self.at(K::Format(why), text_ty, line);
        let on_bad = if checked {
            let err_ty = self.error_type();
            let error = self.new_local(err_ty);
            stmts.push(Stmt::Let(error, self.at(K::None, err_ty, line)));
            self.pending_error = Some(error);
            self.at(K::Assign(error, Box::new(why)), ir::Type::Unit, line)
        } else {
            self.at(K::Rt(RtOp::PanicText, vec![why]), ir::Type::Unit, line)
        };
        stmts.push(Stmt::Expr(self.at(
            K::If(
                Box::new(bad),
                crate::lower_expr::wrap(on_bad, false),
                Block::default(),
            ),
            ir::Type::Unit,
            line,
        )));
        let value = self.local_expr(t, line);
        self.at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(value)),
            }),
            ty,
            line,
        )
    }

    /// Text `s` as an expression.
    pub(crate) fn text_expr(&mut self, s: &str, line: u32) -> ir::Expr {
        let ty = self.str_type();
        self.at(K::Str(s.to_string()), ty, line)
    }
}
