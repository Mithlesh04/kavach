// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fields of records and variants. A value that holds others of its
//! own type holds them through a field, so a walk over a value that a
//! program built millions of levels deep is stopped here (spec 3.8,
//! `kavach_runtime_core::walks`): copying and comparing one ends in a
//! panic, and letting go of one takes its parts one after another.

use crate::value::Value;
use kavach_runtime_core::walks;
use std::rc::Rc;

#[derive(Debug)]
pub struct Field<'a> {
    pub name: Rc<str>,
    pub value: Value<'a>,
    pub secret: bool,
    /// Its name in JSON when that isn't `name` (`json/names.rs`).
    pub json: Option<Rc<str>>,
}

impl<'a> Field<'a> {
    /// The field's value, taken out.
    pub fn into_value(mut self) -> Value<'a> {
        std::mem::replace(&mut self.value, Value::Unit)
    }
}

impl Clone for Field<'_> {
    fn clone(&self) -> Self {
        Field {
            name: Rc::clone(&self.name),
            value: match walks::too_deep() {
                true => Value::Unit,
                false => self.value.clone(),
            },
            secret: self.secret,
            json: self.json.clone(),
        }
    }
}

impl Drop for Field<'_> {
    fn drop(&mut self) {
        if walks::past_limit() {
            drop_flat(std::mem::replace(&mut self.value, Value::Unit));
        }
    }
}

/// Lets go of `value` with no call for each level: the values it alone
/// holds wait in a list.
#[cold]
pub(crate) fn drop_flat(value: Value<'_>) {
    let mut waiting = vec![value];
    while let Some(v) = waiting.pop() {
        match v {
            Value::Record { mut fields, .. } | Value::Variant { mut fields, .. } => {
                let values = fields.iter_mut().rev();
                waiting.extend(values.map(|f| std::mem::replace(&mut f.value, Value::Unit)));
            }
            Value::Tuple(items) => waiting.extend(items.into_iter().rev()),
            Value::List(items) => {
                if let Some(items) = Rc::into_inner(items) {
                    waiting.extend(items.into_vec().into_iter().rev());
                }
            }
            Value::Map(m) | Value::Set(m) => {
                if let Some(m) = Rc::into_inner(m) {
                    waiting.extend(m.entries.into_iter().rev().flat_map(|(k, v)| [v, k]));
                }
            }
            Value::Member(_, x) => waiting.extend(Rc::into_inner(x)),
            Value::Shared(x) => waiting.extend(Rc::into_inner(x).map(|c| c.into_inner())),
            // What it captured.
            Value::Closure(c) => {
                if let Some(mut c) = Rc::into_inner(c) {
                    waiting.extend(std::mem::take(&mut c.captured).into_values());
                    waiting.extend(c.self_value.take());
                }
            }
            Value::Ok(x) | Value::Err(x) => waiting.push(*x),
            Value::Context(_, mut x) => waiting.push(std::mem::replace(&mut *x, Value::Unit)),
            // Nothing in these holds a value of any depth but through one
            // of the above.
            _ => {}
        }
    }
}

/// Whether two values' fields have the same names and equal values.
pub(crate) fn same<'a>(a: &[Field<'a>], b: &[Field<'a>]) -> bool {
    a.len() == b.len()
        && !walks::too_deep()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.name == y.name && x.value == y.value)
}
