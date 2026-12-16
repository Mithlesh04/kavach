// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code completion. After a `.`, the fields and methods of what is before
//! it, or a module's `pub` names; on a `use` line, modules and their names
//! (`imports.rs`); anywhere else, the names in scope: the module's
//! declarations and imports, the enclosing function's parameters and the
//! locals before the cursor, and the built-ins, then the `pub` names of
//! other modules, which add their `use` line when picked. A name matches
//! when it has the letters typed, in order (`tot` finds `order_total`);
//! locals come first. Each item has its signature or type, and its docs.
//!
//! A half-typed `order.` doesn't parse, so it is checked without the `.`
//! and what follows it on the line: then `order` has a type.

use crate::decl::{Index, shown};
use crate::imports;
use crate::position::offset;
use kavach_ast::{FnDecl, ItemKind, TypeBody, TypeKind};
use kavach_checker::Ty;
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};
use serde_json::{Value, json};

/// LSP completion item kinds.
const METHOD: u64 = 2;
const FUNCTION: u64 = 3;
const FIELD: u64 = 5;
pub(crate) const VARIABLE: u64 = 6;
const CLASS: u64 = 7;
const INTERFACE: u64 = 8;
pub(crate) const MODULE: u64 = 9;
const ENUM_MEMBER: u64 = 20;
const CONSTANT: u64 = 21;

pub(crate) fn item(label: &str, kind: u64) -> Value {
    json!({"label": label, "kind": kind})
}

/// The completion kind of a declaration of `kind`, for names other than
/// locals and built-ins.
pub(crate) fn kind_of(kind: DefKind) -> Option<u64> {
    Some(match kind {
        DefKind::Fn => FUNCTION,
        DefKind::Type | DefKind::Agent | DefKind::Literal => CLASS,
        DefKind::Variant { .. } => ENUM_MEMBER,
        DefKind::Interface | DefKind::Capability => INTERFACE,
        DefKind::Import | DefKind::Module => MODULE,
        DefKind::Local { .. } => CONSTANT,
        _ => return None,
    })
}

/// Item `label` for definition `def`, with its signature and docs.
pub(crate) fn described(c: &Compiled, index: &Index, def: DefId, kind: u64) -> Value {
    let mut out = item(&c.resolution.defs[def].name, kind);
    if let Some(s) = shown(c, index, def) {
        // A signature on one line; a type by its first line.
        out["detail"] = match s.code.contains('{') {
            true => s.code.lines().next().unwrap_or("").into(),
            false => s
                .code
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .into(),
        };
        if !s.docs.is_empty() {
            out["documentation"] = json!({"kind": "markdown", "value": s.docs});
        }
    } else if let Some(ty) = c.local_types.get(&def) {
        out["detail"] = crate::hover::show(c, ty).into();
    }
    out
}

/// `textDocument/completion` at `at` in `text`, the file at `path`;
/// `check` compiles a version of the file's text.
pub fn complete(path: &str, text: &str, at: &Value, check: impl Fn(&str) -> Compiled) -> Value {
    let cursor = offset(text, at);
    let before = &text[..cursor];
    let typed = before.len()
        - before
            .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
            .len();
    let prefix = &before[cursor - typed..];
    let head = &before[..cursor - typed];
    let line_start = head.rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[cursor..].find('\n').map_or(text.len(), |i| cursor + i);
    let items = if let Some(written) = imports::use_line(&head[line_start..]) {
        // A half-written `use` doesn't parse: checked without it.
        let without = format!("{}{}", &text[..line_start], &text[line_end..]);
        imports::after_use(&check(&without), written)
    } else {
        match head.strip_suffix('.') {
            Some(receiver) => {
                let without = format!("{receiver}{}", &text[line_end..]);
                let c = check(&without);
                imports::module_members(&c, path, receiver)
                    .unwrap_or_else(|| members(&c, path, receiver.len()))
            }
            None => {
                let c = check(text);
                let mut all = names(&c, path, cursor - typed);
                all.extend(imports::auto(&c, path, cursor - typed));
                all
            }
        }
    };
    let mut seen = std::collections::HashSet::new();
    let items: Vec<Value> = items
        .into_iter()
        .filter(|i| {
            let label = i["label"].as_str().unwrap_or("");
            matches(prefix, label) && seen.insert(label.to_string())
        })
        .map(|mut i| {
            // Locals first, other modules' names last.
            let rank = match (i["kind"].as_u64(), i.get("additionalTextEdits")) {
                (_, Some(_)) => 2,
                (Some(VARIABLE), _) => 0,
                _ => 1,
            };
            i["sortText"] = format!("{rank}{}", i["label"].as_str().unwrap_or("")).into();
            i
        })
        .collect();
    json!({"isIncomplete": false, "items": items})
}

/// Whether `label` has the letters of `typed` in order, in any case, the
/// first one starting a word of it: `tot` matches `order_total`, but `do`
/// doesn't match `random`.
fn matches(typed: &str, label: &str) -> bool {
    let Some(first) = typed.chars().next() else {
        return true;
    };
    let chars: Vec<char> = label.chars().collect();
    let starts = (0..chars.len()).filter(|&i| {
        let at_word = i == 0 || chars[i - 1] == '_' || chars[i].is_uppercase();
        at_word && chars[i].to_lowercase().eq(first.to_lowercase())
    });
    starts.into_iter().any(|i| {
        let mut rest = chars[i + 1..].iter().flat_map(|c| c.to_lowercase());
        (typed.chars().skip(1))
            .flat_map(char::to_lowercase)
            .all(|t| rest.any(|l| l == t))
    })
}

/// Where byte `at` of the file at `path` is in the combined source.
pub(crate) fn global(c: &Compiled, path: &str, at: usize) -> Option<u32> {
    let file = c
        .files
        .iter()
        .find(|f| crate::navigate::same_file(&f.path, path))?;
    Some(file.start + at as u32)
}

/// The fields and methods of the expression that ends at byte `end`.
fn members(c: &Compiled, path: &str, end: usize) -> Vec<Value> {
    let Some(end) = global(c, path, end) else {
        return Vec::new();
    };
    let found = c
        .expr_types
        .iter()
        .filter(|((_, e), _)| *e == end)
        .min_by_key(|((s, e), _)| e - s);
    let Some((_, ty)) = found else {
        return Vec::new();
    };
    let ty = match ty {
        Ty::Result(ok, _) => ok.as_ref(),
        t => t,
    };
    let Ty::Adt(def, _) = ty else {
        let methods = kavach_checker::builtin_methods(ty, &c.resolution);
        let head = crate::builtins::head(ty);
        return (methods.into_iter())
            .map(|m| {
                let mut i = item(m, METHOD);
                let found = head.and_then(|h| kavach_kir::catalog::builtin(h, m));
                if let Some(b) = found {
                    i["detail"] = crate::builtins::signature(b).into();
                }
                i
            })
            .collect();
    };
    let mut out: Vec<Value> = c
        .field_types
        .iter()
        .filter(|((d, _), _)| d == def)
        .map(|((_, name), ty)| {
            let mut i = item(name, FIELD);
            i["detail"] = crate::hover::show(c, ty).into();
            i
        })
        .collect();
    out.sort_by(|a, b| a["label"].as_str().cmp(&b["label"].as_str()));
    let declared = c.resolution.defs[*def].span.map(|s| s.start);
    let has_self = |f: &FnDecl| f.params.first().is_some_and(|p| p.ty.is_none());
    for i in &c.file.items {
        let methods = match &i.kind {
            ItemKind::Type(t) if Some(t.name.span.start) == declared => match &t.body {
                TypeBody::Record(r) => &r.methods,
                TypeBody::Union(_) | TypeBody::Alias(_) => continue,
            },
            ItemKind::Extend(e) => match &e.target.kind {
                TypeKind::Named { path, .. }
                    if c.resolution.uses.get(&path.segments[0].span.start) == Some(def) =>
                {
                    &e.methods
                }
                _ => continue,
            },
            _ => continue,
        };
        for m in methods {
            if let ItemKind::Fn(f) = &m.kind
                && has_self(f)
            {
                let mut i = item(&f.name.name, METHOD);
                let sig = &c.src[f.name.span.start as usize..];
                let end = f.body.as_ref().map_or(m.span.end, |b| b.span.start);
                let sig = &sig[..(end - f.name.span.start) as usize];
                i["detail"] = sig.split_whitespace().collect::<Vec<_>>().join(" ").into();
                if !m.docs.is_empty() {
                    let docs = m.docs.join("\n");
                    i["documentation"] = json!({"kind": "markdown", "value": docs});
                }
                out.push(i);
            }
        }
    }
    out
}

/// The names in scope at byte `at` of the file at `path`.
fn names(c: &Compiled, path: &str, at: usize) -> Vec<Value> {
    let Some(at) = global(c, path, at) else {
        return Vec::new();
    };
    // The innermost function around the cursor, for its parameters and
    // locals.
    let mut around = None;
    let mut visit = |items: &[kavach_ast::Item]| {
        for i in items {
            if let ItemKind::Fn(_) = &i.kind
                && i.span.start <= at
                && at <= i.span.end
            {
                around = Some(i.span);
            }
        }
    };
    visit(&c.file.items);
    for i in &c.file.items {
        match &i.kind {
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    visit(&r.methods);
                }
            }
            ItemKind::Extend(e) => visit(&e.methods),
            ItemKind::Capability(c) => visit(&c.methods),
            _ => {}
        }
    }
    // Methods are reached through a value (`members`), not by name.
    let in_types: Vec<_> = c
        .file
        .items
        .iter()
        .filter(|i| matches!(i.kind, ItemKind::Type(_) | ItemKind::Extend(_)))
        .map(|i| i.span)
        .collect();
    let is_method = |s: kavach_ast::Span| {
        in_types
            .iter()
            .any(|t| t.start <= s.start && s.end <= t.end)
    };
    // The module around the cursor, and the names it brings in.
    let module = c.resolution.module_at(at);
    let imported = imports::imported(c, module);
    // Kavach's `Task` where this file has a type `Task` (spec 1.15).
    let hidden = |built_in: usize| {
        let here = |d: usize| {
            let at = c.resolution.defs[d]
                .span
                .map(|s| c.resolution.module_at(s.start));
            at == Some(module) || imported.contains(&d)
        };
        (c.resolution.hides.iter()).any(|(own, b)| *b == built_in && here(*own))
    };
    let index = Index::new(c);
    let mut out = Vec::new();
    for (id, d) in c.resolution.defs.iter().enumerate() {
        let kind = match d.kind {
            DefKind::Param | DefKind::Local { .. } if !c.resolution.module_consts.contains(&id) => {
                let inside = d
                    .span
                    .zip(around)
                    .is_some_and(|(s, f)| f.start <= s.start && s.start < at);
                if !inside {
                    continue;
                }
                VARIABLE
            }
            DefKind::Builtin if hidden(id) => continue,
            DefKind::Builtin => match d.name.chars().next() {
                Some(c) if c.is_uppercase() => CLASS,
                _ => FUNCTION,
            },
            _ if !d.span.is_some_and(|s| c.is_own(s.start)) => continue,
            DefKind::Fn if d.span.is_some_and(is_method) => continue,
            // Another module's names, unless this one brings them in.
            _ if d
                .span
                .is_some_and(|s| c.resolution.module_at(s.start) != module)
                && !imported.contains(&id) =>
            {
                continue;
            }
            k => match kind_of(k) {
                Some(kind) => kind,
                None => continue,
            },
        };
        out.push(described(c, &index, id, kind));
    }
    out
}
