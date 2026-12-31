// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values of types made from other types (spec 2.24): `u.without(a)` and
//! `u.only(a)` keep some of a record's fields, and a literal of such a
//! type gets the default values of the fields it leaves out.

use crate::interp::Interp;
use crate::json::names::{Read, names};
use crate::partial_values::{left_out, record_name};
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::*;
use kavach_checker::{Made, Ty};
use kavach_runtime_core::json::Tree;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `x.freeze(key: k)` and `f.unfreeze(key: k)` (`frozen.rs`), or
    /// `u.without(a)` and `u.only(a)`, when `e` is one of them.
    pub(crate) fn sealed_or_made(
        &mut self,
        e: &'a Expr,
        callee: &'a Expr,
        args: &'a [Arg],
    ) -> Option<Eval<'a>> {
        if let Some(sealed) = self.sealed_call(e, callee, args) {
            return Some(sealed);
        }
        if let Some(has) = self.has_call(e, callee, args) {
            return Some(has);
        }
        if !self.c.made.calls.contains(&(e.span.start, e.span.end)) {
            return None;
        }
        let ExprKind::Field { base, .. } = &callee.kind else {
            return None;
        };
        Some(self.made_call(base, e.span))
    }

    /// `u.without(a)` or `u.only(a)`: a new anonymous record of the fields
    /// the call's type keeps, each a copy, `secret` ones still secret.
    fn made_call(&mut self, base: &'a Expr, span: Span) -> Eval<'a> {
        let value = self.eval(base)?;
        let Some(Ty::Anon(kept, made)) = self.type_at(&(span.start, span.end)) else {
            return Err(self.panic("this record's type isn't known here".to_string(), span));
        };
        let fields = match value {
            Value::Record { fields, .. } => fields.into_list(),
            other => {
                let message = format!("{} is not a record", other.display());
                return Err(self.panic(message, span));
            }
        };
        let mut out: Vec<Field<'a>> = (fields.into_iter())
            .filter(|f| kept.iter().any(|(n, _)| **n == *f.name))
            .collect();
        self.c.made.sort_fields(&mut out, |f| &f.name);
        Ok(Value::record(
            usize::MAX,
            record_name(made),
            out,
            None,
            None,
        ))
    }

    /// The fields of an anonymous record literal at `span`, when its type
    /// was made from a record: each kept `secret` field marked so, and each
    /// field left out given its default value (spec 2.24), or, in a
    /// `partial` value, marked left out. The record's name.
    pub(crate) fn made_literal(
        &mut self,
        fields: &mut Vec<Field<'a>>,
        span: Span,
    ) -> Result<Rc<str>, Flow<'a>> {
        let Some(Ty::Anon(all, made)) = self.type_at(&(span.start, span.end)) else {
            return Ok(Rc::from(""));
        };
        if made.0.is_none() {
            return Ok(Rc::from(""));
        }
        let made = made.clone();
        for f in fields.iter_mut() {
            *f = Field::made(&made, &f.name, std::mem::replace(&mut f.value, Value::Unit));
        }
        for (name, _) in all {
            if fields.iter().any(|f| *f.name == **name) {
                continue;
            }
            match made.is_partial() {
                true => fields.push(left_out(name, &made)),
                false => self.made_default(fields, &made, name)?,
            }
        }
        Ok(record_name(&made))
    }

    /// Adds field `name` with its default value from the record `made`
    /// was made from, or `none` for a field written `note?: String` in
    /// an anonymous record type (spec 2.14).
    fn made_default(
        &mut self,
        fields: &mut Vec<Field<'a>>,
        made: &Made,
        name: &str,
    ) -> Result<(), Flow<'a>> {
        let record = made.0.as_ref().and_then(|m| m.record);
        let decl = record.and_then(|d| self.records.get(&d).copied());
        let declared: &'a [kavach_ast::Field] = match decl.map(|d| &d.body) {
            Some(TypeBody::Record(r)) => &r.fields,
            _ => &[],
        };
        let found = declared.iter().find(|f| f.name.name == name);
        let value = match found.and_then(|f| f.default.as_ref()) {
            Some(default) => self.eval(default)?,
            None => Value::None,
        };
        fields.push(Field::made(made, name, value));
        Ok(())
    }

    /// A JSON object read as `fs`, the fields of a type made from a record
    /// (spec 2.24): a field the type doesn't have is skipped, or refused
    /// (decision 0296), so a field left out can't be smuggled in.
    pub(crate) fn decode_anon(
        &mut self,
        given: &[(String, Tree)],
        fs: &[(String, Ty)],
        made: &Made,
        path: &str,
    ) -> Eval<'a> {
        let all = || fs.iter().map(|(n, _)| names(n, made.json_names(n)));
        self.unknown_fields(given, all, path)?;
        let mut fields = Vec::new();
        for (name, ty) in fs {
            let this = names(name, made.json_names(name));
            let optional = made.is_partial() || made.has_default(name);
            let optional = optional || matches!(ty, Ty::Optional(_));
            let value = match self.field_in(&this, given, all(), path, optional)? {
                Read::Found(at, key, t) => {
                    let ty = match ty {
                        // `partial` (2.24): `null` clears a field that can
                        // be cleared.
                        Ty::Optional(inner) if made.is_partial() && !made.can_clear(name) => inner,
                        _ => ty,
                    };
                    self.field_value(&at, this.own_after(key), made.is_secret(name), (t, ty))?
                }
                Read::Noted => Value::Unit,
                Read::Missing if made.is_partial() => Value::Unit,
                Read::Missing if made.has_default(name) => {
                    let mut one = Vec::new();
                    self.made_default(&mut one, made, name)?;
                    one.pop().map_or(Value::None, Field::into_value)
                }
                Read::Missing if matches!(ty, Ty::Optional(_)) => Value::None,
                Read::Missing => self.missing_in(&this, given, path)?,
            };
            fields.push(Field::made(made, name, value));
        }
        self.c.made.sort_fields(&mut fields, |f| &f.name);
        Ok(Value::record(
            usize::MAX,
            record_name(made),
            fields,
            None,
            None,
        ))
    }

    /// JSON read as `DbError without NotFound` (spec 2.24): read as the
    /// union, and a variant left out is a problem at `path`.
    pub(crate) fn decode_variants(
        &mut self,
        t: &Tree,
        base: &Ty,
        kept: &[String],
        made: &Made,
        path: &str,
    ) -> Eval<'a> {
        let value = self.decode(t, base, path)?;
        match &value {
            Value::Variant { name, .. } if !kept.iter().any(|k| **k == **name) => {
                let written = made.written().unwrap_or_default();
                self.problem(path, &format!("a variant of `{written}`"))
            }
            _ => Ok(value),
        }
    }

    /// The type `json.decode<T>` call `e` reads, `ty` as the checker gave
    /// it, but with `T` keeping its forms of declared unions, as
    /// `DbError without NotFound`, whose left-out variants decoding
    /// refuses (spec 2.24), and its limits (`[Int]<max: 2>`, spec 2.12).
    pub(crate) fn decoded_as(&self, e: &Expr, ty: Option<Ty>) -> Option<Ty> {
        match (self.c.made.decoded.get(&(e.span.start, e.span.end)), ty) {
            (Some(read), Some(Ty::Result(ok, err))) => {
                // Inside a generic function, `T` is the running call's.
                let read = self.concrete(read);
                let read = match *ok {
                    // `json.items<T>`: each item is read as a `T`.
                    Ty::Builtin("Stream", _) => Ty::Builtin("Stream", vec![read]),
                    _ => read,
                };
                Some(Ty::Result(Box::new(read), err))
            }
            (_, ty) => ty,
        }
    }
}
