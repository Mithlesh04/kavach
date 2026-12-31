// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The words a file's text uses as code, which tell which standard library
//! modules it needs (decision 0024): names, dotted paths and the list
//! methods written in Kavach, and the names that are the program's own.

use kavach_ast::{Item, ItemKind, TypeBody};
use kavach_lexer::{Keyword, TokenKind};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

/// What one file's text says about the standard library modules it needs.
#[derive(Default)]
pub(crate) struct Words {
    /// The names it uses as code: identifiers, dotted paths and each of
    /// their parts, not words in comments or in a string's own text.
    /// `std.agents` for a capability method with no error, which fails
    /// with `CapabilityError` (8.2).
    pub used: HashSet<String>,
    /// The names it writes bare, at the start of a path: `Kind` in
    /// `Kind.Number`, not `Number`, nor `Way` in `shapes.Way`.
    pub bare: HashSet<String>,
    /// The types, variants and interfaces it declares.
    pub declared: HashSet<String>,
    /// The names it brings in with `use` from a module that is not the
    /// standard library's: `Way` in `use shapes.{Way}`, `shapes` in `use
    /// shapes`, and the name after `as`.
    pub imported: HashSet<String>,
    /// The modules of the list methods written in Kavach that it calls.
    pub methods: HashSet<String>,
}

/// The `Words` of `text`, found once for each text: an editor checks the
/// same files again and again, changing one at a time (spec 13.12). What
/// is kept is cleared when the texts it is for pass 64 MB.
pub(crate) fn words(text: &str) -> Arc<Words> {
    type Found = HashMap<String, Arc<Words>>;
    static FOUND: OnceLock<Mutex<(Found, usize)>> = OnceLock::new();
    let found = FOUND.get_or_init(Mutex::default);
    if let Some(hit) = found.lock().ok().and_then(|f| f.0.get(text).cloned()) {
        return hit;
    }
    let mut w = Words::default();
    code_words(text, &mut w);
    own_names(text, &mut w);
    table_methods(text, &mut w.methods);
    let w = Arc::new(w);
    if let Ok(mut f) = found.lock() {
        if f.1 > 64 << 20 {
            *f = Default::default();
        }
        f.1 += text.len();
        f.0.insert(text.to_string(), w.clone());
    }
    w
}

/// The identifiers and dotted paths of `text`, into `w.used` and `w.bare`.
fn code_words(text: &str, w: &mut Words) {
    let mut path = String::new();
    let mut after_dot = false;
    let flush = |path: &mut String, w: &mut Words| {
        if !path.is_empty() {
            let head = path.split('.').next().unwrap_or_default();
            w.bare.insert(head.to_string());
            w.used.extend(path.split('.').map(str::to_string));
            w.used.insert(std::mem::take(path));
        }
    };
    for t in &kavach_lexer::lex(text).tokens {
        match t.kind {
            TokenKind::Ident => {
                if !(after_dot && !path.is_empty()) {
                    flush(&mut path, w);
                } else {
                    path.push('.');
                }
                path.push_str(&text[t.span.start as usize..t.span.end as usize]);
                after_dot = false;
            }
            TokenKind::Dot if !path.is_empty() => after_dot = true,
            _ => {
                flush(&mut path, w);
                after_dot = false;
            }
        }
    }
    flush(&mut path, w);
}

/// The names `text` declares, and those it brings in with `use` from a
/// module that is not the standard library's, into `w`.
fn own_names(text: &str, w: &mut Words) {
    for item in kavach_parser::parse(text).file.items {
        match &item.kind {
            ItemKind::Type(t) => {
                w.declared.insert(t.name.name.clone());
                if let TypeBody::Union(vs) = &t.body {
                    w.declared.extend(vs.iter().map(|v| v.name.name.clone()));
                }
            }
            ItemKind::Interface(i) => {
                w.declared.insert(i.name.name.clone());
            }
            ItemKind::Use(u) if u.path.segments.first().is_some_and(|s| s.name != "std") => {
                let last = u.path.segments.last().into_iter();
                let names = last.chain(&u.names).chain(&u.alias);
                w.imported.extend(names.map(|n| n.name.clone()));
            }
            // An agent's controls and lifecycle events use its types (8.11).
            ItemKind::Agent(_) => {
                w.used.insert("std.agents".to_string());
            }
            ItemKind::Capability(c) => {
                let bare = |m: &Item| matches!(&m.kind, ItemKind::Fn(f) if f.errors.is_none());
                if c.methods.iter().any(bare) {
                    w.used.insert("std.agents".to_string());
                }
            }
            _ => {}
        }
    }
}

/// The list and dict methods of spec 14.2, and those of `Bytes` (2.13),
/// written in Kavach, by module.
const TABLE_METHODS: [(&str, &[&str]); 3] = [
    (
        "std.collections.grouping",
        &[
            "group_by",
            "count_by",
            "unique",
            "unique_by",
            "inner_join",
            "left_join",
            "pivot",
            "map_values",
            "to_list",
            "merge",
            "union",
            "intersection",
            "difference",
        ],
    ),
    (
        "std.collections.stats",
        &["mean", "median", "var", "std", "describe"],
    ),
    ("std.bytes", &["read_varint", "read_svarint"]),
];

/// The modules of the methods `text` calls: `.mean(` brings in
/// `std.collections.stats`.
fn table_methods(text: &str, into: &mut HashSet<String>) {
    let tokens = kavach_lexer::lex(text).tokens;
    for w in tokens.windows(3) {
        let called = matches!(w[0].kind, TokenKind::Dot | TokenKind::QuestionDot)
            // `var` is a keyword, and a list's method (spec 14.2).
            && matches!(w[1].kind, TokenKind::Ident | TokenKind::Keyword(Keyword::Var))
            // `xs.group_by(f)`, `xs.group_by<Int>(f)`, `(xs.group_by)(f)`.
            && matches!(w[2].kind, TokenKind::LParen | TokenKind::Lt | TokenKind::RParen);
        if !called {
            continue;
        }
        let name = &text[w[1].span.start as usize..w[1].span.end as usize];
        for (module, methods) in TABLE_METHODS {
            if methods.contains(&name) {
                into.insert(module.to_string());
            }
        }
    }
}
