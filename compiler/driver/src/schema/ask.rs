// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The JSON Schema `ask<T>` sends the model (spec 8.4). Structured
//! outputs need an object at the top, with every object closed
//! (`additionalProperties: false`), so a `T` that is not a record is
//! wrapped as `{"value": …}`, a dict travels as a list of `{"key",
//! "value"}` records and a tuple as a record whose fields are named by
//! position. With the schema comes the answer's wire shape: where the
//! answer must be turned back into JSON as `json.decode` reads it
//! (`kavach_runtime_net::ai`). The interpreter and native code both send
//! this schema.

use super::{Schemas, TypeBody, closed, text};
use crate::Compiled;
use kavach_checker::Ty;
use kavach_runtime_core::json::{self, Tree};

/// The key that marks a dict's or a tuple's schema while it is built;
/// never sent.
pub(super) const WIRE: &str = "$wire";

/// The message for a `T` with no schema.
pub const NO_SCHEMA: &str = "`ask` can't answer with this type yet: sets, functions and `BigInt` have no schema, and models write `Bytes`' base64 badly";

impl Compiled {
    /// What the model answers to the `ask` from `start` to `end`, which
    /// gives a `t`: for `ai.ask_full<T>`, an `Asked<T>`, a `T`.
    pub fn answer_type(&self, t: &Ty, start: u32, end: u32) -> Ty {
        match (self.full_asks.contains(&(start, end)), t) {
            (true, Ty::Adt(_, args)) => args.first().cloned().unwrap_or(Ty::Error),
            _ => t.clone(),
        }
    }
}

/// What an answer of type `t` is, as text: its schema.
pub fn answer_text(c: &Compiled, t: &Ty) -> String {
    ask_schema(c, t).map_or(String::new(), |(s, ..)| json::write(&s, 0))
}

/// An `ask` for a `t` as the journal tells it from others (decision 0312).
pub fn ask_request(c: &Compiled, t: &Ty, prompt: &str) -> Tree {
    let texts = [prompt.to_string(), answer_text(c, t)];
    Tree::Array(texts.into_iter().map(Tree::Text).collect())
}

/// The schema for answers of type `t`, whether the answer is wrapped in
/// `{"value": …}`, and its wire shape (`wire_shape`); `None` for a type a
/// schema can't express (a set, a function).
pub fn ask_schema(c: &Compiled, t: &Ty) -> Option<(Tree, bool, Tree)> {
    let s = Schemas {
        ask: true,
        ..Schemas::new(c)
    };
    let marked = s.schema(t)?;
    // A model writes base64 badly, so `Bytes` stay out of `ask`.
    if kavach_runtime_core::json::write(&marked, 0).contains("\"contentEncoding\"") {
        return None;
    }
    let shape = wire_shape(&marked);
    let inner = unmarked(&marked);
    if let Ty::Adt(def, _) = t
        && matches!(s.decl(*def), Some(d) if matches!(&d.body, TypeBody::Record(r) if !r.distinct))
    {
        return Some((inner, false, shape));
    }
    Some((
        closed(vec![("value".into(), inner)], vec![text("value")]),
        true,
        shape,
    ))
}

/// Where an answer of the marked schema `t` differs from its JSON:
/// `{"dict": [key, value]}`, `{"tuple": [item, …]}`, `{"list": item}` or
/// `{"fields": {name: shape}}`, each part a shape of its own; `null` where
/// nothing differs. A union's variants are fields by their names.
fn wire_shape(t: &Tree) -> Tree {
    let get = |key: &str| field(t, key);
    // The shapes of an object schema's properties, in order.
    let shapes = |t: Option<&Tree>| match t.and_then(|t| field(t, "properties")) {
        Some(Tree::Object(ps)) => ps.iter().map(|(_, v)| wire_shape(v)).collect(),
        _ => Vec::new(),
    };
    let one = |kind: &str, shape: Tree| Tree::Object(vec![(kind.into(), shape)]);
    match get(WIRE) {
        Some(Tree::Text(k)) if k == "dict" => {
            return one("dict", Tree::Array(shapes(get("items"))));
        }
        Some(Tree::Text(k)) if k == "tuple" => {
            return one("tuple", Tree::Array(shapes(Some(t))));
        }
        _ => {}
    }
    if let Some(item) = get("items") {
        return match wire_shape(item) {
            Tree::Null => Tree::Null,
            s => one("list", s),
        };
    }
    let mut fields = Vec::new();
    if let Some(Tree::Object(ps)) = get("properties") {
        for (name, p) in ps {
            match wire_shape(p) {
                Tree::Null => {}
                s => fields.push((name.clone(), s)),
            }
        }
    }
    // An optional's one shape, or the variants of a union, as fields.
    if let Some(Tree::Array(options)) = get("anyOf") {
        for s in options.iter().map(wire_shape) {
            match s {
                Tree::Object(mut fs) if fs.len() == 1 && fs[0].0 == "fields" => {
                    if let (_, Tree::Object(more)) = fs.remove(0) {
                        fields.extend(more);
                    }
                }
                Tree::Null => {}
                other => return other,
            }
        }
    }
    match fields.is_empty() {
        true => Tree::Null,
        false => one("fields", Tree::Object(fields)),
    }
}

/// Field `name` of `t`, if `t` is an object with it.
fn field<'t>(t: &'t Tree, name: &str) -> Option<&'t Tree> {
    match t {
        Tree::Object(fs) => fs.iter().find(|(k, _)| k == name).map(|(_, v)| v),
        _ => None,
    }
}

/// `t` without the `WIRE` marks.
fn unmarked(t: &Tree) -> Tree {
    match t {
        Tree::Object(fs) => Tree::Object(
            (fs.iter())
                .filter(|(k, _)| k != WIRE)
                .map(|(k, v)| (k.clone(), unmarked(v)))
                .collect(),
        ),
        Tree::Array(xs) => Tree::Array(xs.iter().map(unmarked).collect()),
        other => other.clone(),
    }
}
