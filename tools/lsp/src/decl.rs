// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Declarations as written, for hover and completion: a function's
//! signature, a type's declaration (or its first line, when it is long),
//! their `///` docs and contracts, the module they are in, and a link to
//! where they are declared.

use kavach_ast::{Ident, Item, ItemKind, TypeBody};
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

/// A declaration longer than this many lines is shown by its first line.
const LONG: usize = 12;

/// The docs site's standard library pages.
const STD_DOCS: &str = "https://kavachlang.com/docs/std";

/// Every declaration's item, by where its name starts.
pub(crate) struct Index<'c>(HashMap<u32, &'c Item>);

impl<'c> Index<'c> {
    pub(crate) fn new(c: &'c Compiled) -> Self {
        let mut map = HashMap::new();
        add(&c.file.items, &mut map);
        Index(map)
    }

    /// The item declaring the name that starts at `at`.
    pub(crate) fn item(&self, at: u32) -> Option<&'c Item> {
        self.0.get(&at).copied()
    }

    /// Every function and method: where its name starts, and its item.
    pub(crate) fn fns(&self) -> impl Iterator<Item = (u32, &'c Item)> + '_ {
        (self.0.iter())
            .filter(|(_, i)| matches!(i.kind, ItemKind::Fn(_)))
            .map(|(at, i)| (*at, *i))
    }
}

fn add<'c>(items: &'c [Item], map: &mut HashMap<u32, &'c Item>) {
    for i in items {
        let (name, inner): (Option<&Ident>, &[Item]) = match &i.kind {
            ItemKind::Fn(f) => (Some(&f.name), &[]),
            ItemKind::Type(t) => match &t.body {
                TypeBody::Record(r) => (Some(&t.name), &r.methods),
                _ => (Some(&t.name), &[]),
            },
            ItemKind::Interface(x) => (Some(&x.name), &x.methods),
            ItemKind::Capability(x) => (Some(&x.name), &x.methods),
            ItemKind::Extend(e) => (None, &e.methods),
            ItemKind::Agent(a) => (Some(&a.name), &[]),
            ItemKind::Literal(l) => (Some(&l.name), &[]),
            ItemKind::Stmt(s) => (kavach_resolver::module_const(s), &[]),
            ItemKind::Use(_) | ItemKind::Test(_) => (None, &[]),
        };
        if let Some(n) = name {
            map.insert(n.span.start, i);
        }
        add(inner, map);
    }
}

/// A declaration as written.
pub(crate) struct Shown {
    /// A function's signature; a type's whole declaration, or its first
    /// line when it is long; a constant's statement.
    pub(crate) code: String,
    /// Its `///` lines.
    pub(crate) docs: String,
    /// A function's `require`, `ensure` and `example` lines; a long
    /// type's `invariant`s.
    pub(crate) contracts: Vec<String>,
}

/// How definition `def` was declared, if it is a function, a type (a
/// variant shows its union), an interface, a capability, an agent, a
/// literal tag or a module constant of the program's source.
pub(crate) fn shown(c: &Compiled, index: &Index, def: DefId) -> Option<Shown> {
    let res = &c.resolution;
    let def = match res.defs[def].kind {
        DefKind::Variant { of } => of,
        _ => def,
    };
    let d = &res.defs[def];
    let kinds = matches!(
        d.kind,
        DefKind::Fn
            | DefKind::Type
            | DefKind::Interface
            | DefKind::Capability
            | DefKind::Agent
            | DefKind::Literal
    );
    if !kinds && !res.module_consts.contains(&def) {
        return None;
    }
    let item = index.item(d.span?.start)?;
    let from = line_start(&c.src, d.span?.start);
    let (code, contracts) = match &item.kind {
        ItemKind::Fn(f) => {
            let end = f.body.as_ref().map_or(item.span.end, |b| b.span.start);
            signature(&c.src[from..end as usize])
        }
        _ => declaration(&c.src[from..item.span.end as usize]),
    };
    Some(Shown {
        code,
        docs: item.docs.join("\n"),
        contracts,
    })
}

fn line_start(src: &str, at: u32) -> usize {
    src[..at as usize].rfind('\n').map_or(0, |i| i + 1)
}

/// A function up to its body: the signature, then its contracts and
/// examples, comments left out.
fn signature(text: &str) -> (String, Vec<String>) {
    let mut code = Vec::new();
    let mut contracts = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        let word = t.split(|c: char| !c.is_alphanumeric()).next();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        if !contracts.is_empty() || matches!(word, Some("require" | "ensure" | "example")) {
            contracts.push(t.to_string());
        } else {
            code.push(line.trim_end());
        }
    }
    (code.join("\n").trim().to_string(), contracts)
}

/// A whole declaration when short; else its first line, and its
/// `invariant`s.
fn declaration(text: &str) -> (String, Vec<String>) {
    let text = text.trim_end();
    if text.lines().count() <= LONG {
        return (text.to_string(), Vec::new());
    }
    let first = text.lines().next().unwrap_or("").trim_end();
    let code = match first.ends_with('{') {
        true => format!("{first}\n    …\n}}"),
        false => format!("{first} …"),
    };
    let invariants = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("invariant"))
        .map(str::to_string)
        .collect();
    (code, invariants)
}

/// The module holding byte `at` of the combined source.
pub(crate) fn module_of(c: &Compiled, at: u32) -> &str {
    let m = c.resolution.module_at(at);
    c.resolution.modules.get(m).map_or("", |m| m.name.as_str())
}

/// A Markdown link to where definition `def` is declared: its file and
/// line for the program's code and its packages; the docs site's page for
/// the standard library and the built-ins.
pub(crate) fn link(c: &Compiled, def: DefId) -> Option<String> {
    let d = &c.resolution.defs[def];
    let Some(span) = d.span else {
        let all = format!("{STD_DOCS}/all-modules/");
        return (d.kind == DefKind::Builtin).then(|| format!("[built in]({all})"));
    };
    let module = module_of(c, span.start);
    if module.starts_with("std.") {
        let anchor: String = format!("{module}-{}", d.name)
            .to_lowercase()
            .split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        return Some(format!("[{module}]({}#{anchor})", std_page(module)));
    }
    let (file, _) = crate::navigate::local(c, span.start)?;
    let line = c.line_of(span.start) - c.files.iter().find(|f| f.path == file)?.first_line + 1;
    let name = std::path::Path::new(file).file_name()?.to_string_lossy();
    Some(format!(
        "[{name}:{line}]({}#L{line})",
        crate::uri::from_path(file)
    ))
}

/// The docs site's page of standard library module `module` (`std.fs`):
/// one page per module, two pages shared by two modules each.
pub(crate) fn std_page(module: &str) -> String {
    let first = module.trim_start_matches("std.").split('.').next();
    let page = match first.unwrap_or("") {
        "io" | "cli" => "std-io-and-std-cli".to_string(),
        "text" | "collections" => "std-text-and-std-collections".to_string(),
        "" => "all-modules".to_string(),
        m => format!("std-{m}"),
    };
    format!("{STD_DOCS}/{page}/")
}

#[cfg(test)]
mod tests {
    /// A signature stops before the contracts; comments are left out.
    #[test]
    fn a_signature_and_its_contracts() {
        let text = "pub fn withdraw(a: Int) -> Int ! BankError\n    require a > 0\n    // a case\n    example withdraw(5) == 5\n";
        let (code, contracts) = super::signature(text);
        assert_eq!(code, "pub fn withdraw(a: Int) -> Int ! BankError");
        assert_eq!(contracts, ["require a > 0", "example withdraw(5) == 5"]);
    }

    #[test]
    fn std_pages() {
        let page = super::std_page;
        assert_eq!(page("std.fs"), "https://kavachlang.com/docs/std/std-fs/");
        assert!(page("std.cli").ends_with("/std-io-and-std-cli/"));
        assert!(page("std.collections").ends_with("/std-text-and-std-collections/"));
    }
}
