// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a project's settings say once files move (spec 13.13): the paths
//! and modules `kavach.toml` names, and the options read from it.

use crate::toml_names::names;
use crate::{Layout, Options};
use std::path::{Component, Path, PathBuf};

/// Files and folders that get another path, and the modules they are.
#[derive(Clone, Debug, Default)]
pub struct Moves {
    /// Old and new, as `real_path` gives them.
    pub paths: Vec<(PathBuf, PathBuf)>,
    /// Old and new names, in their own package.
    pub modules: Vec<(String, String)>,
}

/// `path` as the system names it, links followed; of a file that isn't
/// there, the folders that are.
pub fn real_path(path: &Path) -> PathBuf {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for there in full.ancestors() {
        if let Ok(real) = std::fs::canonicalize(there) {
            let rest = full.strip_prefix(there).unwrap_or(Path::new(""));
            // `join` of nothing would end it with a `/`.
            return rest.components().fold(real, |mut out, part| {
                match part {
                    Component::ParentDir => drop(out.pop()),
                    part => out.push(part),
                }
                out
            });
        }
    }
    full
}

impl Moves {
    /// The new path of the file or folder at `path`, if it moves.
    pub fn path(&self, path: &Path) -> Option<PathBuf> {
        let real = real_path(path);
        self.paths.iter().find_map(|(from, to)| {
            let below = real.strip_prefix(from).ok()?;
            Some(
                below
                    .components()
                    .fold(to.clone(), |at, part| at.join(part)),
            )
        })
    }

    /// The new path of `name`, a path from `root` with `/`.
    fn named(&self, root: &Path, name: &str) -> Option<String> {
        let to = self.path(&root.join(name))?;
        let below = to.strip_prefix(real_path(root)).ok()?.to_string_lossy();
        Some(below.replace('\\', "/"))
    }

    /// The new name of `name`, a part of `[architecture]` (spec 12.4): a
    /// folder, or a module's file without its `.kav`.
    fn part(&self, root: &Path, source: &Path, name: &str) -> Option<String> {
        let plain = name.trim_end_matches('/');
        [root, source].iter().find_map(|top| {
            let file = top.join(plain).with_extension("kav");
            // A name that is a folder's and a module's stays the other's.
            let folder = top.join(plain);
            let to = match (self.path(&folder), self.path(&file)) {
                (Some(to), _) if folder.is_dir() => to,
                (_, Some(to)) if file.is_file() && !folder.is_dir() => {
                    match plain.ends_with(".kav") {
                        true => to,
                        false => to.with_extension(""),
                    }
                }
                _ => return None,
            };
            // From the same folder as before, where it can be.
            [*top, source, root].iter().find_map(|top| {
                let below = to.strip_prefix(real_path(top)).ok()?;
                Some(below.to_string_lossy().replace('\\', "/"))
            })
        })
    }

    /// The `kavach.toml` at `root`, whose text is `text`, with each path
    /// and module that moves written the new way.
    pub fn settings(&self, root: &Path, text: &str) -> String {
        let source = Layout::of(root).map_or_else(|_| root.join("src"), |l| l.source);
        let mut out = text.to_string();
        for n in names(text).iter().rev() {
            let path: Vec<&str> = n.path.iter().map(String::as_str).collect();
            let new = match (&path[..], n.is_key) {
                (["architecture", "layers"], false)
                | (["architecture", "modules", _], true)
                | (["architecture", "modules", _, "may_use"], false) => {
                    self.part(root, &source, &n.text)
                }
                (["limits", "files", _] | ["c", "flags", _], true)
                | (
                    ["limits", "include" | "exclude"]
                    | ["build", "icon"]
                    | ["board", "linker_script"]
                    | ["c", "sources" | "includes"]
                    | ["c", "libraries", _]
                    | ["env" | "log", "file"]
                    | ["agents", "folder"],
                    false,
                ) => self.pattern(root, &n.text),
                (["log", "levels", _], true) => self.module(&n.text),
                _ => None,
            };
            let Some(new) = new.filter(|new| *new != n.text) else {
                continue;
            };
            let bare = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
            let quoted = text[n.at.clone()].starts_with(['"', '\'']);
            let new = match n.is_key && !quoted && new.chars().all(bare) {
                true => new,
                false => toml::Value::from(new).to_string(),
            };
            out.replace_range(n.at.clone(), &new);
        }
        out
    }

    /// The new way to write `name`: a path from `root`, or a pattern that
    /// starts with one, `billing/**`.
    fn pattern(&self, root: &Path, name: &str) -> Option<String> {
        let fixed = (name.find(['*', '?'])).map(|star| name[..star].rfind('/').unwrap_or(0));
        let (path, rest) = name.split_at(fixed.unwrap_or(name.len()));
        if path.is_empty() {
            return None;
        }
        Some(self.named(root, path)? + rest)
    }

    /// The new name of `name`, a module or what one declares.
    fn module(&self, name: &str) -> Option<String> {
        self.modules.iter().find_map(|(old, new)| {
            let rest = name.strip_prefix(old.as_str())?;
            // `billing.invoice` is no part of the file `billing.kav`.
            let declared = rest.strip_prefix('.').is_some_and(|d| !d.contains('.'));
            let whole = self.modules.iter().any(|(old, _)| old == name);
            (rest.is_empty() || (declared && !whole)).then(|| format!("{new}{rest}"))
        })
    }

    /// `options`, read before the files move, as `kavach.toml` will say.
    pub fn options(&self, options: &Options) -> Options {
        let mut out = options.clone();
        for rules in &mut out.architecture {
            rules.rename(|root, source, name| self.part(root, source, name));
        }
        if let Some(root) = out.limits.root.clone() {
            let limits = &mut out.limits;
            let new = |name: &String| self.pattern(&root, name).unwrap_or_else(|| name.clone());
            limits.files = limits.files.iter().map(|(f, n)| (new(f), *n)).collect();
            limits.include = limits.include.iter().map(new).collect();
            limits.exclude = limits.exclude.iter().map(new).collect();
        }
        let level = |name: &String| self.module(name).unwrap_or_else(|| name.clone());
        out.log_levels = out.log_levels.iter().map(level).collect();
        out
    }
}
