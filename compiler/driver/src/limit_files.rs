// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[limits]` (spec 12.1): its settings, and the limit each file has.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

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
}
