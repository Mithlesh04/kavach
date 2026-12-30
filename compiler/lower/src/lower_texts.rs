// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text with a limit, `String<max: n>` (spec 2.1), as the interpreter's
//! `text_limits.rs` runs it: text given to one is checked with
//! `RtOp::StrFit`, which a board build reads as where to write it
//! (`kavach_kir::by_value`); `is_full()` is `RtOp::StrIsFull`.

use crate::lower::{Lowered, Lowerer};
use crate::lower_members::plain;
use kavach_ast as ast;
use kavach_checker::TextUse;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The `n` of the `String<max: n>` the checker noted at `span` for
    /// `what`, if any.
    fn text_limit_at(&self, span: ast::Span, what: TextUse) -> Lowered<Option<i64>> {
        let texts = &self.c.numbers.texts;
        if texts.is_empty() {
            return Ok(None);
        }
        match texts.get(&(span.start, span.end)) {
            Some((u, n)) if *u == what => match self.number_of(n) {
                Some(n) => Ok(Some(n)),
                None => Err(self.unsupported("this limit of text", span)),
            },
            _ => Ok(None),
        }
    }

    /// `value`, made at `span`, checked against the `String<max: n>` it
    /// is given to, if any.
    pub(crate) fn fit_text(&mut self, value: ir::Expr, span: ast::Span) -> Lowered<ir::Expr> {
        match self.text_limit_at(span, TextUse::Fit)? {
            Some(n) => Ok(self.optional_fit(value, n)),
            None => Ok(value),
        }
    }

    /// The text the call `String<max: n>(x)` at `span` made, checked.
    pub(crate) fn made_text(&mut self, text: ir::Expr, span: ast::Span) -> Lowered<ir::Expr> {
        let (start, end) = kavach_checker::made_at(span);
        match self.text_limit_at(ast::Span { start, end }, TextUse::Made)? {
            Some(n) => Ok(self.str_fit(text, n)),
            None => Ok(text),
        }
    }

    /// `str_fit`, for the text an optional holds too: `{ let t = value;
    /// if t is some { Some(fit(t)) } else { none } }`.
    fn optional_fit(&mut self, value: ir::Expr, n: i64) -> ir::Expr {
        let (ty, line) = (value.ty, value.line);
        let Some(Shape::Optional(text)) = self.shapes.shape(ty).cloned() else {
            return self.str_fit(value, n);
        };
        if matches!(value.kind, K::None) {
            return value;
        }
        let tmp = self.new_local(ty);
        let held = |me: &Self| Box::new(me.local_expr(tmp, line));
        let inner = self.at(K::Unwrap(held(self)), text, line);
        let some = self.at(K::Some(Box::new(self.str_fit(inner, n))), ty, line);
        let has = self.at(K::IsSome(held(self)), Type::Bool, line);
        let none = self.at(K::None, ty, line);
        let pick = K::If(Box::new(has), plain(some), plain(none));
        let block = Block {
            stmts: vec![Stmt::Let(tmp, value)],
            value: Some(Box::new(self.at(pick, ty, line))),
        };
        self.at(K::Block(block), ty, line)
    }

    /// The new value of `target += part`, checked when `target` is a
    /// `String<max: n>`.
    pub(crate) fn appended_text(
        &mut self,
        value: ir::Expr,
        target: ast::Span,
    ) -> Lowered<ir::Expr> {
        match self.text_limit_at(target, TextUse::Append)? {
            Some(n) => Ok(self.str_fit(value, n)),
            None => Ok(value),
        }
    }

    /// `base.is_full()` on a `String<max: n>`, the call at `span`.
    pub(crate) fn text_is_full(
        &mut self,
        base: &'a ast::Expr,
        line: u32,
        span: ast::Span,
    ) -> Option<Lowered<ir::Expr>> {
        let n = match self.text_limit_at(span, TextUse::IsFull) {
            Ok(Some(n)) => n,
            Ok(None) => return None,
            Err(e) => return Some(Err(e)),
        };
        Some(self.expr(base).map(|text| {
            let n = self.at(K::Int(i128::from(n)), Type::I64, line);
            self.at(K::Rt(RtOp::StrIsFull, vec![text, n]), Type::Bool, line)
        }))
    }

    fn str_fit(&self, value: ir::Expr, n: i64) -> ir::Expr {
        let (ty, line) = (value.ty, value.line);
        let n = self.at(K::Int(i128::from(n)), Type::I64, line);
        self.at(K::Rt(RtOp::StrFit, vec![value, n]), ty, line)
    }
}
