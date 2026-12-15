// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.json` (spec 2.12) in native code: JSON text to and from `Json`
//! values, with the parser and writer the interpreter uses too
//! (`kavach_runtime_core::json`), so both read and write exactly alike.
//!
//! `Json` and `JsonError` are ordinary unions from the standard library
//! module `std.json` (`stdlib/json/json.kav`): a value is an object with
//! its variant's tag and one slot, or none for `Null`.

use crate::heap::{alloc_zeroed, items_of, obj, release, slots, slots_mut, tag_of};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use crate::shapes::{new_text, shape, with_str};
use kavach_kir::{FieldShape, RtOp, Shape, Type, VariantShape, VariantValue};
use kavach_runtime_core::json::dates::{self, Kind};
use kavach_runtime_core::json::{self, Error, Limits, Tree};

/// Whether `ty` is the built-in `Json` union (not a program's own type
/// that happens to have the same name).
pub fn is_json(ty: Type) -> bool {
    matches!(shape(ty), Shape::Union { name, variants }
        if name == "Json" && variants.first().is_some_and(|v| v.name == "Null"))
}

/// A variant without fields as JSON (spec 2.6, 2.12): the value it
/// carries, or else its name.
pub(crate) fn plain_variant(v: &VariantShape) -> Tree {
    match &v.value {
        Some(VariantValue::Int(n)) => {
            i64::try_from(*n).map_or(Tree::Number(n.to_string()), Tree::Int)
        }
        Some(VariantValue::Text(t)) => Tree::Text(t.clone()),
        None => Tree::Text(v.name.clone()),
    }
}

/// Which variant without fields of `variants` the JSON value `t` is: by
/// value when they carry values, else by name.
pub(crate) fn plain_variant_at(variants: &[VariantShape], t: &Tree) -> Option<usize> {
    let carry = variants.iter().any(|v| v.value.is_some());
    variants.iter().position(|v| {
        v.fields.is_empty()
            && match (&v.value, t) {
                (Some(VariantValue::Text(x)), Tree::Text(y)) => x == y,
                (Some(VariantValue::Int(n)), Tree::Int(m)) => *n == i128::from(*m),
                (Some(VariantValue::Int(n)), Tree::Number(d)) => d.parse::<i128>().ok() == Some(*n),
                (None, Tree::Text(y)) => !carry && v.name == *y,
                _ => false,
            }
    })
}

/// Whether a record is `std.table`'s `Table`, which JSON holds as the
/// array of its rows (spec 14.34): its fields are `kept`, the rows, and
/// `plan`, its columns.
pub(crate) fn is_table(name: &str, fields: &[FieldShape]) -> bool {
    let names: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
    name == "Table" && names == ["kept", "plan"]
}

/// `std.time`'s `Date`, `Time`, `DateTime` or `Period`, which JSON holds
/// as ISO 8601 text (spec 2.12), or `std.net`'s `IpAddress` or `Cidr`
/// (14.10) or `std.uuid`'s `Uuid` (14.36), which it holds as their text:
/// which, when `ty` is one.
pub(crate) fn date_kind(ty: Type) -> Option<Kind> {
    match shape(ty) {
        Shape::Record { name, fields, .. } => {
            Kind::of(name, fields.iter().map(|f| f.name.as_str()))
        }
        _ => None,
    }
}

/// The text of the record of type `ty` with slots `items`, when it is
/// one JSON holds as text.
pub(crate) fn date_text(ty: Type, items: &[u64]) -> Option<String> {
    fn numbers(ty: Type, items: &[u64], n: &mut Vec<i64>) {
        if let Shape::Record { fields, .. } = shape(ty) {
            for (f, s) in fields.iter().zip(items) {
                match f.ty.is_ref() {
                    true => numbers(f.ty, crate::heap::slots(*s as i64), n),
                    false => n.push(*s as i64),
                }
            }
        }
    }
    let kind = date_kind(ty)?;
    let mut n = Vec::with_capacity(7);
    numbers(ty, items, &mut n);
    Some(dates::write(kind, &n))
}

/// A record JSON holds as text, of type `ty`, holding numbers `n`.
pub(crate) fn date_value(ty: Type, kind: Kind, n: &[i64]) -> u64 {
    let Shape::Record { fields, .. } = shape(ty) else {
        return 0;
    };
    let mut at = 0;
    let mut built = Vec::with_capacity(fields.len());
    for ((_, part), f) in kind.fields().iter().zip(fields) {
        let width = part.map_or(1, Kind::width);
        let numbers = n.get(at..at + width).unwrap_or(&[]);
        built.push(match part {
            Some(k) => date_value(f.ty, *k, numbers),
            None => numbers.first().copied().unwrap_or(0) as u64,
        });
        at += width;
    }
    crate::rt_json_decode::fixed(ty, 0, &built)
}

/// `json.parse(text, limits)` (owned; `limits` is a list of the three
/// limits) gives a `Json` of type `code`, or 0 with the error set.
/// `json.of(value, big_as_text)` and `json.stringify(value, indent,
/// big_as_text)` get the value in a one-item tuple, whose type says how to
/// encode it; they give a `Json` or text of type `code` (decision 0132).
pub fn json_op(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> i64 {
    if matches!(op, RtOp::JsonOf | RtOp::JsonStringify) {
        let item = match shape(obj(a).ty()) {
            Shape::Tuple(ts) => ts[0],
            _ => Type::Unit,
        };
        // `a` is let go of even when showing a `Shared` in it panics (spec
        // 6.2).
        let held = crate::rc::Owned(a, obj(a).ty());
        // A dict of `Json` values needs no text in between.
        if op == RtOp::JsonOf
            && item.is_ref()
            && let Some(j) = crate::rt_json_of::of_map(slots(a)[0] as i64, item, type_of(code))
        {
            drop(held);
            return j;
        }
        let (indent, big) = match op {
            RtOp::JsonStringify => (usize::try_from(b).unwrap_or(0), c),
            _ => (0, b),
        };
        let o = crate::rt_json_write::Encode {
            hide_secrets: true,
            big_as_text: big != 0,
            json_names: true,
        };
        let text = crate::rt_json_write::text_of(slots(a)[0] as i64, item, indent, o);
        drop(held);
        if op == RtOp::JsonStringify {
            return crate::shapes::new_str(text, type_of(code));
        }
        let all = Limits {
            max_depth: usize::MAX,
            max_bytes: usize::MAX,
            max_fields: usize::MAX,
            comments: false,
        };
        let t = json::parse(&text, &all).unwrap_or(Tree::Null);
        return value(&t, type_of(code));
    }
    let d = Limits::default();
    let limit = |i: usize, default: usize| {
        slots(b)
            .get(i)
            .map_or(default, |n| usize::try_from(*n as i64).unwrap_or(0))
    };
    let limits = Limits {
        max_depth: limit(0, d.max_depth),
        max_bytes: limit(1, d.max_bytes),
        max_fields: limit(2, d.max_fields),
        comments: limit(3, 0) != 0,
    };
    // Onto a tape (decision 0032), with no tree in between.
    let parsed = with_str(a, |s| {
        let mut build = crate::rt_json_build::Builder::new(Some(s));
        json::parse_with(s, &limits, &mut build).map(|root| build.finish(s.into(), root))
    });
    release(a);
    release(b);
    match parsed {
        Ok((doc, root)) => crate::rt_json_tape::value(&doc, root, type_of(code)),
        Err(e) => {
            set_error(error(e));
            0
        }
    }
}

/// Variant `name` of union `ty`, and the type of its first field.
pub(crate) fn variant(ty: Type, name: &str) -> (u32, Option<Type>) {
    let Shape::Union { variants, .. } = shape(ty) else {
        return (0, None);
    };
    let tag = variants.iter().position(|v| v.name == name).unwrap_or(0);
    (tag as u32, variants[tag].fields.first().map(|f| f.ty))
}

/// A new object of union `ty`: variant `name` with these field slots.
pub fn new_variant(ty: Type, name: &str, fields: &[u64]) -> i64 {
    let p = alloc_zeroed(ty, variant(ty, name).0, fields.len());
    slots_mut(p).copy_from_slice(fields);
    p
}

/// `t` as a `Json` value of type `ty`.
pub(crate) fn value(t: &Tree, ty: Type) -> i64 {
    let field = |name: &str| variant(ty, name).1.unwrap_or(Type::I64);
    let (name, slot) = match t {
        Tree::Null => return new_variant(ty, "Null", &[]),
        Tree::Bool(b) => ("Boolean", *b as u64),
        // Every number by its digits (decision 0071).
        Tree::Int(_) | Tree::Float(_) | Tree::Number(_) => match json::digits(t) {
            Some(d) => ("Number", new_text(&d, field("Number")) as u64),
            None => return new_variant(ty, "Null", &[]),
        },
        Tree::Text(s) => ("Text", new_text(s, field("Text")) as u64),
        Tree::Array(items) => {
            let list = alloc_zeroed(field("Array"), 0, items.len());
            for (slot, item) in slots_mut(list).iter_mut().zip(items) {
                *slot = value(item, ty) as u64;
            }
            ("Array", list as u64)
        }
        Tree::Object(fields) => {
            let map_ty = field("Object");
            let key_ty = match shape(map_ty) {
                Shape::Map(k, _) => *k,
                _ => Type::I64,
            };
            let mut map = crate::rt_maps::kv_map_new(crate::rt::type_code(map_ty));
            for (k, v) in fields {
                map = crate::rt_maps::kv_map_insert(map, new_text(k, key_ty), value(v, ty), 0);
            }
            ("Object", map as u64)
        }
    };
    new_variant(ty, name, &[slot])
}

/// Any value `slot` (borrowed) of type `ty` as JSON, whole: secrets kept,
/// as the agent journal and other processes hold values (8.5, 9.8).
pub(crate) fn encode(slot: i64, ty: Type) -> Tree {
    let object = |names: Vec<&str>, types: Vec<Type>, p: i64| {
        let items = items_of(p);
        Tree::Object(
            names
                .iter()
                .zip(types.iter().zip(items.iter()))
                .map(|(n, (t, s))| (n.to_string(), encode(*s as i64, *t)))
                .collect(),
        )
    };
    let all = |p: i64, t: Type, step: usize| {
        let items = items_of(p);
        Tree::Array(
            items
                .iter()
                .step_by(step)
                .map(|s| encode(*s as i64, t))
                .collect(),
        )
    };
    match ty {
        Type::F64 => return Tree::Float(f64::from_bits(slot as u64)),
        Type::F32 => return Tree::Float(f64::from(crate::display::f32_of(slot))),
        Type::Bool => return Tree::Bool(slot != 0),
        Type::Char => return Tree::Text(char::from_u32(slot as u32).unwrap_or('?').to_string()),
        Type::Unit => return Tree::Null,
        Type::U64 if slot < 0 => return Tree::Number((slot as u64).to_string()),
        t if !t.is_ref() => return Tree::Int(slot),
        _ => {}
    }
    let p = slot;
    match shape(ty) {
        Shape::Optional(_) if p == 0 => Tree::Null,
        Shape::Optional(inner) if inner.is_ref() => encode(p, *inner),
        Shape::Optional(inner) => encode(crate::display::boxed(p), *inner),
        Shape::Str => Tree::Text(with_str(p, str::to_string)),
        // Base64 text (spec 2.12).
        Shape::Bytes => Tree::Text(crate::rt_bytes::with_bytes(
            p,
            kavach_runtime_core::base64::to_json,
        )),
        // With all their digits (decision 0071).
        Shape::Decimal => Tree::Number(match crate::rt_big_decimal::any_decimal_of(p) {
            kavach_runtime_core::AnyDecimal::Small(d) => d.to_string(),
            kavach_runtime_core::AnyDecimal::Big(b) => b.to_string(),
        }),
        Shape::BigInt => {
            crate::rt_bigint::big_of(p).map_or(Tree::Null, |n| Tree::Number(n.to_string()))
        }
        Shape::List(t) => all(p, *t, 1),
        Shape::Set(t) => all(p, *t, 2),
        Shape::Tuple(ts) => {
            let items = items_of(p);
            Tree::Array(
                ts.iter()
                    .zip(items.iter())
                    .map(|(t, s)| encode(*s as i64, *t))
                    .collect(),
            )
        }
        Shape::Map(k, v) => {
            let items = items_of(p);
            let whole = crate::rt_json_write::Encode::default();
            Tree::Object(
                items
                    .chunks(2)
                    .map(|e| {
                        (
                            crate::rt_json_write::key_text(e[0] as i64, *k, whole),
                            encode(e[1] as i64, *v),
                        )
                    })
                    .collect(),
            )
        }
        // A sealed value as its value, never its key (decision 0169).
        Shape::Record { name, fields, .. } if name == kavach_kir::SEALED => {
            encode(slots(p)[0] as i64, fields[0].ty)
        }
        // A range as its printed form, `"0..5"`, one way only (spec 2.2).
        Shape::Record { name, .. } if name == kavach_kir::RANGE => {
            Tree::Text(crate::display::display(p, ty, true))
        }
        // A `partial` value: the fields given or cleared (spec 2.24).
        Shape::Record { name, fields, .. } if kavach_kir::is_partial(name) => Tree::Object(
            (crate::rt_partial::given(fields, &items_of(p)).into_iter())
                .map(|(f, s)| (f.name.clone(), encode(s as i64, f.ty)))
                .collect(),
        ),
        Shape::Record { fields, .. } => match date_text(ty, &items_of(p)) {
            Some(text) => Tree::Text(text),
            None => object(
                fields.iter().map(|f| f.name.as_str()).collect(),
                fields.iter().map(|f| f.ty).collect(),
                p,
            ),
        },
        Shape::Union { .. } if is_json(ty) => tree(p),
        // An inline union is its member (spec 2.6).
        Shape::Union { name, variants } if kavach_kir::is_inline_union(name) => encode(
            items_of(p)[0] as i64,
            variants[tag_of(p) as usize].fields[0].ty,
        ),
        Shape::Union { variants, .. } => {
            let v = &variants[tag_of(crate::shapes::innermost(p)) as usize];
            if v.fields.is_empty() {
                return plain_variant(v);
            }
            let fields = object(
                v.fields.iter().map(|f| f.name.as_str()).collect(),
                v.fields.iter().map(|f| f.ty).collect(),
                crate::shapes::innermost(p),
            );
            Tree::Object(vec![(v.name.clone(), fields)])
        }
        _ => Tree::Null,
    }
}

/// The `Json` value `p` (borrowed) as a tree for the writer.
pub fn tree(p: i64) -> Tree {
    if let Some((doc, w)) = crate::rt_json_tape::on_tape(p) {
        return doc.tree(w);
    }
    let ty = obj(p).ty();
    let Shape::Union { variants, .. } = shape(ty) else {
        return Tree::Null;
    };
    let slot = slots(p).first().copied().unwrap_or(0);
    match variants[tag_of(p) as usize].name.as_str() {
        "Boolean" => Tree::Bool(slot != 0),
        // Digits that aren't a JSON number are written `null`, as `NaN` is.
        "Number" => with_str(slot as i64, |d| match json::is_number(d) {
            true => Tree::Number(d.to_string()),
            false => Tree::Null,
        }),
        "Text" => Tree::Text(with_str(slot as i64, str::to_string)),
        "Array" => Tree::Array(slots(slot as i64).iter().map(|i| tree(*i as i64)).collect()),
        "Object" => Tree::Object(
            items_of(slot as i64)
                .chunks(2)
                .map(|e| (with_str(e[0] as i64, str::to_string), tree(e[1] as i64)))
                .collect(),
        ),
        _ => Tree::Null,
    }
}

/// A `JsonError.Invalid` listing `problems`, each where decoding failed
/// and what it wanted there (spec 2.12).
pub(crate) fn invalid(problems: &[(String, String)]) -> i64 {
    let Some(ty) = crate::shapes::find_union("JsonError", "Syntax") else {
        return 0;
    };
    let list_ty = variant(ty, "Invalid").1.unwrap_or(Type::I64);
    let Shape::List(record) = shape(list_ty) else {
        return 0;
    };
    let text_ty = match shape(*record) {
        Shape::Record { fields, .. } => fields.first().map_or(Type::I64, |f| f.ty),
        _ => Type::I64,
    };
    let items = problems
        .iter()
        .map(|(path, want)| {
            let fields = vec![
                new_text(path, text_ty) as u64,
                new_text(want, text_ty) as u64,
            ];
            crate::rt_json_decode::fixed(*record, 0, &fields)
        })
        .collect();
    let list = crate::heap::alloc_slots(list_ty, 0, items);
    new_variant(ty, "Invalid", &[list as u64])
}

/// `e` as a `JsonError` value.
pub(crate) fn error(e: Error) -> i64 {
    let Some(ty) = crate::shapes::find_union("JsonError", "Syntax") else {
        return 0;
    };
    let text = |name: &str, s: &str| {
        let Shape::Union { variants, .. } = shape(ty) else {
            return 0;
        };
        let field = variants
            .iter()
            .flat_map(|v| &v.fields)
            .find(|f| f.name == name)
            .map_or(Type::I64, |f| f.ty);
        new_text(s, field) as u64
    };
    match e {
        Error::Syntax {
            line,
            column,
            message,
        } => new_variant(
            ty,
            "Syntax",
            &[line as u64, column as u64, text("message", &message)],
        ),
        Error::TooDeep(limit) => new_variant(ty, "TooDeep", &[limit as u64]),
        Error::TooLarge(limit) => new_variant(ty, "TooLarge", &[limit as u64]),
        Error::DuplicateKey { key, line, column } => new_variant(
            ty,
            "DuplicateKey",
            &[text("key", &key), line as u64, column as u64],
        ),
    }
}

// The group's runtime entry (`RtOp::entry`, decision 0024).
crate::rt_data::entry!(kv_rt_json, |op, a, b, c, code, line| {
    match op {
        RtOp::JsonDecode | RtOp::JsonDecodeValue => {
            crate::rt_json_decode::decode_op(op, a, b, c, code)
        }
        RtOp::JsonDecodeTexts => crate::rt_json_texts::decode_texts(a, b, c, code, line),
        RtOp::JsonEncodeTexts => crate::rt_json_texts::texts(a, code),
        RtOp::JsonItems => crate::rt_json_items::items(a, b, c, code),
        // A `Shared` written as JSON names the call's line if its wait
        // would close a circle of `update`s (spec 6.2).
        RtOp::JsonParse | RtOp::JsonStringify | RtOp::JsonOf => {
            crate::send::crossed::shown_at(line, || json_op(op, a, b, c, code))
        }
        RtOp::JsonCheckRegister => crate::rt_json_checks::register(a, b, c),
        _ => crate::rt_json_read::read_op(op, a, b, code),
    }
});

/// Whether `Json` values `a` and `b` hold the same JSON: an object's keys
/// in any order, numbers by their digits (spec 2.12).
pub fn same(a: i64, b: i64) -> bool {
    fn eq(x: &Tree, y: &Tree) -> bool {
        use kavach_runtime_core::json::digits;
        match (x, y) {
            (Tree::Array(xs), Tree::Array(ys)) => {
                xs.len() == ys.len() && xs.iter().zip(ys).all(|(p, q)| eq(p, q))
            }
            (Tree::Object(xs), Tree::Object(ys)) => {
                xs.len() == ys.len()
                    && xs
                        .iter()
                        .all(|(k, v)| ys.iter().any(|(j, w)| k == j && eq(v, w)))
            }
            (Tree::Int(_) | Tree::Float(_) | Tree::Number(_), _) => {
                digits(x).is_some() && digits(x) == digits(y)
            }
            _ => x == y,
        }
    }
    eq(&tree(a), &tree(b))
}
