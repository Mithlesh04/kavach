// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What changed between two generations of a program running hot (spec
//! 10.5): only function bodies, so its functions can be swapped in, or
//! more, which runs it again and is named in the message saying why:
//! "changed the type `Player`". For both engines: the interpreter's
//! `hot.rs` and `kavach run --hot --native`.

use crate::Compiled;
use kavach_ast::{FnDecl, Item, ItemKind, RecordBody, Span, TypeBody, TypeDecl, TypeKind};

#[cfg(test)]
mod tests;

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
            ItemKind::Capability(c) => methods(&c.methods, &mut add),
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

/// A declaration: its key, what it is called, its source with function
/// bodies emptied, and the declaration.
type Declared<'c> = (String, String, String, &'c Item);

/// Each declaration of `c`, in order.
/// The key holds the declaration's file, as two modules may each have a
/// `fn parse`, and how many before it in that file had the same name.
fn declarations(c: &Compiled) -> Vec<Declared<'_>> {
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
                item,
            )
        })
        .collect()
}

/// What changed from `old` to `new` beyond function bodies, said after
/// the files that changed: "changed the type `Player`", "added the
/// function `jump`", and how many more changes there are.
pub fn what_changed(old: &Compiled, new: &Compiled) -> String {
    let (before, after) = (declarations(old), declarations(new));
    let find = |list: &[Declared], key: &str| {
        list.iter()
            .find(|(k, ..)| k == key)
            .map(|(_, _, text, _)| text.clone())
    };
    let mut changes: Vec<String> = Vec::new();
    for (key, called, text, _) in &after {
        match find(&before, key) {
            None => changes.push(format!("added {called}")),
            Some(was) if was != *text => changes.push(match called.strip_prefix("the function ") {
                Some(name) => format!("changed the signature of {name}"),
                None => format!("changed {called}"),
            }),
            Some(_) => {}
        }
    }
    for (key, called, ..) in &before {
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

/// A record type whose fields changed, and nothing else of it but its
/// methods' bodies (spec 10.5): its values keep what they hold.
#[derive(Debug, PartialEq)]
pub struct Reshaped {
    /// Where the type's name is in the new program's source.
    pub name_at: u32,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// With nothing changed from `old` to `new` but function bodies and
/// record types' fields, the types whose fields changed; otherwise what
/// changed, for the message, as `what_changed` says it, or naming a
/// field added with no default, which values have nothing to put in.
pub fn reshaped(old: &Compiled, new: &Compiled) -> Result<Vec<Reshaped>, String> {
    let (before, after) = (declarations(old), declarations(new));
    let same_keys =
        before.len() == after.len() && (before.iter().zip(&after)).all(|((a, ..), (b, ..))| a == b);
    if !same_keys {
        return Err(what_changed(old, new));
    }
    let mut out = Vec::new();
    for ((_, _, was, a), (_, _, is, b)) in before.iter().zip(&after) {
        if was == is {
            continue;
        }
        let (ItemKind::Type(ta), ItemKind::Type(tb)) = (&a.kind, &b.kind) else {
            return Err(what_changed(old, new));
        };
        let (TypeBody::Record(ra), TypeBody::Record(rb)) = (&ta.body, &tb.body) else {
            return Err(what_changed(old, new));
        };
        if a.is_pub != b.is_pub
            || a.docs != b.docs
            || record_rest(old, a, ta, ra) != record_rest(new, b, tb, rb)
        {
            return Err(what_changed(old, new));
        }
        if let Some(r) = fields_changed(old, new, ra, rb, &tb.name.name)? {
            out.push(Reshaped {
                name_at: tb.name.span.start,
                ..r
            });
        }
    }
    Ok(out)
}

/// What a record's declaration says besides its fields: its first line
/// (generics, interfaces), its methods with bodies emptied, and its
/// invariants.
fn record_rest(c: &Compiled, item: &Item, t: &TypeDecl, r: &RecordBody) -> String {
    let text = |s: Span| c.src.get(s.start as usize..s.end as usize).unwrap_or("");
    let from = t.name.span.end as usize;
    let end = item.span.end as usize;
    let open = (c.src.get(from..end)).and_then(|s| s.find('{'));
    let open = open.map_or(end, |i| from + i);
    let mut out = c
        .src
        .get(item.span.start as usize..open)
        .unwrap_or("")
        .to_string();
    out.push_str(&format!("|{}|{}|", r.distinct, r.c_union));
    let bodies = bodies(c);
    for m in &r.methods {
        out.push_str(&emptied(
            c,
            &bodies,
            m.span.start as usize,
            m.span.end as usize,
        ));
        out.push('|');
    }
    for inv in &r.invariants {
        out.push_str(text(inv.span));
        out.push('|');
    }
    out
}

/// The fields added and removed from `a` to `b`, by name, `None` when
/// they are the same fields in the same order; a kept field whose type
/// or visibility changed, or an added field with no default, is an error.
fn fields_changed(
    old: &Compiled,
    new: &Compiled,
    a: &RecordBody,
    b: &RecordBody,
    type_name: &str,
) -> Result<Option<Reshaped>, String> {
    let shape = |c: &Compiled, f: &kavach_ast::Field| {
        let ty = c.src.get(f.ty.span.start as usize..f.ty.span.end as usize);
        let optional = matches!(f.ty.kind, TypeKind::Optional(_));
        let ty = ty.unwrap_or("").to_string();
        let json: Vec<_> = (f.json_names().iter()).map(|j| j.name.clone()).collect();
        (ty, optional, f.is_pub, f.is_read, f.is_secret, json)
    };
    let mut changed = Reshaped {
        name_at: 0,
        added: Vec::new(),
        removed: Vec::new(),
    };
    for f in &b.fields {
        match a.fields.iter().find(|g| g.name.name == f.name.name) {
            Some(g) if shape(old, g) != shape(new, f) => {
                return Err(format!("changed the type `{type_name}`"));
            }
            Some(_) => {}
            None if f.default.is_none() => {
                let name = &f.name.name;
                return Err(format!(
                    "added the field `{name}` to `{type_name}` with no default"
                ));
            }
            None => changed.added.push(f.name.name.to_string()),
        }
    }
    for g in &a.fields {
        if !b.fields.iter().any(|f| f.name.name == g.name.name) {
            changed.removed.push(g.name.name.to_string());
        }
    }
    let names = |r: &RecordBody| {
        r.fields
            .iter()
            .map(|f| f.name.name.clone())
            .collect::<Vec<_>>()
    };
    Ok((names(a) != names(b)).then_some(changed))
}
