// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a project's files are (spec 10.3, decision 0305): its `[layout]`,
//! or the default one. Every tool asks here, so no other file says `src`.

use crate::config::relative_path;
use crate::embeds::parts_for;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// `[layout]` as `kavach.toml` writes it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LayoutConfig {
    pub source: Option<String>,
    pub main: Option<String>,
    pub lib: Option<String>,
    pub tests: Option<String>,
}

/// Where the files of the project at `root` are, each as a full path when
/// `root` is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub root: PathBuf,
    /// The folder of the program's modules: `src/`.
    pub source: PathBuf,
    /// The entry file: `src/main.kav`. It may not be there, as in a library.
    pub main: PathBuf,
    /// A library's root: `src/lib.kav`. It may not be there.
    pub lib: PathBuf,
    /// The folder of stories and found cases: `tests/`.
    pub tests: PathBuf,
}

impl Layout {
    /// The layout of the project at `root`, the folder with `kavach.toml`;
    /// an error for a `[layout]` that can't be followed. A `kavach.toml`
    /// that isn't TOML has the default one: `Config` says what is wrong.
    pub fn of(root: &Path) -> Result<Layout, String> {
        let text = std::fs::read_to_string(root.join("kavach.toml")).unwrap_or_default();
        let table = text.parse::<toml::Table>().unwrap_or_default();
        let config = (table.get("layout"))
            .and_then(|l| l.clone().try_into().ok())
            .unwrap_or_default();
        Layout::from(&config, root)
    }

    /// The layout without a `[layout]`.
    pub fn usual(root: &Path) -> Layout {
        let source = root.join("src");
        Layout {
            root: root.to_path_buf(),
            main: source.join("main.kav"),
            lib: source.join("lib.kav"),
            tests: root.join("tests"),
            source,
        }
    }

    /// The layout `config` asks for in the project at `root`.
    pub(crate) fn from(config: &LayoutConfig, root: &Path) -> Result<Layout, String> {
        let mut out = Layout::usual(root);
        let wrong = |key: &str, value: &str, why: &str| {
            let place = crate::toml_places::place(root, "layout", key)
                .unwrap_or_else(|| format!("\n  --> {}", relative_path(&root.join("kavach.toml"))));
            format!("`{key} = {value:?}` in [layout]: {why} (spec 10.3){place}")
        };
        // `value` in `folder`, with the name the disk has.
        let place = |key: &str, value: &str, folder: &Path| -> Result<PathBuf, String> {
            let parts = parts_for(value, "10.3").map_err(|why| match key {
                "main" | "lib" => wrong(
                    key,
                    value,
                    "write a file's path in the source folder, with `/` between names",
                ),
                _ => wrong(key, value, why.trim_end_matches(" (spec 10.3)")),
            })?;
            let path = (parts.iter()).fold(folder.to_path_buf(), |at, part| at.join(part));
            let real = std::fs::canonicalize(&path).ok();
            let top = std::fs::canonicalize(root).ok();
            let (Some(real), Some(top)) = (real, top) else {
                return Ok(path);
            };
            let Ok(found) = real.strip_prefix(&top) else {
                return Err(wrong(key, value, "it is a link that leaves the project"));
            };
            let written = path.strip_prefix(root).unwrap_or(&path);
            if found != written {
                let found = found.to_string_lossy().replace('\\', "/");
                return Err(wrong(
                    key,
                    value,
                    &format!("on the disk its name is `{found}`: write it the same way"),
                ));
            }
            Ok(path)
        };
        if let Some(value) = &config.source {
            out.source = place("source", value, root)?;
            if !out.source.is_dir() {
                return Err(wrong(
                    "source",
                    value,
                    "there is no such folder beside kavach.toml",
                ));
            }
            out.main = out.source.join("main.kav");
            out.lib = out.source.join("lib.kav");
        }
        for (key, value, file) in [
            ("main", &config.main, &mut out.main),
            ("lib", &config.lib, &mut out.lib),
        ] {
            let Some(value) = value else { continue };
            *file = place(key, value, &out.source)?;
            if !value.ends_with(".kav") || value.ends_with(".test.kav") {
                return Err(wrong(key, value, "name a `.kav` file, not a test file"));
            }
            if !file.is_file() {
                let source = out.source.strip_prefix(root).unwrap_or(&out.source);
                let source = source.to_string_lossy().replace('\\', "/");
                let here = match source.is_empty() {
                    true => "beside kavach.toml".to_string(),
                    false => format!("in `{source}/`"),
                };
                return Err(wrong(key, value, &format!("there is no such file {here}")));
            }
        }
        if out.main == out.lib {
            let (key, value) = match &config.lib {
                Some(lib) => ("lib", lib),
                None => (
                    "main",
                    config.main.as_ref().expect("one of them is written"),
                ),
            };
            return Err(wrong(
                key,
                value,
                "the main file and the library's root are two files",
            ));
        }
        if let Some(value) = &config.tests {
            out.tests = place("tests", value, root)?;
            if out.tests.is_file() {
                return Err(wrong("tests", value, "it is a file: name a folder"));
            }
        }
        if out.source.starts_with(&out.tests) {
            let (key, value) = match (&config.tests, &config.source) {
                (Some(tests), _) => ("tests", tests),
                (None, source) => ("source", source.as_ref().expect("one of them is written")),
            };
            return Err(wrong(
                key,
                value,
                "the source folder can't be the tests folder, or a folder in it",
            ));
        }
        Ok(out)
    }

    /// The file a command without one works on: the main file, or a
    /// library's root when there is no main file.
    pub fn entry(&self) -> &Path {
        match !self.main.is_file() && self.lib.is_file() {
            true => &self.lib,
            false => &self.main,
        }
    }

    /// Whether `folder`, inside the source folder, isn't part of it.
    fn skips(&self, folder: &Path) -> bool {
        let name = folder.file_name().unwrap_or_default();
        name.to_string_lossy().starts_with('.')
            || *folder == self.tests
            || *folder == self.root.join("kavach_modules")
            || folder.join("kavach.toml").is_file()
    }

    /// Whether `path`, written from the same root as this layout, is in the
    /// source folder.
    pub fn holds(&self, path: &Path) -> bool {
        self.is_in(&self.source, path)
    }

    /// As `holds`, for the tests folder: a file there is a story (spec 11.8).
    pub fn holds_story(&self, path: &Path) -> bool {
        self.is_in(&self.tests, path)
    }

    fn is_in(&self, top: &Path, path: &Path) -> bool {
        path.starts_with(top)
            && !(path.ancestors().skip(1))
                .take_while(|folder| folder != &top)
                .any(|folder| self.skips(folder))
    }

    /// Every `.kav` file in the source folder, in order: the program's
    /// modules and their tests.
    pub fn sources(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        self.walk(&self.source, &mut out);
        out
    }

    /// Every `.kav` file in the tests folder, in order: the stories.
    pub fn stories(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        self.walk(&self.tests, &mut out);
        out
    }

    /// Every `.kav` file of the project: `sources`, then `stories`.
    pub fn files(&self) -> Vec<PathBuf> {
        [self.sources(), self.stories()].concat()
    }

    fn walk(&self, folder: &Path, out: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        // The folder's list says what each is; only a link must be asked.
        let mut entries: Vec<(PathBuf, bool)> = entries
            .map(|e| {
                let path = e.path();
                let is_dir = match e.file_type() {
                    Ok(t) if !t.is_symlink() => t.is_dir(),
                    _ => path.is_dir(),
                };
                (path, is_dir)
            })
            .collect();
        entries.sort();
        for (p, is_dir) in entries {
            if is_dir {
                if !self.skips(&p) {
                    self.walk(&p, out);
                }
            } else if p.extension().is_some_and(|x| x == "kav") {
                out.push(p);
            }
        }
    }

    /// The module of the file at `path` in the source folder:
    /// `billing.invoice` for `src/billing/invoice.kav`. A test file's is
    /// the one it tests (spec 11.8). A story's is `tests/refund`, which no
    /// `use` can write, so it is no other file's module.
    pub fn module_of(&self, path: &Path) -> String {
        let (rel, before, between) = match path.strip_prefix(&self.source) {
            Ok(rel) if self.holds(path) => (rel, "", "."),
            _ => (
                path.strip_prefix(&self.tests).unwrap_or(path),
                "tests/",
                "/",
            ),
        };
        let name = rel.with_extension("").to_string_lossy().to_string();
        let name = name.strip_suffix(".test").unwrap_or(&name);
        format!("{before}{}", name.replace(['/', '\\'], between))
    }

    /// Where `kavach test` saves the found cases of the file at `path`:
    /// `tests/found/billing.invoice.kavf` (spec 11.4).
    pub fn found_file(&self, path: &Path) -> PathBuf {
        let name = match self.holds(path) || self.holds_story(path) {
            true => self.module_of(path).replace('/', "."),
            false => self.shown(&path.with_extension("")).replace('/', "."),
        };
        self.tests.join("found").join(format!("{name}.kavf"))
    }

    /// `path` from the project's root, with `/`, as messages name it:
    /// `src/lib.kav`.
    pub fn shown(&self, path: &Path) -> String {
        let rel = path.strip_prefix(&self.root).unwrap_or(path);
        rel.to_string_lossy().replace('\\', "/")
    }
}
