// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering a name: a local or constant, a function as a value, a
//! variant, a number parameter (spec 2.9), a field inside an `invariant`,
//! or a word of an agent's `limit` rule (`count`, `held`, `tokens`,
//! `cost`). Split from `lower_expr.rs`.

use crate::lower::{Lowered, Lowerer, Owner};
use kavach_ast as ast;
use kavach_kir::ir::{self, ExprKind as K, Type};
use kavach_resolver::DefKind;

impl<'a> Lowerer<'a> {
    pub(crate) fn name(&mut self, id: &'a ast::Ident, ty: Type, line: u32) -> Lowered<ir::Expr> {
        let def = self.c.resolution.uses.get(&id.span.start).copied();
        // A number parameter (spec 2.9).
        if let Some(n) = def.and_then(|d| self.number_param(d, line)) {
            return Ok(n);
        }
        // A C variable's address (spec 10.7).
        if let Some(&f) = def.and_then(|d| self.c_variables.get(&d)) {
            return Ok(self.c_variable(f, line));
        }
        match def.map(|d| self.c.resolution.defs[d].kind) {
            Some(DefKind::Variant { .. }) => {
                self.variant_value(ty, &id.name, Vec::new(), line, id.span)
            }
            Some(DefKind::Fn) => match self.c.resolution.uses.get(&id.span.start) {
                Some(d) if self.fn_ids.contains_key(d) => {
                    let fid = self.fn_ids[d];
                    self.function_value(fid, ty, id.span)
                }
                Some(&d) if self.generic_fns.contains_key(&d) => {
                    self.generic_fn_value(d, ty, id.span)
                }
                _ => Err(self.unsupported("generic functions as values", id.span)),
            },
            Some(DefKind::Builtin) if id.name == "count" => self
                .rule_count(line)
                .ok_or_else(|| self.unsupported("`count` outside a `limit` rule", id.span)),
            Some(DefKind::Builtin) if id.name == "held" => self
                .rule_held(line)
                .ok_or_else(|| self.unsupported("`held` outside a `limit` rule", id.span)),
            Some(DefKind::Builtin) if id.name == "tokens" => self
                .rule_tokens(line)
                .ok_or_else(|| self.unsupported("`tokens` outside a `limit` rule", id.span)),
            Some(DefKind::Builtin) if id.name == "cost" => self
                .rule_cost(ty, line)
                .ok_or_else(|| self.unsupported("`cost` outside a `limit` rule", id.span)),
            Some(DefKind::Field) => {
                // A field name inside an `invariant` reads the record being checked.
                let (local, record_ty) = self
                    .invariant_of
                    .ok_or_else(|| self.unsupported("this field", id.span))?;
                let (index, _) = self.field_index(record_ty, &id.name, id.span)?;
                let record = self.local_expr(local, line);
                Ok(ir::Expr {
                    kind: K::GetField(Box::new(record), index),
                    ty,
                    line,
                })
            }
            None if self.c.resolution.ambiguous.contains_key(&id.span.start) => {
                self.variant_value(ty, &id.name, Vec::new(), line, id.span)
            }
            _ => self.local_or_const(id, ty, line),
        }
    }
    /// `Money.double` used as a value: a function of a type that takes no
    /// `self` (spec 3.4). `None` for any other field.
    pub(crate) fn type_function(
        &mut self,
        base: &ast::Expr,
        name: &ast::Ident,
        ty: Type,
    ) -> Lowered<Option<ir::Expr>> {
        let ast::ExprKind::Name(id) = &base.kind else {
            return Ok(None);
        };
        let Some(&def) = self.c.resolution.uses.get(&id.span.start) else {
            return Ok(None);
        };
        if self.c.resolution.defs[def].kind != DefKind::Type {
            return Ok(None);
        }
        let value = if let Some(&fid) = (self.method_ids).get(&(Owner::Adt(def), name.name.clone()))
        {
            self.function_value(fid, ty, name.span)?
        } else if let Some(&f) = self.generic_methods.get(&(def, name.name.clone())) {
            self.generic_value(def, f, Some(Owner::Adt(def)), ty, name.span)?
        } else {
            return Ok(None);
        };
        Ok(Some(value))
    }
}
