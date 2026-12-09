// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `[build]` in `kavach.toml`: how `kavach build` makes the program, and
//! what an app says about itself (spec 10.5, 10.17).

use serde::Deserialize;

/// `[build]` (spec 10.11).
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildConfig {
    /// The program answers `--version` itself (spec 10.5).
    pub version_flag: bool,
    /// A PNG, relative to `kavach.toml`: the Windows executable's icon
    /// (spec 10.5).
    pub icon: Option<String>,
    /// `false`: a Windows program with no console window (spec 10.5).
    pub console: bool,
    /// The name people see; `None`: the package's `name` (spec 10.17).
    pub display_name: Option<String>,
    /// Who makes the program (spec 10.17).
    pub company: String,
    /// The copyright line (spec 10.17).
    pub copyright: String,
    /// Where a Linux menu lists the program (spec 10.17).
    pub categories: Vec<String>,
    /// The macOS bundle identifier; `None`: `local.<name>` (spec 10.17).
    pub identifier: Option<String>,
    /// The schemes of the links the app opens (spec 10.17).
    pub url_schemes: Vec<String>,
    /// The kinds of file the app opens (spec 10.17).
    pub file_types: Vec<FileType>,
    /// `[build.release]` (chapter 7): accepted, not read yet.
    pub release: Option<toml::Value>,
    /// The board package the program is built for (spec 10.19).
    pub board: Option<String>,
    /// How many tasks a board program may run at once (spec 10.19).
    pub tasks: Option<u32>,
    /// The bytes of each task's stack on a board (spec 10.19).
    pub task_stack: Option<u32>,
}

impl Default for BuildConfig {
    fn default() -> Self {
        BuildConfig {
            version_flag: false,
            icon: None,
            console: true,
            display_name: None,
            company: String::new(),
            copyright: String::new(),
            categories: Vec::new(),
            identifier: None,
            url_schemes: Vec::new(),
            file_types: Vec::new(),
            release: None,
            board: None,
            tasks: None,
            task_stack: None,
        }
    }
}

/// One of `[build] file_types`: a kind of file the app opens, as a
/// dialog's `Filter` names one (spec 10.17, 14.30).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileType {
    /// The name people see.
    pub name: String,
    /// Its extensions, without the dot.
    pub extensions: Vec<String>,
}
