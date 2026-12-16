// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode_texts<T>(names, texts)` and `json.encode_texts(value)` (spec
//! 2.12): a record read from one text for each field, and written as
//! them. The runtime reads each text by its field's type
//! (`runtime/native/src/rt_json_texts.rs`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn json_texts_call(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let at = |kind, ty| ir::Expr { kind, ty, line };
        if name == "encode_texts" {
            let Some(a) = args.first() else {
                return Err(self.unsupported("`json.encode_texts()`", span));
            };
            let value = self.expr(&a.value)?;
            let tuple_ty = self.tuple_type(vec![value.ty]);
            let operand = at(K::Tuple(vec![value]), tuple_ty);
            return Ok(at(K::Rt(RtOp::JsonEncodeTexts, vec![operand]), ty));
        }
        let params = ["names", "texts"];
        let mut given: Vec<Option<&'a ast::Expr>> = vec![None; 2];
        for (i, a) in args.iter().enumerate() {
            let p = match &a.name {
                Some(n) => params.iter().position(|p| *p == n.name),
                None => Some(i),
            };
            if let Some(slot) = p.and_then(|p| given.get_mut(p)) {
                *slot = Some(&a.value);
            }
        }
        let [Some(names), Some(texts)] = [given[0], given[1]] else {
            return Err(self.unsupported("`json.decode_texts` without its lists", span));
        };
        // Where numbers with their own limits are (`lower_json_wholes.rs`):
        // when there are any, in a tuple before the templates.
        let plan = self.whole_plan(span)?;
        let (names, texts) = (self.expr(names)?, self.expr(texts)?);
        let mut templates = self.templates(ty, line, span)?;
        if !plan.is_empty() {
            let words = plan.iter().map(|n| at(K::Int(*n), Type::I64)).collect();
            let words = at(K::List(words), self.list_type(Type::I64));
            let pair = self.tuple_type(vec![words.ty, templates.ty]);
            templates = at(K::Tuple(vec![words, templates]), pair);
        }
        let decoded = at(
            K::Rt(RtOp::JsonDecodeTexts, vec![names, texts, templates]),
            ty,
        );
        // The invariants are checked too, as `decode` checks them.
        let checks = self.invariant_checks(ty, line)?;
        if checks.is_empty() {
            return Ok(decoded);
        }
        Ok(at(
            K::Block(ir::Block {
                stmts: checks,
                value: Some(Box::new(decoded)),
            }),
            ty,
        ))
    }
}
