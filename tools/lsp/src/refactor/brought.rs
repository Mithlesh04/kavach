// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the `use`s of a file bring in, one by one (spec 10.2, 13.13).

use super::shifted::{Edit, Edits};
use kavach_ast::{Ident, Item, ItemKind, UseDecl};
use kavach_driver::Compiled;
use kavach_resolver::DefId;
use std::ops::Range;

/// One name a `use` brings in.
pub(super) struct Brought {
    /// The name the file has for it.
    pub local: String,
    /// The module it is, or is of, as the `use` writes it.
    written: String,
    /// The module's full name.
    pub module: String,
    /// Its own name, for one of a module's.
    pub name: String,
    pub is_module: bool,
    /// What it names; `None` for what only the runtime has.
    pub def: Option<DefId>,
    /// Whether it is all its `use` brings in.
    pub alone: bool,
    /// `pub ` or `pub(out) ` before the `use`.
    pub public: String,
    /// The bytes of the whole `use`.
    pub whole: Range<usize>,
    /// The names in its list, and where each is.
    list: Vec<Ident>,
    /// Those of the module's path.
    path: Range<usize>,
}

impl Brought {
    /// Whether `other` brings in the same thing by the same name.
    pub fn same(&self, other: &Brought) -> bool {
        (&self.local, &self.module, &self.name) == (&other.local, &other.module, &other.name)
    }

    /// The `use` that brings in this alone.
    pub fn line(&self) -> String {
        let last = self.module.rsplit('.').next().unwrap_or(&self.module);
        match (self.is_module, self.local == self.name, self.local == last) {
            (true, _, true) => format!("use {}", self.module),
            (true, ..) => format!("use {} as {}", self.module, self.local),
            (false, true, _) => format!("use {}.{{{}}}", self.module, self.name),
            (false, ..) => format!("use {}.{} as {}", self.module, self.name, self.local),
        }
    }

    /// Names the module `new` in its `use` instead.
    pub fn name_module(&self, c: &Compiled, new: &str, edits: &mut Edits) {
        if self.written != new {
            let none = Some((usize::MAX, 0));
            Edit::add(edits, c, self.path.clone(), new.to_string(), none);
        }
    }
}

/// Takes `gone` out of their `use`s, and each `use` that is left with no
/// name out of its file.
pub(super) fn remove(c: &Compiled, gone: &[&Brought], edits: &mut Edits) {
    for (i, b) in gone.iter().enumerate() {
        if gone[..i].iter().any(|o| o.whole == b.whole) {
            continue;
        }
        let goes = |name: &&Ident| (gone.iter()).any(|g| g.whole == b.whole && g.name == name.name);
        let kept: Vec<&str> = (b.list.iter().filter(|n| !goes(n)))
            .map(|n| n.name.as_str())
            .collect();
        let none = Some((usize::MAX, 0));
        match (&kept[..], b.list.first(), b.list.last()) {
            ([_, ..], Some(first), Some(last)) => {
                let list = first.span.start as usize..last.span.end as usize;
                Edit::add(edits, c, list, kept.join(", "), none);
            }
            _ => Edit::add(edits, c, whole_lines(&c.src, &b.whole), String::new(), none),
        }
    }
}

/// The lines of the `use` at `at`, with the blank line after it when one is
/// before it too, or nothing is.
fn whole_lines(src: &str, at: &Range<usize>) -> Range<usize> {
    let blank = |from: usize| {
        let rest = &src[from..];
        let end = rest.find('\n').filter(|i| rest[..*i].trim().is_empty());
        end.map(|i| from + i + 1)
    };
    let Some(end) = blank(at.end) else {
        return at.clone();
    };
    let above = src[..at.start].trim_end_matches([' ', '\t', '\r', '\n']);
    let lines = src[above.len()..at.start].matches('\n').count();
    match blank(end) {
        Some(after) if lines != 1 => at.start..after,
        _ => at.start..end,
    }
}

/// What the `use`s in the bytes `file` bring in.
pub(super) fn brought(c: &Compiled, file: Range<usize>) -> Vec<Brought> {
    let mut out = Vec::new();
    for item in &c.file.items {
        if let (true, ItemKind::Use(u)) = (file.contains(&(item.span.start as usize)), &item.kind) {
            of_use(c, item, u, &mut out);
        }
    }
    out
}

fn of_use(c: &Compiled, item: &Item, u: &UseDecl, out: &mut Vec<Brought>) {
    let res = &c.resolution;
    let segs = &u.path.segments;
    let current = res.module_at(item.span.start);
    let text = |segs: &[Ident]| {
        let names: Vec<&str> = segs.iter().map(|s| s.name.as_str()).collect();
        names.join(".")
    };
    let whole = res.module_named(current, segs).is_some()
        // A standard module that only the runtime has.
        || segs[0].name == "std" && segs.len() == 2;
    let length = if whole { segs.len() } else { segs.len() - 1 };
    let Some(last) = segs[..length].last() else {
        return;
    };
    let module = match res.module_named(current, &segs[..length]) {
        Some(m) => res.modules[m].name.clone(),
        None => text(&segs[..length]),
    };
    let start = item.span.start as usize;
    let public = match (item.is_pub, item.is_out) {
        (_, true) => "pub(out) ",
        (true, _) => "pub ",
        _ => "",
    };
    let end = start + c.src[start..item.span.end as usize].trim_end().len();
    let one = |local: &Ident, name: &Ident, is_module: bool, alone: bool| {
        let bound = |d: &kavach_resolver::Def| d.span == Some(local.span);
        let def = match is_module {
            true => res.defs.iter().position(bound),
            false => res.uses.get(&name.span.start).copied(),
        };
        Brought {
            local: local.name.clone(),
            written: text(&segs[..length]),
            module: module.clone(),
            name: if is_module {
                String::new()
            } else {
                name.name.clone()
            },
            is_module,
            def,
            alone,
            public: public.to_string(),
            whole: start..end,
            list: u.names.clone(),
            path: segs[0].span.start as usize..last.span.end as usize,
        }
    };
    if !u.names.is_empty() {
        out.extend(u.names.iter().map(|n| one(n, n, false, u.names.len() == 1)));
    } else if let Some(name) = segs.last() {
        out.push(one(u.alias.as_ref().unwrap_or(name), name, whole, true));
    }
}

/// Where the file of `b` writes the name it brings in, its `use`s left out.
pub(super) fn uses_of(c: &Compiled, b: &Brought) -> Vec<u32> {
    // A module and its tests share their `use`s (spec 11.8).
    let res = &c.resolution;
    let m = &res.modules[res.module_at(b.whole.start as u32)];
    let (text, base) = (&c.src[m.start as usize..m.end as usize], m.start);
    let tokens = kavach_lexer::lex(text).tokens;
    let uses = (c.file.items.iter()).filter(|i| matches!(i.kind, ItemKind::Use(_)));
    let is = |t: &&kavach_lexer::Token| {
        t.kind == kavach_lexer::TokenKind::Ident && t.span.text(text) == b.local
    };
    (tokens.iter().filter(is))
        .map(|t| t.span.start + base)
        .filter(|at| {
            !uses
                .clone()
                .any(|i| (i.span.start..i.span.end).contains(at))
        })
        .collect()
}
