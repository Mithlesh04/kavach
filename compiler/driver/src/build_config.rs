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
    /// `[build.release]`: what `kavach build --release` checks (spec
    /// 7.4, 12.7).
    pub release: ReleaseConfig,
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
            release: ReleaseConfig::default(),
            board: None,
            tasks: None,
            task_stack: None,
        }
    }
}

/// `[build.release]` (spec 7.4, 12.7, decision 0258): read only by
/// `kavach build --release`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReleaseConfig {
    /// Which contracts the program checks.
    pub contracts: Contracts,
    /// Whether a warning stops the build.
    pub warnings: Warnings,
}

/// Which contracts a native program checks (spec 7.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Contracts {
    /// Every `require`, `ensure` and invariant: every build but
    /// `--release`.
    All,
    /// `require` and `ensure` of `pub` functions, and every invariant:
    /// `--release`'s default.
    #[default]
    Public,
    /// Invariants only: a program can catch their error (spec 7.3).
    None,
}

/// What a warning does to `kavach build --release` (spec 12.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Warnings {
    /// The build stops, as on an error.
    #[default]
    Error,
    /// The build goes on, as `kavach build` does.
    Allow,
}

/// `--release` was given on the command line (spec 10.5).
static RELEASE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes this run of the compiler a release build (`--release`).
pub fn set_release() {
    RELEASE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether this run of the compiler makes a release build.
pub fn is_release() -> bool {
    RELEASE.load(std::sync::atomic::Ordering::Relaxed)
}

/// `kavach build --debug`, which an editor asks for to debug a program
/// (spec 10.5, decision 0322): not optimized, so a debugger shows every
/// value.
static DEBUG_BUILD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes this run of the compiler a build for debugging (`--debug`).
pub fn set_debug_build() {
    DEBUG_BUILD.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether this run of the compiler builds for debugging.
pub fn is_debug_build() -> bool {
    DEBUG_BUILD.load(std::sync::atomic::Ordering::Relaxed)
}

/// `kavach run --native` asked for the native code: a debug kind, whose
/// code records the error trace (spec 5.8, decision 0258).
static ERROR_TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Makes this run of the compiler record the error trace in native code.
pub fn set_error_trace() {
    ERROR_TRACE.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Whether native code records the error trace. `Compiled::error_trace`.
pub(crate) fn is_error_trace() -> bool {
    ERROR_TRACE.load(std::sync::atomic::Ordering::Relaxed)
}

/// The contracts a program with this `kavach.toml` checks: `[build.release]`
/// `contracts` in a release build, else all. `Compiled::contracts`.
pub(crate) fn contracts_in(config: &crate::Config) -> Contracts {
    match is_release() {
        true => config.build.release.contracts,
        false => Contracts::All,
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
