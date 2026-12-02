// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The call hierarchy: the function under the cursor, the functions that
//! call it, and the functions it calls. A call is a use of a function's
//! name the resolver linked (`orders.total(…)` too), or a method call the
//! checker followed (`order.label()`, `diagnostics::with_method_calls`).

use crate::decl::Index;
use crate::navigate::{def_at, global, place, uses_of};
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

/// LSP symbol kinds.
const FUNCTION: u64 = 12;

/// Gives the URI of a file's path.
pub(crate) type UriOf<'a> = &'a dyn Fn(&str) -> String;

/// The functions of the program: each one's item span, by its definition.
struct Fns {
    spans: Vec<(DefId, kavach_ast::Span)>,
}

impl Fns {
    fn new(c: &Compiled, index: &Index) -> Fns {
        let by_start: HashMap<u32, DefId> = (c.resolution.defs.iter().enumerate())
            .filter(|(_, d)| d.kind == DefKind::Fn)
            .filter_map(|(id, d)| Some((d.span?.start, id)))
            .collect();
        let spans = (index.fns())
            .filter_map(|(at, item)| Some((*by_start.get(&at)?, item.span)))
            .collect();
        Fns { spans }
    }

    /// The innermost function whose item holds byte `at`.
    fn around(&self, at: u32) -> Option<DefId> {
        (self.spans.iter())
            .filter(|(_, s)| s.start <= at && at < s.end)
            .min_by_key(|(_, s)| s.end - s.start)
            .map(|(def, _)| *def)
    }

    fn span(&self, def: DefId) -> Option<kavach_ast::Span> {
        self.spans.iter().find(|(d, _)| *d == def).map(|(_, s)| *s)
    }
}

/// A call hierarchy item for function `def`. Its `data` holds the open
/// document whose compile found it, and where its name starts there.
fn item(c: &Compiled, fns: &Fns, def: DefId, doc: &str, uri_of: UriOf) -> Option<Value> {
    let d = &c.resolution.defs[def];
    let name = d.span?;
    let whole = fns.span(def)?;
    let (file, range) = place(c, whole.start, whole.end)?;
    let (_, selection) = place(c, name.start, name.end)?;
    Some(json!({
        "name": d.name, "kind": FUNCTION, "uri": uri_of(&file),
        "range": range, "selectionRange": selection,
        "data": {"doc": doc, "at": name.start},
    }))
}

/// `textDocument/prepareCallHierarchy`: the function named under the
/// cursor, or `null`.
pub fn prepare(
    c: &Compiled,
    path: &str,
    text: &str,
    at: &Value,
    doc: &str,
    uri_of: UriOf,
) -> Value {
    let Some((def, _)) = global(c, path, text, at).and_then(|at| def_at(c, at)) else {
        return Value::Null;
    };
    let fns = Fns::new(c, &Index::new(c));
    match item(c, &fns, def, doc, uri_of) {
        Some(i) => json!([i]),
        None => Value::Null,
    }
}

/// `callHierarchy/incomingCalls` (`outgoing` false) or `outgoingCalls`
/// for the item `of`, which `prepare` gave from this compile.
pub fn calls(c: &Compiled, of: &Value, outgoing: bool, uri_of: UriOf) -> Value {
    let doc = of["data"]["doc"].as_str().unwrap_or("");
    let at = of["data"]["at"].as_u64().unwrap_or(u64::MAX) as u32;
    let fns = Fns::new(c, &Index::new(c));
    // The document changed since: its item is gone.
    let Some(def) =
        c.resolution.uses.get(&at).copied().or_else(|| {
            (c.resolution.defs.iter()).position(|d| d.span.is_some_and(|s| s.start == at))
        })
    else {
        return json!([]);
    };
    if Some(c.resolution.defs[def].name.as_str()) != of["name"].as_str() {
        return json!([]);
    }
    // Each other function, and the places of the calls.
    let mut found: BTreeMap<DefId, Vec<u32>> = BTreeMap::new();
    if outgoing {
        let Some(body) = fns.span(def) else {
            return json!([]);
        };
        for (&use_at, &callee) in &c.resolution.uses {
            let is_fn = c.resolution.defs[callee].kind == DefKind::Fn;
            if is_fn && body.start <= use_at && use_at < body.end {
                found.entry(callee).or_default().push(use_at);
            }
        }
    } else {
        for use_at in uses_of(c, def) {
            if let Some(caller) = fns.around(use_at) {
                found.entry(caller).or_default().push(use_at);
            }
        }
    }
    let side = if outgoing { "to" } else { "from" };
    let out: Vec<Value> = found
        .into_iter()
        .filter_map(|(other, mut places)| {
            places.sort_unstable();
            let len = c.resolution.defs[if outgoing { other } else { def }]
                .name
                .len() as u32;
            let ranges: Vec<Value> = (places.iter())
                .filter_map(|&p| Some(place(c, p, p + len)?.1))
                .collect();
            let mut call = json!({"fromRanges": ranges});
            call[side] = item(c, &fns, other, doc, uri_of)?;
            Some(call)
        })
        .collect();
    json!(out)
}
