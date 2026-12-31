// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode_texts<T>(names, texts)` and `json.encode_texts(value)` (spec
//! 2.12) in native code, as the interpreter does them
//! (`compiler/interp/src/json_texts.rs`): each text read by its field's
//! type (`kavach_runtime_core::json::text_tree`), then decoded as
//! `json.decode` decodes; and a record's fields as `print` writes them.

use crate::display::display;
use crate::heap::{obj, release, slots};
use crate::rt::{panic_with, type_of};
use crate::rt_errors::set_error;
use crate::rt_json_decode::{decode_every, unmade};
use crate::rt_json_fields::names_of;
use crate::rt_json_problems::UNKNOWN;
use crate::shapes::{items_of, new_str, shape, with_str};
use kavach_kir::{Shape, Type};
use kavach_runtime_core::json::names::Unknown;
use kavach_runtime_core::json::{TextKind, Tree, path_field, text_tree};

/// How a field of type `ty` reads its text.
fn kind_of(ty: Type) -> TextKind {
    match ty {
        Type::F64 => TextKind::Float,
        Type::F32 => TextKind::Float32,
        Type::Bool => TextKind::Bool,
        t if t.is_int() => TextKind::Whole,
        Type::Ref(_) => match shape(ty) {
            Shape::Optional(inner) => kind_of(*inner),
            Shape::Decimal => TextKind::Decimal,
            Shape::BigInt => TextKind::Whole,
            _ => TextKind::Text,
        },
        _ => TextKind::Text,
    }
}

/// The plan of the numbers with their own limits (`rt_json_wholes.rs`)
/// and the templates in `c`, which is the templates alone when the type
/// has no such number.
fn plan_of(c: i64) -> (Vec<i64>, i64) {
    if c != 0
        && let Shape::Tuple(ts) = shape(obj(c).ty())
        && matches!(shape(ts[0]), Shape::List(_))
    {
        let held = slots(c);
        let words = items_of(held[0] as i64);
        let words = words.iter().map(|n| *n as i64).collect();
        return (words, held[1] as i64);
    }
    (Vec::new(), c)
}

/// `json.decode_texts`: names `a`, texts `b` and templates `c` (`plan_of`),
/// all owned; a value of type `code`, or 0 with the error set.
pub fn decode_texts(a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    let ty = type_of(code);
    let (names, texts) = (items_of(a), items_of(b));
    if names.len() != texts.len() {
        let why = format!(
            "`json.decode_texts` was given {} names and {} texts",
            names.len(),
            texts.len()
        );
        [a, b, c].into_iter().for_each(release);
        panic_with(&why, line);
    }
    let fields = match shape(ty) {
        Shape::Record { fields, .. } => fields.clone(),
        _ => Vec::new(),
    };
    let mut object = Vec::with_capacity(names.len());
    let mut problems = Vec::new();
    for (name, text) in names.iter().zip(texts.iter()) {
        let name = with_str(*name as i64, str::to_string);
        let field = fields.iter().map(names_of).zip(&fields);
        let field = field.into_iter().find(|(n, _)| n.has(&name));
        let kind = field
            .as_ref()
            .map_or(TextKind::Text, |(_, f)| kind_of(f.ty));
        let value = match *text {
            0 => Tree::Null,
            t => with_str(t as i64, |s| text_tree(kind, s)).unwrap_or_else(|want| {
                let own = (field.as_ref()).map_or(String::new(), |(n, _)| n.own_after(&name));
                problems.push((path_field("", &name), format!("{want}{own}")));
                Tree::Null
            }),
        };
        object.push((name, value));
    }
    let result = if problems.is_empty() {
        UNKNOWN.set(Unknown::Refuse);
        let (plan, templates) = plan_of(c);
        crate::rt_json_wholes::begin(&plan);
        let decoded = decode_every(&Tree::Object(object), ty, templates);
        crate::rt_json_wholes::end();
        UNKNOWN.set(Unknown::default());
        decoded
    } else {
        Err(problems)
    };
    release(a);
    release(b);
    unmade(|| release(c));
    match result {
        Ok(slot) => slot as i64,
        Err(problems) => {
            set_error(crate::rt_json::invalid(&problems));
            0
        }
    }
}

/// Whether `t` is an optional type.
fn optional(t: Type) -> bool {
    matches!(t, Type::Ref(_)) && matches!(shape(t), Shape::Optional(_))
}

/// `json.encode_texts`: the value in tuple `a` (owned); a list of type `code`.
pub fn texts(a: i64, code: i64) -> i64 {
    let list = type_of(code);
    let text_ty = match shape(list) {
        Shape::List(item) => match shape(*item) {
            Shape::Optional(inner) => *inner,
            _ => *item,
        },
        _ => Type::Unit,
    };
    let item = match shape(obj(a).ty()) {
        Shape::Tuple(ts) => ts[0],
        _ => Type::Unit,
    };
    let mut value = slots(a)[0] as i64;
    // A sealed value's fields, never its key (decision 0169).
    let item = match kavach_kir::sealed_value(shape(item)) {
        Some(t) => {
            value = slots(value)[0] as i64;
            t
        }
        None => item,
    };
    let shown = |slot: u64, t: Type| new_str(display(slot as i64, t, true), text_ty) as u64;
    let out: Vec<u64> = match (item, shape(item)) {
        (Type::Ref(_), Shape::Record { fields, .. }) => (fields.iter().zip(slots(value)))
            .map(|(f, &slot)| match f.secret {
                true => new_str("<secret>".to_string(), text_ty) as u64,
                false if slot == 0 && optional(f.ty) => 0,
                false => shown(slot, f.ty),
            })
            .collect(),
        _ => vec![shown(value as u64, item)],
    };
    release(a);
    crate::heap::alloc_slots(list, 0, out)
}
