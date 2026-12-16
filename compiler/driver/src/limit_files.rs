// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[limits]` (spec 12.1): its settings, which files they count, and the
//! limit each has.

use crate::embeds::parts_for;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The files counted when `include` is left out.
const EVERY_KAV: &str = "**/*.kav";

/// How strictly a limit is enforced (spec 12.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    #[default]
    Error,
    Warn,
    Off,
}

/// `[limits]` (spec 12.1).
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub file_lines: usize,
    pub fn_lines: usize,
    pub level: Level,
    /// Exceptions: a file (relative to `kavach.toml`) and its own limit.
    pub files: HashMap<String, usize>,
    /// Patterns of the files counted, and of those left out of them.
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    /// The folder `kavach.toml` is in; `None` without one.
    #[serde(skip)]
    pub root: Option<PathBuf>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            file_lines: 500,
            fn_lines: 80,
            level: Level::Error,
            files: HashMap::new(),
            include: vec![EVERY_KAV.into()],
            exclude: Vec::new(),
            root: None,
        }
    }
}

impl Limits {
    /// What a file in no project has: the same numbers, but a long file is
    /// a warning, as it has no `kavach.toml` to allow it (spec 12.1).
    pub fn of_no_project() -> Self {
        Limits {
            level: Level::Warn,
            ..Limits::default()
        }
    }

    /// `path` from the folder `kavach.toml` is in, with `/`, as
    /// `[limits.files]` writes it; `None` in no project.
    pub(crate) fn name_of(&self, path: &str) -> Option<String> {
        let root = self.root.as_ref()?;
        let full = std::fs::canonicalize(path).unwrap_or_else(|_| Path::new(path).to_path_buf());
        let name = full.strip_prefix(root).ok()?;
        Some(name.to_string_lossy().replace('\\', "/"))
    }

    /// The most lines the file at `path` may have: its own limit, or the
    /// project's. `None` for a file that isn't counted.
    pub(crate) fn lines_of(&self, path: &str) -> Option<usize> {
        // Asking the system for the file's name takes time, on each change
        // in an editor: only when a setting names files.
        let usual = self.include == [EVERY_KAV];
        if usual && self.exclude.is_empty() && self.files.is_empty() {
            return Some(self.file_lines);
        }
        match self.name_of(path) {
            Some(name) => self.lines_of_name(&name),
            None => Some(self.file_lines),
        }
    }

    /// As `lines_of`, for a file named from the project's root.
    fn lines_of_name(&self, name: &str) -> Option<usize> {
        let any = |list: &[String]| list.iter().any(|p| matches(p, name));
        (any(&self.include) && !any(&self.exclude))
            .then(|| *self.files.get(name).unwrap_or(&self.file_lines))
    }

    /// Writes each path and pattern the one way `lines_of` compares, from
    /// the root with `/`; an error for one that can't be read so, with
    /// where it is written: the section and the key.
    pub(crate) fn settle(&mut self) -> Result<(), (String, &'static str, String)> {
        let plain = |path: &str, section, key: String| match parts_for(path, "12.1") {
            Ok(parts) => Ok(parts.join("/")),
            Err(why) => Err((why, section, key)),
        };
        for (key, list) in [
            ("include", &mut self.include),
            ("exclude", &mut self.exclude),
        ] {
            for pattern in list {
                *pattern = plain(pattern, "limits", key.to_string())?;
            }
        }
        let files = std::mem::take(&mut self.files);
        for (path, most) in files {
            let name = plain(&path, "limits.files", format!("{path:?}"))?;
            self.files.insert(name, most);
        }
        Ok(())
    }

    /// The files that are no `.kav` files and have more lines than they
    /// may, with their text and the limit of each. Only an `include` that
    /// names other files makes this look through the project's folders.
    pub(crate) fn other_long_files(&self) -> Vec<(PathBuf, String, usize)> {
        let mut out = Vec::new();
        let others = self.include.iter().any(|p| !p.ends_with(".kav"));
        if let Some(root) = self.root.as_ref().filter(|_| others) {
            let found = crate::Layout::of(root).map(|l| l.shown(&l.tests.join("found")));
            self.look(root, "", &found.unwrap_or_default(), &mut out);
        }
        out
    }

    fn look(
        &self,
        folder: &Path,
        name: &str,
        found: &str,
        out: &mut Vec<(PathBuf, String, usize)>,
    ) {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let mut entries: Vec<std::fs::DirEntry> = entries.collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for e in entries {
            let path = e.path();
            let last = e.file_name().to_string_lossy().to_string();
            let name = match name {
                "" => last.clone(),
                _ => format!("{name}/{last}"),
            };
            // Links aren't followed: one may lead back to this folder.
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_dir() {
                let kavachs = matches!(&*last, ".git" | ".kavach" | "kavach_modules");
                let skipped = kavachs
                    || name == found
                    || path.join("kavach.toml").is_file()
                    || !self.include.iter().any(|p| reaches(p, &name))
                    || (self.exclude.iter())
                        .filter_map(|p| p.strip_suffix("/**"))
                        .any(|p| matches(p, &name));
                if !skipped {
                    self.look(&path, &name, found, out);
                }
                continue;
            }
            if !kind.is_file() || last.ends_with(".kav") || name == "kavach.lock" {
                continue;
            }
            let Some(most) = self.lines_of_name(&name) else {
                continue;
            };
            // A file that isn't text has no lines.
            if let Ok(text) = std::fs::read_to_string(&path)
                && text.lines().count() > most
            {
                out.push((path, text, most));
            }
        }
    }

    /// How to allow the `lines` lines of the file at `path`: the last lines
    /// of its message, with the next hundred as the number.
    pub(crate) fn how_to_allow(&self, path: &str, lines: usize) -> String {
        let enough = lines.div_ceil(100) * 100;
        let Some(name) = self.name_of(path) else {
            return format!(
                "\n  To allow it, put a kavach.toml beside it with `file_lines = {enough}` under `[limits]`"
            );
        };
        let key = toml::Value::String(name);
        format!(
            "\n  To allow longer files in the whole project, in kavach.toml: `file_lines = {enough}` under `[limits]`\n  To allow only this one: `{key} = {enough}` under `[limits.files]`"
        )
    }
}

/// Whether `pattern` names the file or folder `name`, both from the root
/// with `/`: `*` is any text in one name, `**` any number of folders.
fn matches(pattern: &str, name: &str) -> bool {
    fn all(pattern: &[&str], name: &[&str]) -> bool {
        match (pattern.split_first(), name.split_first()) {
            (None, _) => name.is_empty(),
            (Some((&"**", rest)), _) => (0..=name.len()).any(|i| all(rest, &name[i..])),
            (Some((p, rest)), Some((n, more))) => {
                crate::workspace::matches(p, n) && all(rest, more)
            }
            (Some(_), None) => false,
        }
    }
    let split = |s| str::split(s, '/').collect::<Vec<_>>();
    all(&split(pattern), &split(name))
}

/// Whether `pattern` can name a file somewhere in the folder `name`.
fn reaches(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('/');
    for folder in name.split('/') {
        match parts.next() {
            Some("**") => return true,
            Some(p) if crate::workspace::matches(p, folder) => {}
            _ => return false,
        }
    }
    parts.next().is_some()
}

#[cfg(test)]
mod tests {
    use super::{matches, reaches};

    #[test]
    fn patterns_name_files() {
        for (pattern, name, want) in [
            ("**/*.kav", "main.kav", true),
            ("**/*.kav", "src/billing/tax.kav", true),
            ("**/*.kav", "docs/guide.md", false),
            ("docs/**/*.md", "docs/guide.md", true),
            ("docs/**/*.md", "docs/a/b/c.md", true),
            ("docs/**/*.md", "old/docs/guide.md", false),
            ("docs/*.md", "docs/a/guide.md", false),
            ("src/generated/**", "src/generated/a/b.kav", true),
            ("src/generated/**", "src/generated.kav", false),
            ("src/*_table.kav", "src/tax_table.kav", true),
            ("README.md", "README.md", true),
            ("README.md", "docs/README.md", false),
        ] {
            assert_eq!(matches(pattern, name), want, "{pattern} {name}");
        }
    }

    #[test]
    fn only_folders_a_pattern_reaches_are_looked_in() {
        for (pattern, folder, want) in [
            ("docs/**/*.md", "docs", true),
            ("docs/**/*.md", "docs/a/b", true),
            ("docs/**/*.md", "node_modules", false),
            ("config/*.toml", "config", true),
            ("config/*.toml", "config/old", false),
            ("**/*.md", "any/folder", true),
            ("README.md", "README.md", false),
        ] {
            assert_eq!(reaches(pattern, folder), want, "{pattern} {folder}");
        }
    }
}
