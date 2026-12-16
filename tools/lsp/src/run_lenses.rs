// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The "▶ Run" lenses (spec 10.9): above `fn main`, `kavach run file`;
//! above each `example` line, `kavach test file --fn name` for its
//! function; above each `test` block, `kavach test file --test "name"`. Each lens's command is `kavach.run`, with the arguments to
//! give `kavach`; the editor runs it and shows the output.

use crate::navigate::place;
use kavach_ast::{FnDecl, Item, ItemKind, TypeBody};
use kavach_driver::Compiled;
use serde_json::{Value, json};

/// The run lenses of the file at `path`, whose source is bytes
/// `from..end` of the program's combined source.
pub(crate) fn run_lenses(c: &Compiled, path: &str, from: u32, end: u32) -> Vec<Value> {
    let mut out = Vec::new();
    let mut lens = |start: u32, end: u32, args: Vec<&str>| {
        if let Some((_, range)) = place(c, start, end) {
            let command = json!({"title": "▶ Run", "command": "kavach.run", "arguments": [args]});
            out.push(json!({"range": range, "command": command}));
        }
    };
    let here = |i: &Item| from <= i.span.start && i.span.start < end;
    for item in c.file.items.iter().filter(|i| here(i)) {
        match &item.kind {
            ItemKind::Fn(f) if f.name.name == "main" => {
                lens(f.name.span.start, f.name.span.end, vec!["run", path]);
            }
            ItemKind::Test(t) => {
                let (start, end) = (t.name.span.start as usize, t.name.span.end as usize);
                let name = c.src[start..end].trim_matches(['"', '`']);
                lens(
                    t.name.span.start,
                    t.name.span.end,
                    vec!["test", path, "--test", name],
                );
            }
            _ => {}
        }
        for (name, f) in fns_of(c, item) {
            for x in &f.examples {
                lens(
                    x.expr.span.start,
                    x.expr.span.end,
                    vec!["test", path, "--fn", name.as_str()],
                );
            }
        }
    }
    out
}

/// The functions `item` declares, each named as `--fn` names it: itself,
/// or a type's methods, `Type.method`.
pub(crate) fn fns_of<'a>(c: &Compiled, item: &'a Item) -> Vec<(String, &'a FnDecl)> {
    let methods = |ty: &str, items: &'a [Item]| -> Vec<(String, &'a FnDecl)> {
        let ty = ty.split('<').next().unwrap_or(ty).trim().to_string();
        (items.iter())
            .filter_map(|m| match &m.kind {
                ItemKind::Fn(f) => Some((format!("{ty}.{}", f.name.name), f)),
                _ => None,
            })
            .collect()
    };
    match &item.kind {
        ItemKind::Fn(f) => vec![(f.name.name.clone(), f)],
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) => methods(&t.name.name, &r.methods),
            _ => Vec::new(),
        },
        ItemKind::Extend(x) => {
            let span = x.target.span;
            methods(&c.src[span.start as usize..span.end as usize], &x.methods)
        }
        _ => Vec::new(),
    }
}
