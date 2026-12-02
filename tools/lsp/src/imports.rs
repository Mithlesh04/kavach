// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Completion of modules: module names on a `use` line, a module's `pub`
//! names after `orders.` and in `use orders.{…}`, and other modules'
//! `pub` names anywhere, which add their `use` line when picked, as
//! TypeScript's editors do.

use crate::complete::{MODULE, described, global, item, kind_of};
use crate::decl::{Index, module_of};
use crate::navigate::file_text;
use crate::position::position;
use kavach_ast::ItemKind;
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};
use serde_json::{Value, json};
use std::collections::HashSet;

/// What is written after `use ` on a line that is a `use`: `billing.`,
/// `orders.{total, `.
pub(crate) fn use_line(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let t = t
        .strip_prefix("pub(out) ")
        .or(t.strip_prefix("pub "))
        .unwrap_or(t);
    let written = t.strip_prefix("use ")?;
    (!written.contains(" as ")).then_some(written)
}

/// What may come after `written` on a `use` line.
pub(crate) fn after_use(c: &Compiled, written: &str) -> Vec<Value> {
    let res = &c.resolution;
    let index = Index::new(c);
    if let Some(open) = written.find('{') {
        let module = written[..open].trim_end_matches('.');
        return (res.modules.iter().position(|m| m.name == module))
            .map(|m| pub_names(c, &index, m))
            .unwrap_or_default();
    }
    let dotted = written.trim_end_matches('.');
    let mut all: Vec<String> = (res.modules.iter().skip(1))
        .map(|m| m.name.clone())
        .chain(kavach_driver::std_module_names())
        .collect();
    all.sort();
    all.dedup();
    let next = |name: &str| match dotted {
        "" => name.split('.').next().map(str::to_string),
        _ => name
            .strip_prefix(dotted)
            .and_then(|rest| rest.strip_prefix('.'))
            .and_then(|rest| rest.split('.').next())
            .map(str::to_string),
    };
    let mut out: Vec<Value> = all
        .iter()
        .filter_map(|name| next(name))
        .map(|n| item(&n, MODULE))
        .collect();
    // `use orders.` may also go on to one of its names.
    if let Some(m) = res.modules.iter().position(|m| m.name == dotted) {
        out.extend(pub_names(c, &index, m));
    }
    out
}

/// Whether definition `id` is a `pub` name a module offers by itself:
/// a union's variants come with their union.
fn offered(c: &Compiled, id: DefId) -> bool {
    let d = &c.resolution.defs[id];
    c.resolution.public.contains(&id) && !matches!(d.kind, DefKind::Variant { .. })
}

/// The `pub` names of module `m`.
fn pub_names(c: &Compiled, index: &Index, m: usize) -> Vec<Value> {
    let res = &c.resolution;
    let module = &res.modules[m];
    (res.defs.iter().enumerate())
        .filter(|(id, d)| {
            offered(c, *id)
                && d.span
                    .is_some_and(|s| module.start <= s.start && s.start < module.end)
        })
        .filter_map(|(id, d)| Some(described(c, index, id, kind_of(d.kind)?)))
        .collect()
}

/// After `orders.`, when `orders` is a module: its `pub` names, and a
/// standard library module's functions (`fs.read_text`). `None`
/// when `receiver` (what is before the `.`) doesn't end in a module.
pub(crate) fn module_members(c: &Compiled, path: &str, receiver: &str) -> Option<Vec<Value>> {
    let name = receiver.len()
        - receiver
            .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
            .len();
    let start = global(c, path, receiver.len() - name)?;
    let def = c.resolution.uses.get(&start).copied();
    let module = (def.and_then(|d| crate::hover::module_name(c, d)))
        .or_else(|| crate::builtins::std_use(c, &receiver[receiver.len() - name..]))?;
    let mut out = match def.and_then(|d| c.resolution.module_defs.get(&d)) {
        Some(&m) => pub_names(c, &Index::new(c), m),
        None => Vec::new(),
    };
    // A standard library module's built-in functions (decision 0168).
    if module.starts_with("std.") {
        out.extend(crate::builtins::functions(&module));
    }
    Some(out)
}

/// The names module `m` brings in with `use`, from other modules.
pub(crate) fn imported(c: &Compiled, m: usize) -> HashSet<DefId> {
    let res = &c.resolution;
    let Some(module) = res.modules.get(m) else {
        return HashSet::new();
    };
    let mut out = HashSet::new();
    for item in &c.file.items {
        let ItemKind::Use(u) = &item.kind else {
            continue;
        };
        if item.span.start < module.start || item.span.start >= module.end {
            continue;
        }
        // `use orders.{total}`, `use orders.total` and `use orders`.
        let named = u.names.iter().chain(u.path.segments.last());
        out.extend(named.filter_map(|n| res.uses.get(&n.span.start)));
        if let Some(bound) = u.alias.as_ref().or(u.path.segments.last()) {
            out.extend(res.defs.iter().position(|d| d.span == Some(bound.span)));
        }
    }
    out
}

/// The `pub` names of the program's other modules that the module at
/// byte `at` of the file at `path` doesn't bring in yet: picking one adds
/// `use module.{name}` after the file's last `use` line.
pub(crate) fn auto(c: &Compiled, path: &str, at: usize) -> Vec<Value> {
    let Some(at) = global(c, path, at) else {
        return Vec::new();
    };
    let res = &c.resolution;
    let here = res.module_at(at);
    let imported = imported(c, here);
    let Some(module) = res.modules.get(here) else {
        return Vec::new();
    };
    // After the last `use` of this module, or at its top.
    let last_use = (c.file.items.iter())
        .filter(|i| matches!(i.kind, ItemKind::Use(_)))
        .filter(|i| module.start <= i.span.start && i.span.start < module.end)
        .map(|i| i.span.end)
        .max();
    let (text, from) = file_text(c, at);
    let line = match last_use {
        Some(end) => {
            position(text, (end - from) as usize)["line"]
                .as_u64()
                .unwrap_or(0)
                + 1
        }
        None => 0,
    };
    let start = json!({"line": line, "character": 0});
    let index = Index::new(c);
    let mut out = Vec::new();
    for (id, d) in res.defs.iter().enumerate() {
        let Some(span) = d.span else {
            continue;
        };
        let theirs = res.module_at(span.start);
        if !offered(c, id) || theirs == here || imported.contains(&id) || !c.is_own(span.start) {
            continue;
        }
        let Some(kind) = kind_of(d.kind) else {
            continue;
        };
        let from = module_of(c, span.start);
        let mut i = described(c, &index, id, kind);
        i["labelDetails"] = json!({"description": from});
        i["additionalTextEdits"] = json!([{
            "range": {"start": start, "end": start},
            "newText": format!("use {from}.{{{}}}\n", d.name),
        }]);
        out.push(i);
    }
    out
}
