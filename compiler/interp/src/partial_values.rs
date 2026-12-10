// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values of `partial` types (spec 2.24): records named
//! `kavach_kir::PARTIAL` holding every field, a field left out holding
//! `()`. A field given a value holds it, and a cleared one `none`.
//! `changes.has(nick)` and `u with changes` read which were given.

use crate::interp::Interp;
use crate::value::{Eval, Field, Value};
use kavach_ast::*;
use kavach_checker::Made;
use std::rc::Rc;

/// The name of a record value of a type marked `made`: a `partial`
/// one's, or none.
pub(crate) fn record_name(made: &Made) -> Rc<str> {
    match made.is_partial() {
        true => Rc::from(kavach_kir::PARTIAL),
        false => Rc::from(""),
    }
}

/// Field `name` of a `partial` value of type `made`, left out.
pub(crate) fn left_out<'a>(name: &str, made: &Made) -> Field<'a> {
    Field {
        name: Rc::from(name),
        value: Value::Unit,
        secret: made.is_secret(name),
    }
}

impl Value<'_> {
    /// Whether this, a field of a `partial` value, was left out: such a
    /// field holds `()`.
    pub(crate) fn left_out(&self) -> bool {
        matches!(self, Value::Unit)
    }
}

impl<'a> Interp<'a> {
    /// `()`: nothing, or where a `partial` type is wanted, its value with
    /// every field left out (spec 2.3, 2.24).
    pub(crate) fn empty_parens(&mut self, span: Span) -> Eval<'a> {
        let mut fields = Vec::new();
        let name = self.made_literal(&mut fields, span)?;
        if fields.is_empty() {
            return Ok(Value::Tuple(Vec::new()));
        }
        self.c.made.sort_fields(&mut fields, |f| &f.name);
        Ok(Value::Record {
            def: usize::MAX,
            name,
            fields,
            args: None,
            life: None,
        })
    }

    /// `changes.has(nick)`, when `e` is that call: whether the field was
    /// given a value or cleared.
    pub(crate) fn has_call(
        &mut self,
        e: &'a Expr,
        callee: &'a Expr,
        args: &'a [Arg],
    ) -> Option<Eval<'a>> {
        if !self.c.made.has.contains(&(e.span.start, e.span.end)) {
            return None;
        }
        let (ExprKind::Field { base, .. }, [arg]) = (&callee.kind, args) else {
            return None;
        };
        let ExprKind::Name(field) = &arg.value.kind else {
            return None;
        };
        Some(self.eval(base).map(|v| match v {
            Value::Record { fields, .. } => {
                Value::Bool((fields.iter()).any(|f| *f.name == *field.name && !f.value.left_out()))
            }
            _ => Value::Bool(false),
        }))
    }

    /// `x with changes`: a copy of `x` with each field `changes` gave a
    /// value or cleared, the record's invariants checked again (7.3).
    pub(crate) fn with_changes(
        &mut self,
        base: &'a Expr,
        changes: &'a Expr,
        span: Span,
    ) -> Eval<'a> {
        let mut v = self.eval(base)?;
        let given = match self.eval(changes)? {
            Value::Record { fields, .. } => fields,
            _ => Vec::new(),
        };
        if let Value::Record {
            fields: fs, life, ..
        } = &mut v
        {
            for change in given.into_iter().filter(|f| !f.value.left_out()) {
                if let Some(f) = fs.iter_mut().find(|f| f.name == change.name) {
                    f.value = change.value;
                }
            }
            // A new value, with an identity of its own (spec 6.1).
            crate::drops::renew(life, fs, true);
        }
        self.check_invariants(&v, span)?;
        Ok(v)
    }
}
