// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[limits]` (spec 12.1): its settings, and the limit each file has.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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
            include: vec!["**/*.kav".into()],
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
    /// project's.
    pub(crate) fn lines_of(&self, path: &str) -> usize {
        // Asking the system for the file's name takes time, on each change
        // in an editor: only when a file has its own limit.
        let own = (!self.files.is_empty())
            .then(|| self.name_of(path))
            .flatten()
            .and_then(|name| self.files.get(&name));
        *own.unwrap_or(&self.file_lines)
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
