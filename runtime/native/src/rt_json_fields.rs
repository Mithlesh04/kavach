// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fields of a record or variant read from JSON (spec 2.12): each
//! from the text, or its default from the type's template, or `none`.
//! Split from `rt_json_decode.rs`, which reads every other kind of value.

use crate::heap::{obj, release_slot, retain, slots};
use crate::rt_json_decode::decode_at;
use crate::rt_json_problems::{Failed, UNKNOWN, stop_at};
use crate::shapes::shape;
use kavach_kir::{FieldShape, Shape, Type};
use kavach_runtime_core::json::names::{self as json_names, Given, Names, Unknown};
use kavach_runtime_core::json::{Tree, expected, is_hidden, path_field};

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

/// The names of `f` in JSON.
pub(crate) fn names_of(f: &FieldShape) -> Names<'_, String> {
    Names {
        own: &f.name,
        json: &f.json,
    }
}

/// The names of `f` in the JSON being read.
fn names(f: &FieldShape, state: bool) -> Names<'_, String> {
    match state {
        true => Names {
            own: &f.name,
            json: &[],
        },
        false => names_of(f),
    }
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
    let unknown = UNKNOWN.get();
    let all = || fields.iter().map(|f| names(f, state));
    // A field the type doesn't have (decision 0296).
    if unknown == Unknown::Refuse {
        for (k, _) in given {
            if !all().any(|f| f.has(k)) {
                let want = json_names::no_field(k, all());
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
    // The default of field `i`, if its type's template has one.
    let default = |i: usize| {
        let (p, defaults) = template(templates, record)?;
        (i < 64 && defaults >> i & 1 == 1).then(|| slots(p)[i])
    };
    let mut built = Vec::with_capacity(fields.len());
    let mut mask = 0u64;
    for (i, f) in fields.iter().enumerate() {
        if partial.is_some() && f.name == kavach_kir::GIVEN {
            built.push(mask);
            continue;
        }
        let optional = f.ty.is_ref() && matches!(shape(f.ty), Shape::Optional(_));
        let this = names(f, state);
        let mut problem = None;
        let mut mistaken = false;
        let found = match this.given(given, all()) {
            Given::Found(key, t, second) => {
                json_names::note_read_by(path, this.first(), key);
                problem = second.map(|(at, want)| (path_field(path, at), want));
                Some((key, t))
            }
            Given::Mistaken if unknown != Unknown::Ignore => {
                json_names::met_mistake(true);
                mistaken = unknown == Unknown::CheckNames;
                None
            }
            _ => None,
        };
        if mistaken {
            json_names::set_mistakes(json_names::mistakes() + 1);
            let may_miss = optional || partial.is_some() || default(i).is_some();
            problem = Some((path.to_string(), this.mistake(may_miss)));
        }
        if let Some(e) = problem.and_then(stop_at) {
            return Err(drop_all(built, &types, e));
        }
        let node = nodes.get(i).copied().unwrap_or(0);
        let slot = match found {
            Some((key, t)) => {
                let at = path_field(path, key);
                mask |= partial.map_or(0, |_| 1u64.checked_shl(i as u32).unwrap_or(0));
                // `null` clears only a field that can be cleared.
                let ty = match (partial, t, f.ty.is_ref().then(|| shape(f.ty))) {
                    (Some(name), Tree::Null, Some(Shape::Optional(inner)))
                        if !crate::rt_partial::can_clear(name, i) =>
                    {
                        *inner
                    }
                    _ => f.ty,
                };
                // What JSON shows for a secret is no value of one.
                let read = match f.secret && !state && is_hidden(t) {
                    true => Err((at.clone(), expected::SECRET.to_string())),
                    false => decode_at(t, ty, &at, templates, node),
                };
                // The field's own name after the problem of its value,
                // when the path has another (spec 2.12).
                read.map_err(|mut e| {
                    if e.0 == at {
                        e.1.push_str(&this.own_after(key));
                    }
                    e
                })
            }
            // Its problem is noted.
            None if mistaken || partial.is_some() => Ok(0),
            None => match default(i) {
                Some(slot) => {
                    if f.ty.is_ref() {
                        retain(slot as i64);
                    }
                    Ok(slot)
                }
                None if optional => Ok(0),
                None => {
                    // A refused unknown key was named above.
                    let near = (given.iter()).filter(|_| unknown != Unknown::Refuse);
                    let want = this.missing(near.map(|(k, _)| k.as_str()));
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
