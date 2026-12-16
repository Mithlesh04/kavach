// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering `json.decode<T>`, `json.decode_value<T>` and `json.items<T>`
//! (spec 2.12): `T`'s values are made by the runtime, by `T`'s shape.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Stmt, Type};
use kavach_runtime_core::json::Limits;
use kavach_runtime_core::json::names::Unknown;

impl<'a> Lowerer<'a> {
    /// `json.decode<T>(text, limits…)`, `json.decode_value<T>(j)` and
    /// `json.items<T>(source, limits…)`: the runtime decodes by `T`'s
    /// shape, given the record defaults it needs as templates
    /// (`runtime/native/src/rt_json_decode.rs`). `json.items` gives a
    /// stream that decodes each item as it reaches it
    /// (`runtime/native/src/rt_json_items.rs`).
    pub(crate) fn json_decode(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let params: &[&str] = match name {
            "decode" => &["text", "max_depth", "max_bytes", "max_fields", "unknown"],
            "items" => &["source", "max_depth", "max_bytes", "max_fields", "unknown"],
            _ => &["value", "unknown"],
        };
        // What each item is decoded as: `T`, for a stream of `T`.
        let (whole, ty) = match self.shapes.shape(ty) {
            Some(Shape::Reader(item)) if name == "items" => (ty, *item),
            _ => (ty, ty),
        };
        let mut given: Vec<Option<&'a ast::Expr>> = vec![None; params.len()];
        for (i, a) in args.iter().enumerate() {
            let p = match &a.name {
                Some(n) => params.iter().position(|p| *p == n.name),
                None => Some(i),
            };
            if let Some(slot) = p.and_then(|p| given.get_mut(p)) {
                *slot = Some(&a.value);
            }
        }
        let Some(first) = given[0] else {
            return Err(self.unsupported(format!("`json.{name}()`"), span));
        };
        // Where whole numbers with their own limits are, after the
        // other numbers (`lower_json_wholes.rs`).
        let plan = self.whole_plan(span)?;
        let mut first = self.expr(first)?;
        if name == "items" {
            // The source's pieces are read as `Bytes?` (`rt_json_items.rs`).
            let bytes = self.shapes.intern(Shape::Bytes);
            self.optional_type(bytes);
            let source = self.shapes.intern(Shape::Reader(bytes));
            first = self.coerce(first, source)?;
        }
        // `unknown:` as its variant's number, `CheckNames` unless given,
        // after the limits in the numbers the runtime is given (decision
        // 0306).
        let unknown = match given.last().copied().flatten() {
            Some(e) => self.unknown_choice(e, line)?,
            None => at(K::Int(Unknown::default() as i128), Type::I64),
        };
        let list = self.list_type(Type::I64);
        let (op, limits) = if name != "decode_value" {
            let d = Limits::default();
            let mut limits = Vec::new();
            for (e, default) in given[1..4]
                .iter()
                .zip([d.max_depth, d.max_bytes, d.max_fields])
            {
                limits.push(match e {
                    Some(e) => self.expr(e)?,
                    None => at(K::Int(default as i128), Type::I64),
                });
            }
            limits.push(unknown);
            limits.extend(plan.iter().map(|n| at(K::Int(*n), Type::I64)));
            let op = if name == "items" {
                RtOp::JsonItems
            } else {
                RtOp::JsonDecode
            };
            (op, at(K::List(limits), list))
        } else {
            let mut numbers = vec![unknown];
            numbers.extend(plan.iter().map(|n| at(K::Int(*n), Type::I64)));
            (RtOp::JsonDecodeValue, at(K::List(numbers), list))
        };
        let templates = self.templates(ty, line, span)?;
        let decoded = at(K::Rt(op, vec![first, limits, templates]), whole);
        // The invariants of what it holds are checked too (spec 2.12).
        let checks = self.invariant_checks(ty, line)?;
        if checks.is_empty() {
            return Ok(decoded);
        }
        Ok(at(
            K::Block(ir::Block {
                stmts: checks,
                value: Some(Box::new(decoded)),
            }),
            whole,
        ))
    }
    /// The `JsonUnknown` `e` as its variant's number (decision 0306).
    fn unknown_choice(&mut self, e: &'a ast::Expr, line: u32) -> Lowered<ir::Expr> {
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let value = self.expr(e)?;
        let (ty, local) = (value.ty, self.new_local(value.ty));
        let number = |n: Unknown| at(K::Int(n as i128), Type::I64);
        let block = |value| ir::Block {
            stmts: Vec::new(),
            value: Some(Box::new(value)),
        };
        // `n`, or `other` when the value is another variant.
        let or = |n: Unknown, other| {
            let value = Box::new(at(K::Local(local), ty));
            let is = Box::new(at(K::HasVariant(value, n as u32), Type::Bool));
            at(K::If(is, block(number(n)), block(other)), Type::I64)
        };
        let chosen = or(
            Unknown::Refuse,
            or(Unknown::Ignore, number(Unknown::CheckNames)),
        );
        Ok(at(
            K::Block(ir::Block {
                stmts: vec![Stmt::Let(local, value)],
                value: Some(Box::new(chosen)),
            }),
            Type::I64,
        ))
    }
}
