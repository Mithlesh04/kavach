// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The check of one contract (spec 7.4): `contract failed: require amount
//! <= balance`, with the values ` (amount = 80, balance = 50)` after it
//! in the code of `kavach run --native` and of an unoptimized build.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// Adds the check of the contract `e`, a `kind`, to `out`: a panic at
    /// `line` when it is false.
    pub(crate) fn contract_check(
        &mut self,
        kind: &str,
        e: &'a ast::Expr,
        line: u32,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let mut cond = self.expr(e)?;
        let values = match self.c.contract_values {
            true => self.contract_values(e, line)?,
            false => Vec::new(),
        };
        if !values.is_empty() {
            let holds = self.new_local(Type::Bool);
            out.push(Stmt::Let(holds, cond));
            let at = |kind, ty| ir::Expr { kind, ty, line };
            let fails = K::Unary(ir::UnOp::Not, Box::new(at(K::Local(holds), Type::Bool)));
            let then = Block {
                stmts: values,
                value: None,
            };
            let test = K::If(Box::new(at(fails, Type::Bool)), then, Block::default());
            out.push(Stmt::Expr(at(test, Type::Unit)));
            cond = at(K::Local(holds), Type::Bool);
        }
        out.push(Stmt::Check {
            cond,
            message: format!("contract failed: {kind} {}", self.text(e.span)),
            line,
        });
        Ok(())
    }

    /// Notes ` (amount = 80, balance = 50)`, the values the contract `e`
    /// shows, if it shows any.
    fn contract_values(&mut self, e: &'a ast::Expr, line: u32) -> Lowered<Vec<Stmt>> {
        let string = self.str_type();
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let note = |text: ir::Expr, quote: u8| {
            let args = vec![text, at(K::Int(quote.into()), Type::I64)];
            Stmt::Expr(at(K::Rt(RtOp::ContractValues, args), Type::Unit))
        };
        let between = |text: String| note(at(K::Str(text), string), 1);
        let c = self.c;
        let mut notes = Vec::new();
        for part in c.made.values_of(e, |s| s.text(&c.src)) {
            let value = self.expr(part)?;
            let quote = match value.ty {
                t if t == string => b'"',
                Type::Char => b'\'',
                _ => 0,
            };
            let before = if notes.is_empty() { " (" } else { ", " };
            notes.push(between(format!("{before}{} = ", self.text(part.span))));
            notes.push(note(at(K::Format(vec![value]), string), quote));
        }
        if !notes.is_empty() {
            notes.push(between(")".to_string()));
        }
        Ok(notes)
    }
}
