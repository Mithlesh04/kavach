// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What an `inout` argument's place keeps while the call holds its value
//! (spec 3.9). A `Drop` value the call replaces drops after the call, in
//! the caller (6.1), so a record that holds one leaves a shell: only the
//! fields that may hold a `Drop` value. The others have one holder, the
//! call, and change in place there.

use crate::fields::{Field, Fields};
use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{Expr, ExprKind};
use kavach_checker::Ty;
use kavach_resolver::DefId;
use std::rc::Rc;

/// What a shell does with a field.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Part {
    /// It can't hold a `Drop` value: only the call has it.
    Lent,
    /// A record that may hold one: a shell of its own.
    Record,
    Kept,
}

impl<'a> Interp<'a> {
    /// What `place` keeps while a call holds `value`, what was there: none
    /// when the place keeps all of it, so the call changes a copy.
    pub(crate) fn left_behind(&mut self, place: &'a Expr, value: &Value<'a>) -> Option<Value<'a>> {
        if self.drop_types.is_empty() {
            return Some(Value::Unit);
        }
        if self.in_drop_value(place) {
            return None;
        }
        let ty = self.type_at(&place.type_key())?;
        match self.may_hold_drop(ty) {
            true => self.shell(value),
            false => Some(Value::Unit),
        }
    }

    /// Whether `place` is a part of a `Drop` value, whose `drop` would see
    /// it empty when the call panics.
    fn in_drop_value(&self, mut place: &'a Expr) -> bool {
        while let ExprKind::Field { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Index { base, .. } = &place.kind
        {
            place = base;
            match self.type_at(&place.type_key()) {
                Some(Ty::Adt(def, _)) if self.drop_types.contains(def) => return true,
                Some(_) => {}
                None => return true,
            }
        }
        false
    }

    /// The shell of `value`: none when it isn't a plain record, or has no
    /// field to lend.
    fn shell(&mut self, value: &Value<'a>) -> Option<Value<'a>> {
        let Value::Record { def, name, fields } = value else {
            return None;
        };
        if fields.life.is_some() {
            return None;
        }
        let parts = self.shell_parts(*def, &fields.list);
        let mut lends = false;
        let mut list = Vec::with_capacity(fields.list.len());
        for (f, part) in fields.list.iter().zip(parts.iter()) {
            let left = match part {
                Part::Lent => Some(Value::Unit),
                Part::Record => self.shell(&f.value),
                Part::Kept => None,
            };
            lends |= left.is_some();
            list.push(Field {
                name: Rc::clone(&f.name),
                value: left.unwrap_or_else(|| f.value.clone()),
                secret: f.secret,
                stream: f.stream,
                json: f.json.clone(),
            });
        }
        lends.then(|| Value::Record {
            def: *def,
            name: Rc::clone(name),
            fields: Rc::new(Fields {
                list,
                args: fields.args.clone(),
                life: None,
            }),
        })
    }

    /// What a shell of record type `def` does with each of `fields`.
    fn shell_parts(&mut self, def: DefId, fields: &[Field<'a>]) -> Rc<[Part]> {
        if let Some(parts) = self.shells.get(&def)
            && parts.len() == fields.len()
        {
            return Rc::clone(parts);
        }
        let holders = &self.c.drop_holders;
        let part = |f: &Field<'a>| match self.c.field_types.get(&(def, f.name.to_string())) {
            Some(t) if !holders.may_hold(t, &|_| true) => Part::Lent,
            Some(Ty::Adt(..)) => Part::Record,
            _ => Part::Kept,
        };
        let parts: Rc<[Part]> = fields.iter().map(part).collect();
        self.shells.insert(def, Rc::clone(&parts));
        parts
    }
}
