// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What changed between two generations of a program running hot (spec
//! 10.5): only function bodies, so its functions can be swapped in, or
//! more, which runs it again and is named in the message saying why:
//! "changed the type `Player`". For both engines: the interpreter's
//! `hot.rs` and `kavach run --hot --native`.

use crate::Compiled;
use kavach_ast::{FnDecl, Item, ItemKind, Span, TypeBody};

/// Every function body of `c`, methods too, in source order.
fn bodies(c: &Compiled) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut add = |f: &FnDecl| {
        if let Some(b) = &f.body {
            out.push(b.span);
        }
    };
    fn methods(items: &[Item], add: &mut dyn FnMut(&FnDecl)) {
        for m in items {
            if let ItemKind::Fn(f) = &m.kind {
                add(f);
            }
        }
    }
    for item in &c.file.items {
        match &item.kind {
            ItemKind::Fn(f) => add(f),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    methods(&r.methods, &mut add);
                }
            }
            ItemKind::Extend(e) => methods(&e.methods, &mut add),
            _ => {}
        }
    }
    out.sort_by_key(|s| s.start);
    out
}

/// `c`'s source from `start` to `end`, with every function body in it
/// emptied.
fn emptied(c: &Compiled, bodies: &[Span], start: usize, end: usize) -> String {
    let (mut out, mut at) = (String::new(), start);
    for b in bodies {
        let (from, to) = (b.start as usize, b.end as usize);
        if from < start || to > end {
            continue;
        }
        out.push_str(c.src.get(at..from).unwrap_or(""));
        out.push_str("{}");
        at = to;
    }
    out.push_str(c.src.get(at..end).unwrap_or(""));
    out
}

/// `c`'s source with every function body emptied: two generations whose
/// shapes are equal differ only in their bodies, so their definitions
/// and values match.
pub fn shape(c: &Compiled) -> String {
    emptied(c, &bodies(c), 0, c.src.len())
}

/// What a declaration is called in a message, and the key that finds it
/// in the other generation.
fn named(c: &Compiled, item: &Item) -> (String, String) {
    let text = || {
        let s = c.src.get(item.span.start as usize..item.span.end as usize);
        let first = s.unwrap_or("").lines().next().unwrap_or("");
        first.trim_end_matches('{').trim().to_string()
    };
    let (kind, name) = match &item.kind {
        ItemKind::Fn(f) => ("function", f.name.name.to_string()),
        ItemKind::Type(t) => ("type", t.name.name.to_string()),
        ItemKind::Interface(i) => ("interface", i.name.name.to_string()),
        ItemKind::Capability(k) => ("capability", k.name.name.to_string()),
        ItemKind::Agent(a) => ("agent", a.name.name.to_string()),
        ItemKind::Literal(l) => ("literal tag", l.name.name.to_string()),
        ItemKind::Test(_) => return ("a test".into(), text()),
        ItemKind::Stmt(_) => return ("a top-level statement".into(), text()),
        // `use std.time`, `extend Point`: their own first line.
        _ => return (format!("`{}`", text()), text()),
    };
    (format!("the {kind} `{name}`"), format!("{kind} {name}"))
}

/// Each declaration of `c`: its key, what it is called, and its source
/// with function bodies emptied.
/// The key holds the declaration's file, as two modules may each have a
/// `fn parse`, and how many before it in that file had the same name.
fn declarations(c: &Compiled) -> Vec<(String, String, String)> {
    let bodies = bodies(c);
    let mut seen: std::collections::HashMap<String, usize> = Default::default();
    (c.file.items.iter())
        .map(|item| {
            let (called, key) = named(c, item);
            let file = (c.files.iter().rev())
                .find(|f| f.start <= item.span.start)
                .map_or("", |f| f.path.as_str());
            let key = format!("{file}: {key}");
            let n = seen.entry(key.clone()).or_default();
            *n += 1;
            let (start, end) = (item.span.start as usize, item.span.end as usize);
            (
                format!("{key} #{n}"),
                called,
                emptied(c, &bodies, start, end),
            )
        })
        .collect()
}

/// What changed from `old` to `new` beyond function bodies, said after
/// the files that changed: "changed the type `Player`", "added the
/// function `jump`", and how many more changes there are.
pub fn what_changed(old: &Compiled, new: &Compiled) -> String {
    let (before, after) = (declarations(old), declarations(new));
    let find = |list: &[(String, String, String)], key: &str| {
        list.iter()
            .find(|(k, ..)| k == key)
            .map(|(.., text)| text.clone())
    };
    let mut changes: Vec<String> = Vec::new();
    for (key, called, text) in &after {
        match find(&before, key) {
            None => changes.push(format!("added {called}")),
            Some(was) if was != *text => changes.push(match called.strip_prefix("the function ") {
                Some(name) => format!("changed the signature of {name}"),
                None => format!("changed {called}"),
            }),
            Some(_) => {}
        }
    }
    for (key, called, _) in &before {
        if find(&after, key).is_none() {
            changes.push(format!("removed {called}"));
        }
    }
    match changes.len() {
        0 => "changed more than function bodies".into(),
        1 => changes.remove(0),
        n => format!("{}, and {} more", changes[0], n - 1),
    }
}
