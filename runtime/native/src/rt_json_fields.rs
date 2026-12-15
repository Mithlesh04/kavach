// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fields of a record or variant read from JSON (spec 2.12): each
//! from the text, or its default from the type's template, or `none`.
//! Split from `rt_json_decode.rs`, which reads every other kind of value.

use crate::heap::{obj, release_slot, retain, slots};
use crate::rt_json_decode::{Failed, IGNORE, decode_at, stop_at};
use crate::shapes::shape;
use kavach_kir::{FieldShape, Shape, Type};
use kavach_runtime_core::json::{Tree, names as json_names, path_field};

thread_local! {
    /// Whether the JSON being read is the program's own state, a journal
    /// or what another of its processes sent, which `rt_json::encode`
    /// writes by the fields' own names (spec 2.12, *JSON names*).
    static STATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What `read` gives, reading the program's own state.
pub(crate) fn as_state<R>(read: impl FnOnce() -> R) -> R {
    let before = STATE.replace(true);
    let out = read();
    STATE.set(before);
    out
}

/// The name of `f` in the JSON being read.
fn key(f: &FieldShape, state: bool) -> &str {
    match state {
        true => &f.name,
        false => f.json_name(),
    }
}

/// The fields' names and JSON names, for a message about a key.
fn names(fields: &[FieldShape]) -> impl Iterator<Item = (&str, Option<&str>)> {
    (fields.iter()).map(|f| (f.name.as_str(), f.json.as_deref()))
}

/// `e`, a problem of field `f`'s value at path `at`, with the field's own
/// name when the path has another (spec 2.12).
fn at_field(f: &FieldShape, at: &str, mut e: Failed) -> Failed {
    if e.0 == at {
        e.1.push_str(&json_names::own(&f.name, f.json.as_deref()));
    }
    e
}

/// The fields of a record (of type `record`, which may have a template)
/// or variant: each from `given`, or its default, or `none`.
pub(crate) fn decode_fields(
    given: &[(String, Tree)],
    fields: &[FieldShape],
    record: Type,
    path: &str,
    templates: i64,
    nodes: &[usize],
) -> Result<Vec<u64>, Failed> {
    let types: Vec<Type> = fields.iter().map(|f| f.ty).collect();
    let state = STATE.get();
    let ignore = IGNORE.with(std::cell::Cell::get);
    // A field the type doesn't have (decision 0296).
    if !ignore {
        for (k, _) in given {
            if !fields.iter().any(|f| key(f, state) == k) {
                let want = json_names::no_field(k, names(fields));
                if let Some(e) = stop_at((path_field(path, k), want)) {
                    return Err(e);
                }
            }
        }
    }
    // A `partial` record (spec 2.24): JSON Merge Patch.
    let partial = match record {
        Type::Unit => None,
        _ => match shape(record) {
            Shape::Record { name, .. } if kavach_kir::is_partial(name) => Some(name),
            _ => None,
        },
    };
    let mut built = Vec::with_capacity(fields.len());
    let mut mask = 0u64;
    for (i, f) in fields.iter().enumerate() {
        if let Some(name) = partial {
            let at = path_field(path, key(f, state));
            let node = nodes.get(i).copied().unwrap_or(0);
            let bit = 1u64.checked_shl(i as u32).unwrap_or(0);
            let slot = match given.iter().find(|(k, _)| k == key(f, state)) {
                _ if f.name == kavach_kir::GIVEN => Ok(mask),
                None => Ok(0),
                // `null` clears only a field that can be cleared.
                Some((_, t)) if !crate::rt_partial::can_clear(name, i) => {
                    mask |= bit;
                    match (t, shape(f.ty)) {
                        (Tree::Null, Shape::Optional(inner)) => {
                            decode_at(t, *inner, &at, templates, node)
                        }
                        _ => decode_at(t, f.ty, &at, templates, node),
                    }
                }
                Some((_, t)) => {
                    mask |= bit;
                    decode_at(t, f.ty, &at, templates, node)
                }
            };
            match slot.map_err(|e| stop_at(at_field(f, &at, e))) {
                Ok(s) => built.push(s),
                Err(None) => built.push(0),
                Err(Some(e)) => return Err(drop_all(built, &types, e)),
            }
            continue;
        }
        let slot = match given.iter().find(|(k, _)| k == key(f, state)) {
            Some((_, t)) => {
                let node = nodes.get(i).copied().unwrap_or(0);
                let at = path_field(path, key(f, state));
                decode_at(t, f.ty, &at, templates, node).map_err(|e| at_field(f, &at, e))
            }
            None => match template(templates, record) {
                Some((p, defaults)) if i < 64 && defaults >> i & 1 == 1 => {
                    let slot = slots(p)[i];
                    if f.ty.is_ref() {
                        retain(slot as i64);
                    }
                    Ok(slot)
                }
                _ if matches!(shape(f.ty), Shape::Optional(_)) && f.ty.is_ref() => Ok(0),
                _ => {
                    // A refused unknown key was named above.
                    let near = given.iter().filter(|_| ignore).map(|(k, _)| k.as_str());
                    let want = json_names::missing(&f.name, f.json.as_deref(), near);
                    Err((path.to_string(), want))
                }
            },
        };
        match slot.map_err(stop_at) {
            Ok(s) => built.push(s),
            Err(None) => built.push(0),
            Err(Some(e)) => return Err(drop_all(built, &types, e)),
        }
    }
    Ok(built)
}

/// The template record of type `record` and its mask of fields with
/// defaults, if generated code passed one.
pub(crate) fn template(templates: i64, record: Type) -> Option<(i64, u64)> {
    if templates == 0 || record == Type::Unit {
        return None;
    }
    slots(templates)
        .chunks(2)
        .find(|pair| pair[0] != 0 && obj(pair[0] as i64).ty() == record)
        .map(|pair| (pair[0] as i64, pair.get(1).copied().unwrap_or(0)))
}

pub(crate) fn drop_all(built: Vec<u64>, types: &[Type], e: Failed) -> Failed {
    for (slot, t) in built.into_iter().zip(types) {
        release_slot(slot as i64, *t);
    }
    e
}
