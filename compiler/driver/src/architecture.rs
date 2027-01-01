// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[architecture]` (spec 12.4): which parts of a project or a workspace
//! may use which others. A `use` that breaks a rule is a compile error.

use crate::project::Source;
use crate::std_modules::is_builtin;
use crate::{Message, Severity, SourceFile};
use kavach_ast::{Code, Item, ItemKind, Span};
use std::path::{Path, PathBuf};

/// The rules one `kavach.toml` writes down. A part is a folder or a module,
/// named by its path from that file's folder or from its source folder.
#[derive(Clone, Debug, Default)]
pub struct Architecture {
    root: PathBuf,
    source: PathBuf,
    /// The layers: each may use only itself and those after it.
    layers: Vec<String>,
    /// Each part with the only others it may use.
    parts: Vec<(String, Vec<String>)>,
}

/// The rules for the project at `root`: its own, and those of the
/// workspace it is a member of. An error says what a section has wrong.
pub(crate) fn of(root: &Path) -> Result<Vec<Architecture>, String> {
    let home = crate::workspace::home(root);
    let mut out = Vec::new();
    for dir in [root, home.as_path()] {
        let same = out.iter().any(|a: &Architecture| a.root == dir);
        if !same && let Some(rules) = read(dir)? {
            out.push(rules);
        }
    }
    Ok(out)
}

/// The `[architecture]` of the `kavach.toml` in `root`, if it has one.
fn read(root: &Path) -> Result<Option<Architecture>, String> {
    let text = std::fs::read_to_string(root.join("kavach.toml")).unwrap_or_default();
    let table = text.parse::<toml::Table>().unwrap_or_default();
    let Some(section) = table.get("architecture").and_then(|a| a.as_table()) else {
        return Ok(None);
    };
    let source = crate::Layout::of(root)?.source;
    let wrong = |section: &str, key: &str, why: String| {
        let file = crate::relative_path(&root.join("kavach.toml"));
        let place = crate::toml_places::place(root, section, key)
            .or_else(|| crate::toml_places::place(root, section, &format!("\"{key}\"")))
            .unwrap_or_else(|| format!("\n  --> {file}"));
        format!("{why} (spec 12.4){place}")
    };
    // A part must be there, so a misspelt one doesn't guard nothing.
    let there = |name: &str| {
        let name = name.trim_end_matches('/');
        let found = [root, &source].iter().any(|top| {
            let path = top.join(name);
            !name.is_empty() && (path.is_dir() || path.with_extension("kav").is_file())
        });
        found.then(|| name.to_string())
    };
    let missing = |name: &str| {
        format!("[architecture] names `{name}`, and there is no such folder or module")
    };
    // The names in `value`, a list of texts.
    let names = |section: &str, key: &str, value: &toml::Value| {
        let list = value.as_array().map(|l| l.iter().map(toml::Value::as_str));
        let Some(list) = list.and_then(|l| l.collect::<Option<Vec<_>>>()) else {
            let why = format!("`{key}` in [{section}] is a list of folders, like [\"libs\"]");
            return Err(wrong(section, key, why));
        };
        let mut out = Vec::new();
        for name in list {
            match there(name) {
                Some(name) => out.push(name),
                None => return Err(wrong(section, key, missing(name))),
            }
        }
        Ok(out)
    };
    const PARTS: &str = "architecture.modules";
    let mut out = Architecture {
        root: root.to_path_buf(),
        source: source.clone(),
        ..Architecture::default()
    };
    for (key, value) in section {
        match (key.as_str(), value.as_table()) {
            ("layers", _) => out.layers = names("architecture", key, value)?,
            ("modules", Some(parts)) => {
                for (part, rules) in parts {
                    let Some(name) = there(part) else {
                        return Err(wrong(PARTS, part, missing(part)));
                    };
                    let rules = rules.as_table().filter(|r| r.len() == 1);
                    let Some(may) = rules.and_then(|r| r.get("may_use")) else {
                        let why = format!(
                            "`{part}` in [{PARTS}] takes `may_use` alone: {{ may_use = [\"libs\"] }}"
                        );
                        return Err(wrong(PARTS, part, why));
                    };
                    out.parts.push((name, names(PARTS, part, may)?));
                }
            }
            _ => {
                let why = format!(
                    "unknown key `{key}` in [architecture]: expected `layers` or `modules`"
                );
                return Err(wrong("architecture", key, why));
            }
        }
    }
    Ok(Some(out))
}

impl Architecture {
    /// Gives each part the name `new` has for it, from the folder of the
    /// `kavach.toml`, its source folder and the name now.
    pub(crate) fn rename(&mut self, new: impl Fn(&Path, &Path, &str) -> Option<String>) {
        let parts = self.parts.iter_mut();
        let names = parts.flat_map(|(name, may)| std::iter::once(name).chain(may));
        for name in names.chain(&mut self.layers) {
            if let Some(new) = new(&self.root, &self.source, name) {
                *name = new;
            }
        }
    }

    /// Whether the file at `path` is in the part `name`.
    fn holds(&self, name: &str, path: &Path) -> bool {
        [&self.root, &self.source].iter().any(|top| {
            let part = top.join(name);
            path.starts_with(&part) || path == part.with_extension("kav")
        })
    }

    /// Why the file `from` may not use the file `to`, if it may not.
    fn refuses(&self, from: &Path, to: &Path) -> Option<String> {
        if !to.starts_with(&self.root) {
            return None;
        }
        // The part of `names` a file is in: the innermost one.
        let part = |names: Vec<&String>, path: &Path| -> Option<String> {
            let of = names.into_iter().filter(|n| self.holds(n, path));
            of.max_by_key(|n| n.len()).cloned()
        };
        let layer = |path: &Path| part(self.layers.iter().collect(), path);
        let place = |name: &String| self.layers.iter().position(|l| l == name);
        if let (Some(a), Some(b)) = (layer(from), layer(to))
            && place(&a) > place(&b)
        {
            return Some(format!(
                "the layer `{a}` may not use `{b}`, which comes before it in `layers`"
            ));
        }
        for (name, may) in &self.parts {
            if !self.holds(name, from)
                || self.holds(name, to)
                || may.iter().any(|m| self.holds(m, to))
            {
                continue;
            }
            let named = self.parts.iter().map(|(n, _)| n).collect();
            let to = part(named, to).unwrap_or_else(|| {
                // A file of this package by its module, another member's by
                // its folder.
                let package = crate::root_of(to);
                let rel = match package == self.root {
                    true => to.strip_prefix(&self.source).unwrap_or(to),
                    false => package.strip_prefix(&self.root).unwrap_or(to),
                };
                let rel = rel.with_extension("");
                rel.to_string_lossy().replace('\\', "/")
            });
            let may = match may.is_empty() {
                true => "nothing else".to_string(),
                false => format!("only `{}`", may.join("`, `")),
            };
            return Some(format!(
                "`{name}` may not use `{to}`: its `may_use` allows {may}"
            ));
        }
        None
    }
}

/// An error for each `use` in the program's own files that `rules` refuse.
/// A dependency's files are checked with its own package.
pub(crate) fn check(
    rules: &[Architecture],
    items: &[Item],
    files: &[SourceFile],
    sources: &[Source],
) -> Vec<Message> {
    if rules.is_empty() {
        return Vec::new();
    }
    // A file that is about to be moved isn't there yet.
    let full = |path: &str| crate::real_path(Path::new(path));
    let paths: Vec<Option<PathBuf>> = (sources.iter())
        .map(|s| (!is_builtin(&s.path)).then(|| full(&s.path)))
        .collect();
    let mut out = Vec::new();
    for item in items {
        let ItemKind::Use(u) = &item.kind else {
            continue;
        };
        let at = files.partition_point(|f| f.start <= item.span.start) - 1;
        let Some(from) = paths[at]
            .as_ref()
            .filter(|_| sources[at].package.is_empty())
        else {
            continue;
        };
        let segments: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
        let Some(to) = used(&segments, sources).and_then(|i| paths[i].as_ref()) else {
            continue;
        };
        if let Some(why) = rules.iter().find_map(|r| r.refuses(from, to)) {
            out.push(Message {
                severity: Severity::Error,
                code: Code::WrongPlace.as_str(),
                text: format!("{why} (kavach.toml, [architecture], spec 12.4)"),
                span: Span::new(u.path.span.start as usize, u.path.span.end as usize),
            });
        }
    }
    out
}

/// The file of the module `use a.b` or `use a.b.name` names, in the
/// program's own files or a dependency's.
fn used(path: &[&str], sources: &[Source]) -> Option<usize> {
    let find = |name: &str| {
        (sources.iter()).position(|s| s.module == name && !s.path.ends_with(".test.kav"))
    };
    (1..=path.len())
        .rev()
        .find_map(|n| find(&path[..n].join(".")))
        // `use shapes.circle` inside the package `shapes` itself (10.12).
        .or_else(|| find(&path.get(1..)?.join(".")))
}
