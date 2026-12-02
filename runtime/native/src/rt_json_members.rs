// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `json.decode` into an inline union (spec 2.6), as the interpreter
//! does it (`compiler/interp/src/members.rs`): the first member, in the
//! order written, that the JSON fits; a `Json` member takes what the
//! others don't, wherever it is written. An inline union is a union shape
//! whose variants are its members, each holding the value as its one
//! field (`compiler/lower/src/lower_members.rs`).

use crate::heap::release_slot;
use crate::rt_json_decode::{Failed, decode_at, fixed, problems_noted, take_back_problems};
use kavach_kir::{Type, VariantShape};
use kavach_runtime_core::json::Tree;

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
    let json = |(_, v): &(usize, &VariantShape)| crate::rt_json::is_json(v.fields[0].ty);
    let all = || variants.iter().enumerate();
    for (i, v) in all().filter(|x| !json(x)).chain(all().filter(json)) {
        let noted = problems_noted();
        let field = v.fields[0].ty;
        let at = crate::rt_json_wholes::variant(node, i)
            .first()
            .copied()
            .unwrap_or(0);
        match decode_at(t, field, path, templates, at) {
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
