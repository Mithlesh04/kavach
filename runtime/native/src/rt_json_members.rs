// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode` into an inline union (spec 2.6), as the interpreter
//! does it (`compiler/interp/src/members.rs`): the first member, in the
//! order written, that the JSON fits with no field left over, or else
//! the first it fits with the others skipped (decision 0296); a `Json`
//! member takes what the others don't, wherever it is written. An inline union is a union shape
//! whose variants are its members, each holding the value as its one
//! field (`compiler/lower/src/lower_members.rs`).

use crate::heap::release_slot;
use crate::rt_json_decode::{Failed, IGNORE, decode_at, fixed, problems_noted, take_back_problems};
use crate::shapes::shape;
use kavach_kir::{Shape, Type, VariantShape};
use kavach_runtime_core::json::Tree;
use std::cell::Cell;

/// The members in the order they are tried: as written, `Json` last.
fn in_order(variants: &[VariantShape]) -> impl Iterator<Item = (usize, &VariantShape)> {
    let json = |(_, v): &(usize, &VariantShape)| crate::rt_json::is_json(v.fields[0].ty);
    let all = || variants.iter().enumerate();
    all().filter(move |x| !json(x)).chain(all().filter(json))
}

/// Member `i`'s node in the plan of whole numbers with their own limits
/// (`rt_json_wholes.rs`), when the union's is `node`.
fn member_node(node: usize, i: usize) -> usize {
    crate::rt_json_wholes::variant(node, i)
        .first()
        .copied()
        .unwrap_or(0)
}

/// `t` as inline union `ty`, whose members are `variants`, as an owned
/// slot; `node` is its place in the plan of whole numbers with their own
/// limits (`rt_json_wholes.rs`).
pub(crate) fn decode(
    t: &Tree,
    ty: Type,
    variants: &[VariantShape],
    path: &str,
    templates: i64,
    node: usize,
) -> Result<u64, Failed> {
    // With fields to skip, first as if they were refused.
    let skipping = IGNORE.with(Cell::get);
    let json = |v: &VariantShape| crate::rt_json::is_json(v.fields[0].ty);
    let strict = (in_order(variants).filter(|(_, v)| !json(v))).map(|m| (false, m));
    let tries = strict
        .filter(|_| skipping)
        .chain(in_order(variants).map(|m| (skipping, m)));
    for (skip, (i, v)) in tries {
        IGNORE.with(|i| i.set(skip));
        let noted = problems_noted();
        let field = v.fields[0].ty;
        let decoded = decode_at(t, field, path, templates, member_node(node, i));
        IGNORE.with(|i| i.set(skipping));
        match decoded {
            Ok(slot) if problems_noted() == noted => return Ok(fixed(ty, i as u32, &[slot])),
            Ok(slot) => {
                release_slot(slot as i64, field);
                take_back_problems(noted);
            }
            Err(_) => take_back_problems(noted),
        }
    }
    let names: Vec<&str> = variants.iter().map(|v| v.name.as_str()).collect();
    Err((path.to_string(), format!("one of {}", names.join(", "))))
}

/// For the reader that decodes straight from the text
/// (`rt_json_pull.rs`): the member `decode` would try first that may fit
/// a JSON value starting with byte `b`, and its plan node. Every member
/// tried before it refuses every such value, so when the reader can read
/// this member with no field left over, `decode` would have chosen it too;
/// when it can't, the reader gives up and `decode` decides.
pub(crate) fn first_for(variants: &[VariantShape], node: usize, b: u8) -> Option<(usize, usize)> {
    in_order(variants)
        .map(|(i, _)| (i, member_node(node, i)))
        .find(|&(i, at)| may_take(variants[i].fields[0].ty, at, b))
}

/// Whether `decode_at` may read a value of type `ty`, with plan node
/// `node`, from JSON starting with byte `b`: false only when it refuses
/// every such value.
fn may_take(ty: Type, node: usize, b: u8) -> bool {
    let number = matches!(b, b'-' | b'0'..=b'9');
    let text = b == b'"';
    match ty {
        Type::Bool => return matches!(b, b't' | b'f'),
        Type::F64 | Type::F32 => return number,
        Type::Char => return text,
        t if t.is_int() => return number,
        Type::Unit => return true,
        _ => {}
    }
    if crate::rt_json_wholes::wide(node).is_some() {
        return number;
    }
    match shape(ty) {
        Shape::Str | Shape::Bytes => text,
        Shape::Decimal | Shape::BigInt => number || text,
        Shape::Optional(inner) => {
            b == b'n' || may_take(*inner, crate::rt_json_wholes::part(node, 0), b)
        }
        Shape::List(_) | Shape::Set(_) | Shape::Tuple(_) => b == b'[',
        Shape::Map(..) => b == b'{',
        Shape::Record { .. } if crate::rt_json::date_kind(ty).is_some() => text,
        Shape::Record { .. } => b == b'{',
        Shape::Union { name, .. } if kavach_kir::is_inline_union(name) => true,
        Shape::Union { .. } if crate::rt_json::is_json(ty) => true,
        // A name, the text or number a variant carries, or `{"Variant": …}`.
        Shape::Union { .. } => number || text || b == b'{',
        _ => true,
    }
}
