// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Provided values (spec 3.12). `provide T = value { … }` puts the value
//! on the task's scope stack with `ScopeProvide`, left however the block
//! ends, as a block given to a call is (`lower_scoped.rs`); `T.current()`
//! is `ScopeProvided`. Both name the type by the key the checker gave it.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn provide(
        &mut self,
        e: &'a ast::Expr,
        value: &'a ast::Expr,
        body: &'a ast::Block,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let key = self.provided_key(e, line);
        let value = self.expr(value)?;
        let counted = self.at(K::Int(i128::from(value.ty.is_ref())), Type::I64, line);
        let start = K::Rt(RtOp::ScopeProvide, vec![key, value, counted]);
        self.within(start, ty, line, |me, stmts| {
            let mut inner = ir::Block::default();
            me.block_into(body, ty != Type::Unit, &mut inner)?;
            if inner.value.is_some() {
                return Ok(Some(me.at(K::Block(inner), ty, line)));
            }
            stmts.push(Stmt::Expr(me.at(K::Block(inner), Type::Unit, line)));
            Ok(None)
        })
    }

    /// `T.current()`, if `e` is one.
    pub(crate) fn provided_read(
        &mut self,
        e: &'a ast::Expr,
        ty: Type,
    ) -> Option<Lowered<ir::Expr>> {
        self.c.provided.get(&(e.span.start, e.span.end))?;
        let line = self.line(e.span);
        let key = self.provided_key(e, line);
        Some(Ok(self.at(K::Rt(RtOp::ScopeProvided, vec![key]), ty, line)))
    }

    /// The key of the type `e` provides or reads.
    fn provided_key(&self, e: &ast::Expr, line: u32) -> ir::Expr {
        let key = (self.c.provided.get(&(e.span.start, e.span.end))).map_or(-1, |k| *k);
        self.at(K::Int(i128::from(key)), Type::I64, line)
    }
}
