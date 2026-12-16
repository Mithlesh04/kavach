// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Int(text)` and friends in native code (spec 2.1): text read as a
//! number, `Bool` or `Char`. A literal was checked while compiling, so it
//! becomes its value here; other text is read when the program runs, a
//! call that can fail (`Parse`, only inside `LetResult`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{Prim, Ty};
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type, UnOp};

/// The text of a string literal with no `{…}` in it.
fn literal_text(e: &ast::Expr) -> Option<String> {
    let ast::ExprKind::Str(parts) = &e.kind else {
        return None;
    };
    parts
        .iter()
        .map(|p| match p {
            ast::StrPart::Text(t) => Some(t.as_str()),
            ast::StrPart::Expr(_) => None,
        })
        .collect()
}

impl<'a> Lowerer<'a> {
    /// Whether `e` is text: a `String`, or a view of one (spec 2.18).
    pub(crate) fn is_text(&self, e: &ast::Expr) -> bool {
        matches!(
            self.type_at(e.span),
            Some(Ty::Prim(Prim::String) | Ty::Builtin("StrView", _))
        )
    }

    /// `T(text)` giving `ty`.
    pub(crate) fn convert_text(
        &mut self,
        text: &'a ast::Expr,
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let Some(literal) = literal_text(text) else {
            if let Some(Ty::Result(read, _)) = self.type_at(span)
                && let Some(p) = self.narrow(&read)
            {
                return self.whole_from_text(text, p, ty, line);
            }
            return Ok(ir::Expr {
                kind: K::Parse(Box::new(self.expr(text)?)),
                ty,
                line,
            });
        };
        let s = literal.trim();
        let bad = || self.unsupported("this conversion", span);
        let kind = match ty {
            Type::F64 => K::Float(s.parse().map_err(|_| bad())?),
            Type::F32 => K::Float(f64::from(s.parse::<f32>().map_err(|_| bad())?)),
            Type::Bool => K::Bool(s == "true"),
            Type::Char => K::Char(literal.chars().next().ok_or_else(bad)?),
            t if t.is_int() => K::Int(s.parse().map_err(|_| bad())?),
            _ if matches!(self.shapes.shape(ty), Some(Shape::Decimal | Shape::BigInt)) => {
                K::Decimal(s.to_string())
            }
            _ => return Err(bad()),
        };
        Ok(ir::Expr { kind, ty, line })
    }

    /// `UInt<bits: 12>(text)`, or a range of it: the number read, and
    /// checked against the limits of `p`. One that isn't there or doesn't
    /// fit sets the error `outcome` reads.
    fn whole_from_text(
        &mut self,
        text: &'a ast::Expr,
        p: Prim,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let text = self.expr(text)?;
        let (text_ty, err_ty) = (text.ty, self.error_type());
        let (held, read) = (self.new_local(text_ty), self.new_local(ty));
        let (failed, error) = (self.new_local(err_ty), self.new_local(err_ty));
        let fine = self.new_local(Type::Bool);
        let get = |me: &Self, l| Box::new(me.local_expr(l, line));
        let call = self.at(K::Parse(get(self, held)), ty, line);
        let bad = self.at(K::IsSome(get(self, failed)), Type::Bool, line);
        let number = self.at(K::Unary(UnOp::Not, Box::new(bad)), Type::Bool, line);
        let fits = self.whole_fits(*get(self, read), p, line);
        let fits = self.at(K::And(Box::new(number), Box::new(fits)), Type::Bool, line);
        let why = vec![
            self.text_expr("`", line),
            *get(self, held),
            self.text_expr(&format!("` is not a valid {}", p.name()), line),
        ];
        let text_ty = self.str_type();
        let why = self.at(K::Format(why), text_ty, line);
        let unfit = self.at(K::Unary(UnOp::Not, get(self, fine)), Type::Bool, line);
        let told = self.at(K::Assign(error, Box::new(why)), Type::Unit, line);
        let told = K::If(
            Box::new(unfit),
            crate::lower_expr::wrap(told, false),
            Block::default(),
        );
        let stmts = vec![
            Stmt::Let(held, text),
            Stmt::LetResult {
                value: read,
                error: failed,
                call,
            },
            Stmt::Let(fine, fits),
            Stmt::Let(error, self.at(K::None, err_ty, line)),
            Stmt::Expr(self.at(told, Type::Unit, line)),
        ];
        self.pending_error = Some(error);
        let value = K::If(
            get(self, fine),
            crate::lower_expr::wrap(*get(self, read), true),
            crate::lower_expr::wrap(self.zero_of(ty, line), true),
        );
        let value = Some(Box::new(self.at(value, ty, line)));
        Ok(self.at(K::Block(Block { stmts, value }), ty, line))
    }
}
