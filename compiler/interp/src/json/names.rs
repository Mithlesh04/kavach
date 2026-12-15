// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names a record's fields have in JSON (spec 2.12, *JSON names*,
//! decision 0290), each on the field's value, as `secret` is: how fields
//! are made, and which name decoding reads. `rt_json_fields.rs` does the
//! same in native code.

use crate::interp::Interp;
use crate::value::{Field, Value};
use kavach_checker::Made;
use kavach_runtime_core::json::{Tree, names as json_names};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    /// Whether the JSON being read is the program's own state, a journal
    /// or what another of its processes sent, which `json_encode` writes
    /// by the fields' own names.
    static STATE: Cell<bool> = const { Cell::new(false) };
    /// While the value of a field with another name in JSON is read: its
    /// path, and its own name for a message.
    static FIELD: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

impl<'a> Field<'a> {
    /// Field `name`, with no mark.
    pub(crate) fn plain(name: &str, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(name),
            value,
            secret: false,
            json: None,
        }
    }

    /// The declared field `f`, holding `value`.
    pub(crate) fn declared(f: &kavach_ast::Field, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(f.name.name.as_str()),
            value,
            secret: f.is_secret,
            json: f.json.as_ref().map(|j| Rc::from(j.name.as_str())),
        }
    }

    /// Field `name` of a type made from a record (spec 2.24).
    pub(crate) fn made(made: &Made, name: &str, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(name),
            value,
            secret: made.is_secret(name),
            json: made.json_name(name).map(Rc::from),
        }
    }

    /// Its name in JSON.
    pub(crate) fn json_name(&self) -> &str {
        self.json.as_deref().unwrap_or(&self.name)
    }
}

/// The name of a field in the JSON being read, from its own name and its
/// JSON name when that is another.
pub(crate) fn key<'n>(name: &'n str, json: Option<&'n str>) -> &'n str {
    match STATE.get() {
        true => name,
        false => json.unwrap_or(name),
    }
}

/// The JSON name of the declared field `f`, when it isn't its own.
pub(crate) fn json_of(f: &kavach_ast::Field) -> Option<&str> {
    f.json.as_ref().map(|j| j.name.as_str())
}

/// What a missing field wants, pointing at the key of `given` that is
/// nearly its name when unknown keys were skipped (else they were named).
pub(crate) fn missing(name: &str, json: Option<&str>, given: &[(String, Tree)]) -> String {
    let ignore = crate::json_decode::ignoring_unknown();
    let near = given.iter().filter(|_| ignore).map(|(k, _)| k.as_str());
    json_names::missing(name, json, near)
}

/// The field's own name after `want`, when the value being read at `path`
/// is a field's with another name in JSON.
pub(crate) fn with_own(path: &str, want: &str) -> String {
    FIELD.with(|f| match &*f.borrow() {
        Some((at, own)) if at == path => format!("{want}{own}"),
        _ => want.to_string(),
    })
}

impl<'a> Interp<'a> {
    /// What `read` gives, reading the program's own state.
    pub(crate) fn as_state<R>(&mut self, read: impl FnOnce(&mut Self) -> R) -> R {
        let before = STATE.replace(true);
        let out = read(self);
        STATE.set(before);
        out
    }

    /// What `read` gives, reading field `name` at `path`, named `json` in
    /// JSON when that is another.
    pub(crate) fn as_field<R>(
        &mut self,
        path: &str,
        name: &str,
        json: Option<&str>,
        read: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if json.is_none() {
            return read(self);
        }
        let here = (path.to_string(), json_names::own(name, json));
        let before = FIELD.replace(Some(here));
        let out = read(self);
        FIELD.set(before);
        out
    }
}
