// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values as JSON (spec 2.12, decision 0132): every value has a form.
//! `json.of` and `json.stringify` hide `secret` fields and may write big
//! numbers as text; the agent journal and other processes keep values
//! whole, as state (8.5, 9.8).

use crate::enums::{Unions, carried, carried_tree};
use crate::value::{Field, Value};
use kavach_runtime_core::json::{self, Tree};
use kavach_runtime_core::walks;
use std::cell::Cell;

/// How a value is written.
#[derive(Clone, Copy, Default)]
pub(crate) struct Encode<'u> {
    /// The program's unions, for the values variants carry (spec 2.6).
    pub(crate) unions: Option<&'u Unions<'u>>,
    /// A `secret` field as `"<secret>"`, as `print` shows it.
    pub(crate) hide_secrets: bool,
    /// `BigInt` and `Decimal` as text, for readers that round numbers
    /// past 2^53.
    pub(crate) big_as_text: bool,
    /// Fields by their names in JSON (`json/names.rs`), not their own.
    pub(crate) json_names: bool,
    /// `null` for what has no JSON meaning, as native code writes it.
    pub(crate) meaning_only: bool,
}

/// `v` as an argument of a call, for the journal to tell calls apart by
/// (decision 0312): the same in native code.
pub(crate) fn request_tree(v: &Value<'_>, unions: &Unions<'_>) -> Tree {
    let o = Encode {
        unions: Some(unions),
        meaning_only: true,
        ..Encode::default()
    };
    encode(v, o)
}

/// `v` written whole: secrets kept, big numbers as numbers.
pub(crate) fn json_encode(v: &Value<'_>, unions: &Unions<'_>) -> Tree {
    let o = Encode {
        unions: Some(unions),
        ..Encode::default()
    };
    encode(v, o)
}

/// `v` written whole, with fields by their names in JSON, as
/// `json.decode` reads them.
pub(crate) fn json_named(v: &Value<'_>, unions: &Unions<'_>) -> Tree {
    let o = Encode {
        unions: Some(unions),
        json_names: true,
        ..Encode::default()
    };
    encode(v, o)
}

/// The value variant `name` of `union` carries, when it carries one.
fn carried_by(o: Encode<'_>, union: usize, name: &str) -> Option<Tree> {
    carried(o.unions?, union, name).map(carried_tree)
}

/// `v` as `json.of` and `json.stringify` write it.
pub(crate) fn encode(v: &Value<'_>, o: Encode) -> Tree {
    SIZE.set(0);
    part(v, o)
}

thread_local! {
    /// How long the text of the tree being made is so far, nearly: less
    /// than that, never more.
    static SIZE: Cell<usize> = const { Cell::new(0) };
}

/// The tree of one part, `made` when the walk goes on. One nested too
/// deeply, or whose text would be too long, ends the walk: what asked for
/// the tree panics (`stack.rs`).
#[inline(always)]
fn counted(made: impl FnOnce() -> Tree) -> Tree {
    if walks::too_deep() || walks::stopped() {
        return Tree::Null;
    }
    let tree = made();
    let size = match &tree {
        Tree::Text(s) | Tree::Number(s) => s.len(),
        Tree::Object(fields) => fields.iter().map(|(k, _)| k.len() + 4).sum(),
        Tree::Array(items) => items.len(),
        _ => 1,
    };
    SIZE.set(SIZE.get() + size);
    if SIZE.get() > walks::MAX_JSON_TEXT {
        walks::stop(walks::Stopped::LongJson);
    }
    tree
}

fn part(v: &Value<'_>, o: Encode) -> Tree {
    counted(|| part_of(v, o))
}

fn part_of(v: &Value<'_>, o: Encode) -> Tree {
    let object = |fields: &[Field<'_>]| {
        Tree::Object(
            fields
                .iter()
                .map(|f| {
                    let value = if f.secret && o.hide_secrets {
                        Tree::Text("<secret>".into())
                    } else if f.shows_stream() {
                        Tree::Text("<Stream>".into())
                    } else {
                        part(&f.value, o)
                    };
                    let name = match o.json_names {
                        true => f.json_name(),
                        false => &f.name,
                    };
                    (name.to_string(), value)
                })
                .collect(),
        )
    };
    let big = |text: String| {
        if o.big_as_text {
            Tree::Text(text)
        } else {
            Tree::Number(text)
        }
    };
    // A sealed value as its value: never its key (decision 0169).
    let v = v.unsealed();
    match v {
        Value::Variant { union, .. } if crate::json::is_json(*union) => json_part(v),
        Value::Int(n, _) => i64::try_from(*n).map_or(Tree::Number(n.to_string()), Tree::Int),
        // Negative zero is `0.0`, as JavaScript writes it (2.12); JSON
        // text read in keeps its own.
        Value::Float(f) => Tree::Float(*f + 0.0),
        Value::Float32(f) => Tree::Float(f64::from(*f) + 0.0),
        // With all their digits (decision 0071).
        Value::Decimal(d) => big(d.to_string()),
        Value::BigDecimal(d) => big(d.to_string()),
        Value::BigInt(n) | Value::Wide(n, _) => big(n.to_string()),
        Value::Bool(b) => Tree::Bool(*b),
        Value::Char(c) => Tree::Text(c.to_string()),
        Value::Str(s) => Tree::Text(s.to_string()),
        // Base64 text (spec 2.12).
        Value::Bytes(b) => Tree::Text(kavach_runtime_core::base64::to_json(b)),
        Value::List(items) => Tree::Array(items.iter().map(|x| part(x, o)).collect()),
        Value::Tuple(items) => Tree::Array(items.iter().map(|x| part(x, o)).collect()),
        Value::Set(set) => Tree::Array(set.entries().map(|(k, _)| part(k, o)).collect()),
        Value::Map(map) => Tree::Object(
            map.entries()
                .map(|(k, v)| (key_text(k, o), part(v, o)))
                .collect(),
        ),
        // A `std.table` table as its rows (spec 14.34).
        Value::Record { name, fields, .. }
            if &**name == "Table"
                && fields.len() == 2
                && &*fields[0].name == "kept"
                && &*fields[1].name == "plan" =>
        {
            part(&fields[0].value, o)
        }
        // A `partial` value: the fields given or cleared (spec 2.24).
        Value::Record { name, fields, .. } if kavach_kir::is_partial(name) => {
            let kept: Vec<Field<'_>> = (fields.iter())
                .filter(|f| !f.value.left_out())
                .cloned()
                .collect();
            object(&kept)
        }
        Value::Record { name, fields, .. } => match date_numbers(name, fields) {
            Some((kind, n)) => Tree::Text(json::dates::write(kind, &n)),
            None => object(fields),
        },
        Value::Variant {
            union,
            name,
            fields,
            ..
        } if fields.is_empty() => {
            carried_by(o, *union, name).unwrap_or_else(|| Tree::Text(name.to_string()))
        }
        Value::Variant { name, fields, .. } => {
            Tree::Object(vec![(name.to_string(), object(fields))])
        }
        Value::None | Value::Unit => Tree::Null,
        // An inline union's value as it is (spec 2.6).
        Value::Member(_, x) => part(x, o),
        Value::Shared(_) | Value::Weak(_) if o.meaning_only => Tree::Null,
        Value::Shared(inner) => part(&inner.borrow(), o),
        Value::Weak(w) => w
            .upgrade()
            .map_or(Tree::Null, |inner| part(&inner.borrow(), o)),
        // No JSON meaning: the printed form, one way only (decision 0132).
        Value::Closure(_) | Value::Task(_) | Value::Channel(..) if o.meaning_only => Tree::Null,
        other => Tree::Text(other.display()),
    }
}

/// A dict key as JSON text (decision 0132): text as itself, numbers,
/// `Bool`, `Char` and a variant without fields as they print (or as its
/// value, when it carries one), any other key as its own compact JSON.
pub(crate) fn key_text(k: &Value<'_>, o: Encode) -> String {
    let k = k.unsealed();
    match k {
        Value::Str(s) => s.to_string(),
        Value::Variant {
            union,
            name,
            fields,
            ..
        } if fields.is_empty() && !crate::json::is_json(*union) => {
            match carried_by(o, *union, name) {
                Some(Tree::Text(t)) => t,
                Some(Tree::Int(n)) => n.to_string(),
                Some(Tree::Number(n)) => n,
                _ => name.to_string(),
            }
        }
        Value::Int(..)
        | Value::Float(_)
        | Value::Float32(_)
        | Value::Decimal(_)
        | Value::BigDecimal(_)
        | Value::BigInt(_)
        | Value::Wide(..)
        | Value::Bool(_)
        | Value::Char(_) => k.display(),
        _ => json::write(&part(k, o), 0),
    }
}

/// A record JSON holds as text (spec 2.12): a `Date`, `Time`, `DateTime`,
/// `Period`, `IpAddress`, `Cidr` or `Uuid`: which, and its numbers in
/// order, for its text.
fn date_numbers(name: &str, fields: &[Field<'_>]) -> Option<(json::dates::Kind, Vec<i64>)> {
    let kind = json::dates::Kind::of(name, fields.iter().map(|f| &*f.name))?;
    let mut n = Vec::new();
    numbers(fields, &mut n)?;
    Some((kind, n))
}

/// The whole numbers of `fields`, and of the records in them (a
/// `DateTime`'s `Date`, a `Cidr`'s address, a `Period`'s `Duration`), in
/// order.
fn numbers(fields: &[Field<'_>], n: &mut Vec<i64>) -> Option<()> {
    for f in fields {
        match &f.value {
            Value::Int(v, _) => n.push(i64::try_from(*v).ok()?),
            Value::Record { fields, .. } => numbers(fields, n)?,
            _ => return None,
        }
    }
    Some(())
}

/// A `Json` value as a tree for the writer.
pub(crate) fn json_tree(v: &Value<'_>) -> Tree {
    SIZE.set(0);
    json_part(v)
}

fn json_part(v: &Value<'_>) -> Tree {
    counted(|| json_part_of(v))
}

fn json_part_of(v: &Value<'_>) -> Tree {
    let Value::Variant { name, fields, .. } = v else {
        return Tree::Null;
    };
    let field = fields.first().map(|f| &f.value);
    match (&**name, field) {
        ("Boolean", Some(Value::Bool(b))) => Tree::Bool(*b),
        // Digits that aren't a JSON number are written `null`, as `NaN` is.
        ("Number", Some(Value::Str(s))) if json::is_number(s) => Tree::Number(s.to_string()),
        ("Text", Some(Value::Str(s))) => Tree::Text(s.to_string()),
        ("Array", Some(Value::List(items))) => Tree::Array(items.iter().map(json_part).collect()),
        ("Object", Some(Value::Map(map))) => Tree::Object(
            map.entries()
                .map(|(k, v)| {
                    let key = match k {
                        Value::Str(s) => s.to_string(),
                        _ => String::new(),
                    };
                    (key, json_part(v))
                })
                .collect(),
        ),
        _ => Tree::Null,
    }
}
