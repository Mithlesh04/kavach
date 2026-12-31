// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names a record's fields have in JSON (spec 2.12, *JSON names*,
//! decision 0290), each on the field's value, as `secret` is: how fields
//! are made, and which name decoding reads. `rt_json_fields.rs` does the
//! same in native code.

use crate::interp::Interp;
use crate::json::problems::unknown;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::Ident;
use kavach_checker::{Made, Ty};
use kavach_runtime_core::json::names::{self as json_names, Given, Names, Unknown};
use kavach_runtime_core::json::{self, Tree, path_field};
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

/// Whether a field's written type is a `Stream<T>` or a `Stream<T>?`
/// (spec 2.22).
pub(crate) fn is_stream(t: &kavach_ast::TypeExpr) -> bool {
    if let kavach_ast::TypeKind::Optional(inner) = &t.kind {
        return is_stream(inner);
    }
    let kavach_ast::TypeKind::Named { path, args } = &t.kind else {
        return false;
    };
    args.len() == 1 && path.segments.len() == 1 && path.segments[0].name == "Stream"
}

impl<'a> Field<'a> {
    /// Field `name`, with no mark.
    pub(crate) fn plain(name: &str, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(name),
            value,
            secret: false,
            stream: false,
            json: None,
        }
    }

    /// The declared field `f`, holding `value`.
    pub(crate) fn declared(f: &kavach_ast::Field, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(f.name.name.as_str()),
            value,
            secret: f.is_secret,
            stream: is_stream(&f.ty),
            json: f.json.first().map(|j| Rc::from(j.name.as_str())),
        }
    }

    /// Field `name` of a type made from a record (spec 2.24).
    pub(crate) fn made(made: &Made, name: &str, value: Value<'a>) -> Field<'a> {
        Field {
            name: Rc::from(name),
            value,
            secret: made.is_secret(name),
            stream: false,
            json: made.json_names(name).first().map(|j| Rc::from(j.as_str())),
        }
    }

    /// The name it is written under in JSON.
    pub(crate) fn json_name(&self) -> &str {
        self.json.as_deref().unwrap_or(&self.name)
    }
}

/// The names of field `own` in the JSON being read; `json`: those it has
/// in JSON, when they aren't just its own.
pub(crate) fn names<'n, S>(own: &'n str, json: &'n [S]) -> Names<'n, S> {
    match STATE.get() {
        true => Names { own, json: &[] },
        false => Names { own, json },
    }
}

/// The names of the declared field `f` in the JSON being read.
pub(crate) fn names_of(f: &kavach_ast::Field) -> Names<'_, Ident> {
    names(&f.name.name, &f.json)
}

/// A field of the object being read.
pub(crate) enum Read<'t> {
    /// The path of its value, its name in the data, and the value.
    Found(String, &'t str, &'t Tree),
    Missing,
    /// Missing in a way whose problem is noted.
    Noted,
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

    /// A problem for each key of the object `given`, at `path`, that none
    /// of `fields`, those of the type being read, has in JSON, when such
    /// keys are refused (decision 0296).
    pub(crate) fn unknown_fields<'n, S: AsRef<str> + 'n, F>(
        &self,
        given: &[(String, Tree)],
        fields: impl Fn() -> F,
        path: &str,
    ) -> Result<(), Flow<'a>>
    where
        F: Iterator<Item = Names<'n, S>>,
    {
        if unknown() == Unknown::Refuse {
            for (k, _) in given {
                if !fields().any(|f| f.has(k)) {
                    let want = json_names::no_field(k, fields());
                    self.problem(&path_field(path, k), &want)?;
                }
            }
        }
        Ok(())
    }

    /// The field named `this` of the object `given`, at `path`, of a type
    /// with `fields`; `optional`: it may be missing.
    pub(crate) fn field_in<'t, 'n, S: AsRef<str> + 'n>(
        &self,
        this: &Names<'n, S>,
        given: &'t [(String, Tree)],
        fields: impl Iterator<Item = Names<'n, S>>,
        path: &str,
        optional: bool,
    ) -> Result<Read<'t>, Flow<'a>> {
        match this.given(given, fields) {
            Given::Found(key, t, second) => {
                json_names::note_read_by(path, this.first(), key);
                if let Some((at, want)) = second {
                    self.no_field_at(&path_field(path, at), &want)?;
                }
                Ok(Read::Found(path_field(path, key), key, t))
            }
            Given::Mistaken if unknown() != Unknown::Ignore => {
                json_names::met_mistake(true);
                if unknown() == Unknown::Refuse {
                    return Ok(Read::Missing);
                }
                json_names::set_mistakes(json_names::mistakes() + 1);
                self.no_field_at(path, &this.mistake(optional))?;
                Ok(Read::Noted)
            }
            _ => Ok(Read::Missing),
        }
    }

    /// The problem of the field named `this`, missing from the object
    /// `given` at `path`, pointing at the key that is nearly its name when
    /// unknown keys were skipped (else they were named).
    pub(crate) fn missing_in<S: AsRef<str>>(
        &self,
        this: &Names<'_, S>,
        given: &[(String, Tree)],
        path: &str,
    ) -> Eval<'a> {
        let near = given.iter().filter(|_| unknown() != Unknown::Refuse);
        self.no_field_at(path, &this.missing(near.map(|(k, _)| k.as_str())))
    }

    /// The value `t` of the field at `at`, of type `ty`, whose own name
    /// for a message is `own`. What JSON shows for a `secret` is no value
    /// of one (spec 2.12).
    pub(crate) fn field_value(
        &mut self,
        at: &str,
        own: String,
        secret: bool,
        (t, ty): (&Tree, &Ty),
    ) -> Eval<'a> {
        let hidden = secret && !STATE.get() && json::is_hidden(t);
        self.as_field(at, own, |i| match hidden {
            true => i.problem(at, json::expected::SECRET),
            false => i.decode(t, ty, at),
        })
    }

    /// What `read` gives, reading the field at `path`; `own`: its own
    /// name for a message, empty when the data has that.
    fn as_field<R>(&mut self, path: &str, own: String, read: impl FnOnce(&mut Self) -> R) -> R {
        if own.is_empty() {
            return read(self);
        }
        let before = FIELD.replace(Some((path.to_string(), own)));
        let out = read(self);
        FIELD.set(before);
        out
    }
}
