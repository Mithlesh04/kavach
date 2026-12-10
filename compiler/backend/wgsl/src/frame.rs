// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The frame of a kernel of items: its header, the prelude, its structs
//! and captured values, and how it reads an item (`chain_parts` and the
//! sum per key's kernel, `grouped.rs`).

use crate::{LOOPS_END, PRELUDE, expr, load, struct_fields, wgsl_type};
use kavach_kir::{Program, Type};

/// What every kernel of items has around its functions, written by `w`:
/// its header (`work` per item), the prelude, its structs and captured
/// values; what `main` does first; and how it reads item `i` of type
/// `item_ty` (its `fields`, if a record or tuple), or a range's number.
pub(crate) fn frame(
    program: &Program,
    w: &expr::Writer<'_>,
    work: u64,
    item_ty: Type,
    fields: &[Type],
    range: Option<u32>,
) -> Option<(String, String, String)> {
    let mut captures: Vec<(u32, Type)> = w.captures.iter().map(|(k, t)| (*k, *t)).collect();
    captures.sort_by_key(|(k, _)| *k);
    let mut text = format!("// work {work}\n");
    if !w.open_loop {
        text.push_str(LOOPS_END);
        text.push('\n');
    }
    for (code, message) in w.panics.iter().enumerate() {
        text.push_str(&format!(
            "// stop {}: {}\n",
            100 + code,
            message.replace('\n', " ")
        ));
    }
    text.push_str(PRELUDE);
    for &id in &w.structs {
        let fields = struct_fields(program, Type::Ref(id))?;
        let typed: Vec<String> = (fields.iter().enumerate())
            .map(|(k, t)| Some(format!("f{k}: {}", wgsl_type(*t)?)))
            .collect::<Option<_>>()?;
        text.push_str(&format!("struct S{id} {{ {} }}\n", typed.join(", ")));
    }
    for (k, t) in &captures {
        text.push_str(&format!("var<private> cap{k}: {};\n", wgsl_type(*t)?));
    }
    text.push_str(&w.out);
    let mut setup = String::new();
    // Field `k` of the closure is `info[k]`: the runtime sends them all.
    for (k, t) in &captures {
        setup.push_str(&format!(
            "    cap{k} = {};\n",
            load(&format!("info[{k}u]"), *t)
        ));
    }
    let item = match (range, fields.len()) {
        // A range's number: its start plus the thread's place (spec 15.2).
        (Some(at), 0) => load(&format!("(info[{at}u] + i)"), item_ty),
        (Some(_), _) => return None,
        (None, 0) => load("items[i]", item_ty),
        (None, width) => fields
            .iter()
            .enumerate()
            .map(|(k, t)| load(&format!("items[i * {width}u + {k}u]"), *t))
            .collect::<Vec<_>>()
            .join(", "),
    };
    Some((text, setup, item))
}
