// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Go to definition, references, the "N uses" above declarations, and
//! links on embedded paths. All come from the compile that gives the
//! diagnostics: the resolver's definition of every name, and the modules
//! of the program.

use crate::position::{offset, position};
use kavach_ast::ItemKind;
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind, Module};
use serde_json::{Value, json};

/// A place in a file: its path and an LSP range.
pub(crate) type Place = (String, Value);

/// Where `at` (an LSP position in `text`, the file at `path`) is in the
/// compiled program's combined source.
pub(crate) fn global(c: &Compiled, path: &str, text: &str, at: &Value) -> Option<u32> {
    let file = c.files.iter().find(|f| same_file(&f.path, path))?;
    Some(file.start + offset(text, at) as u32)
}

pub(crate) fn same_file(a: &str, b: &str) -> bool {
    a == b
        || may_be_same(a, b)
            && match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
                (Ok(x), Ok(y)) => x == y,
                _ => false,
            }
}

/// Whether two paths end in the same name, so that the disk must say if
/// they are one file: asking it for each file of a big workspace is slow.
/// Windows has short names too, `LONGNA~1.KAV`.
fn may_be_same(a: &str, b: &str) -> bool {
    let name = |path: &str| path.rsplit(['/', '\\']).next().map(str::to_lowercase);
    name(a) == name(b) || a.contains('~') || b.contains('~')
}

/// The file holding byte `at` of the combined source, and `at` within it.
pub(crate) fn local(c: &Compiled, at: u32) -> Option<(&str, u32)> {
    let file = c.files.iter().rev().find(|f| f.start <= at)?;
    Some((file.path.as_str(), at - file.start))
}

/// The text of the file holding byte `at`, and where it starts.
pub(crate) fn file_text(c: &Compiled, at: u32) -> (&str, u32) {
    let i = c.files.partition_point(|f| f.start <= at).saturating_sub(1);
    let start = c.files.get(i).map_or(0, |f| f.start);
    let end = c.files.get(i + 1).map_or(c.src.len() as u32, |f| f.start);
    (&c.src[start as usize..end as usize], start)
}

/// Bytes `start..end` of the combined source, as a file and an LSP range.
pub(crate) fn place(c: &Compiled, start: u32, end: u32) -> Option<Place> {
    let (file, _) = local(c, start)?;
    let (text, from) = file_text(c, start);
    let range = json!({
        "start": position(text, (start - from) as usize),
        "end": position(text, (end - from) as usize),
    });
    Some((file.to_string(), range))
}

/// The definition of the name at byte `at`, used or declared there, and
/// where the name starts.
pub(crate) fn def_at(c: &Compiled, at: u32) -> Option<(DefId, u32)> {
    let res = &c.resolution;
    let used = res.uses.iter().find(|(start, def)| {
        let len = res.defs[**def].name.len() as u32;
        **start <= at && at < **start + len.max(1)
    });
    if let Some((start, def)) = used {
        return Some((*def, *start));
    }
    let declared = res.defs.iter().position(|d| {
        d.span
            .is_some_and(|s| s.start <= at && at < s.end && d.kind != DefKind::Builtin)
    })?;
    Some((declared, res.defs[declared].span?.start))
}

/// `textDocument/definition`: where the name under the cursor is
/// declared. A module goes to its file; a folder in a `use` path, to
/// every module in it. The standard library's files are opened from
/// disk (`std_file`). Nothing for built-ins.
pub fn definition(c: &Compiled, path: &str, text: &str, at: &Value) -> Vec<Place> {
    let Some(at) = global(c, path, text, at) else {
        return Vec::new();
    };
    if let Some(found) = use_path(c, at) {
        return found;
    }
    let Some((def, _)) = def_at(c, at) else {
        return Vec::new();
    };
    let res = &c.resolution;
    if res.defs[def].kind == DefKind::Module {
        let module = res.module_defs.get(&def).map(|&m| &res.modules[m]);
        return module.and_then(|m| module_file(c, m)).into_iter().collect();
    }
    let Some(span) = res.defs[def].span else {
        return Vec::new();
    };
    let found = place(c, span.start, span.end);
    found
        .and_then(|(file, range)| Some((on_disk(c, &file)?, range)))
        .into_iter()
        .collect()
}

/// A file of the program as a path on disk: a standard library file,
/// which the compiler names `std/time.kav`, by `std_file`.
fn on_disk(c: &Compiled, file: &str) -> Option<String> {
    match file.starts_with("std/") {
        true => std_file(c, file),
        false => Some(file.to_string()),
    }
}

/// Standard library file `std/time.kav` on disk: the repository's
/// `stdlib/time/time.kav` when this is a debug build from a checkout
/// that holds it unchanged (a release names no folder of the machine
/// that built it); else the text the compiler holds, written
/// once, read-only, to the temp folder.
fn std_file(c: &Compiled, file: &str) -> Option<String> {
    let start = c.files.iter().find(|f| f.path == file)?.start;
    let (text, _) = file_text(c, start);
    #[cfg(debug_assertions)]
    {
        let rel = file.strip_prefix("std/")?;
        let (folder, name) = match rel.split_once('/') {
            Some((folder, _)) => (folder, &rel[folder.len() + 1..]),
            None => (rel.trim_end_matches(".kav"), rel),
        };
        let plain = |t: &str| t.replace("\r\n", "\n").trim_end().to_string();
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)?;
        let checkout = repo.join("stdlib").join(folder).join(name);
        if std::fs::read_to_string(&checkout).is_ok_and(|t| plain(&t) == plain(text)) {
            return Some(checkout.to_string_lossy().into_owned());
        }
    }
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hash);
    let dir = std::env::temp_dir().join(format!("kavach-std-{:x}", hash.finish()));
    let copy = dir.join(file);
    if !copy.exists() {
        std::fs::create_dir_all(copy.parent()?).ok()?;
        std::fs::write(&copy, text).ok()?;
        let mut read_only = std::fs::metadata(&copy).ok()?.permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(&copy, read_only).ok()?;
    }
    Some(copy.to_string_lossy().into_owned())
}

/// The start of a module's file.
fn module_file(c: &Compiled, m: &Module) -> Option<Place> {
    let file = c.files.iter().find(|f| f.start == m.start)?;
    let start = json!({"line": 0, "character": 0});
    Some((
        on_disk(c, &file.path)?,
        json!({"start": start, "end": start}),
    ))
}

/// Byte `at` is in a `use` path: the module a part names, or the modules
/// in the folder it names. `None` when it names neither (a module's item,
/// found as any other name).
fn use_path(c: &Compiled, at: u32) -> Option<Vec<Place>> {
    for item in &c.file.items {
        let ItemKind::Use(u) = &item.kind else {
            continue;
        };
        let segs = &u.path.segments;
        let Some(i) = segs
            .iter()
            .position(|s| s.span.start <= at && at < s.span.end)
        else {
            continue;
        };
        let name: Vec<&str> = segs[..=i].iter().map(|s| s.name.as_str()).collect();
        let name = name.join(".");
        let modules = &c.resolution.modules;
        if let Some(m) = modules.iter().find(|m| m.name == name) {
            return Some(module_file(c, m).into_iter().collect());
        }
        let folder = format!("{name}.");
        let inside: Vec<Place> = (modules.iter())
            .filter(|m| m.name.starts_with(&folder))
            .filter_map(|m| module_file(c, m))
            .collect();
        return (!inside.is_empty()).then_some(inside);
    }
    None
}

/// The places that use definition `def`, in source order.
pub(crate) fn uses_of(c: &Compiled, def: DefId) -> Vec<u32> {
    let mut at: Vec<u32> = (c.resolution.uses.iter())
        .filter(|(_, d)| **d == def)
        .map(|(start, _)| *start)
        .collect();
    at.sort_unstable();
    at
}

/// `textDocument/references`: every use of the name under the cursor,
/// and its declaration when `declaration` says.
pub fn references(
    c: &Compiled,
    path: &str,
    text: &str,
    at: &Value,
    declaration: bool,
) -> Vec<Place> {
    let Some((def, _)) = global(c, path, text, at).and_then(|at| def_at(c, at)) else {
        return Vec::new();
    };
    let d = &c.resolution.defs[def];
    let len = d.name.len() as u32;
    let declared = d.span.filter(|_| declaration).map(|s| s.start);
    (declared.into_iter().chain(uses_of(c, def)))
        .filter_map(|start| place(c, start, start + len))
        .collect()
}

/// `textDocument/codeLens`: "N uses" above each declaration of the file
/// at `path`, and "▶ Run" above `fn main`, each `example` and each `test`
/// block (spec 10.9).
pub fn lenses(c: &Compiled, path: &str) -> Vec<Value> {
    let Some(file) = c.files.iter().find(|f| same_file(&f.path, path)) else {
        return Vec::new();
    };
    let (text, from) = file_text(c, file.start);
    let end = from + text.len() as u32;
    let res = &c.resolution;
    let mut out = Vec::new();
    for (def, d) in res.defs.iter().enumerate() {
        let Some(span) = d.span.filter(|s| from <= s.start && s.start < end) else {
            continue;
        };
        let top = matches!(
            d.kind,
            DefKind::Fn
                | DefKind::Type
                | DefKind::Interface
                | DefKind::Capability
                | DefKind::Agent
                | DefKind::Literal
        ) || res.module_consts.contains(&def);
        if !top {
            continue;
        }
        let n = uses_of(c, def).len();
        let title = if n == 1 {
            "1 use".into()
        } else {
            format!("{n} uses")
        };
        if let Some((_, range)) = place(c, span.start, span.end) {
            out.push(json!({"range": range, "command": {"title": title, "command": ""}}));
        }
    }
    out.extend(crate::run_lenses::run_lenses(c, path, from, end));
    out
}

/// `textDocument/documentLink`: each embedded path of the file at
/// `path`, a link to the file or folder it names (spec 10.16).
pub fn links(c: &Compiled, path: &str) -> Vec<Value> {
    (c.embed_links.iter())
        .filter_map(|(span, target)| {
            let (file, range) = place(c, span.start, span.end)?;
            same_file(&file, path).then(|| {
                let target = crate::uri::from_path(&target.to_string_lossy());
                json!({"range": range, "target": target})
            })
        })
        .collect()
}
