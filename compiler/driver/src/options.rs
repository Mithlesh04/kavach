// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the compiler is told about a file: read from `kavach.toml`, and
//! passed on to the checker.

use crate::Config;

/// What the compiler is told about a file, usually from `kavach.toml`
/// (see [`Config::options`]).
///
/// The default is what a file in no project gets.
#[derive(Clone, Debug)]
pub struct Options {
    /// `unsafe = true` in `[package]` (spec 6.4).
    pub allow_unsafe: bool,
    /// The dependencies allowed to use `unsafe` (spec 10.12).
    pub unsafe_packages: Vec<String>,
    /// Each dependency with the capabilities it is granted (spec 10.12).
    pub granted: Vec<(String, Vec<String>)>,
    /// Each package's default capabilities, `""` for the program's own;
    /// one left out has `["Console"]` (spec 8.1, rule 7).
    pub defaults: Vec<(String, Vec<String>)>,
    pub limits: crate::Limits,
    /// Whether `kavach.toml` has a `[log.otlp]` collector (14.12), which an
    /// agent's `Audit(otlp: true)` needs (spec 8.6).
    pub log_otlp: bool,
    /// The keys of `[log.levels]`, in order (spec 14.12).
    pub log_levels: Vec<String>,
    /// A library's program (spec 10.3), or one file compiled as a library,
    /// as `kavach build --lib` does (10.10): it may offer names with
    /// `pub(out)`.
    pub library: bool,
    /// Which parts may use which (spec 12.4).
    pub architecture: Vec<crate::architecture::Architecture>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            allow_unsafe: false,
            unsafe_packages: Vec::new(),
            granted: Vec::new(),
            defaults: Vec::new(),
            limits: crate::Limits::of_no_project(),
            log_otlp: false,
            log_levels: Vec::new(),
            library: false,
            architecture: Vec::new(),
        }
    }
}

impl Options {
    /// What the checker is told.
    pub(crate) fn checker(&self) -> kavach_checker::Options {
        kavach_checker::Options {
            allow_unsafe: self.allow_unsafe,
            unsafe_packages: self.unsafe_packages.clone(),
            granted: self.granted.clone(),
            defaults: self.defaults.clone(),
        }
    }
}

impl Config {
    /// The compiler options of the programs of this project, or of a file
    /// in no project.
    pub fn options(&self) -> Options {
        let log_otlp = self.log.otlp.is_some();
        let mut log_levels: Vec<String> = self.log.levels.keys().cloned().collect();
        log_levels.sort();
        let limits = match &self.root {
            Some(_) => self.limits.clone(),
            None => crate::Limits::of_no_project(),
        };
        let packages: Vec<crate::deps::Package> = self
            .root
            .as_deref()
            .map(|r| crate::deps::resolve(r, false))
            .and_then(Result::ok)
            .unwrap_or_default();
        let unsafe_packages = packages
            .iter()
            .filter(|p| p.allow_unsafe)
            .map(|p| p.name.clone())
            .collect();
        let defaults = crate::default_caps::defaults(&self.capabilities, &packages);
        let granted = packages.into_iter().map(|p| (p.name, p.granted)).collect();
        Options {
            allow_unsafe: self.package.allow_unsafe,
            unsafe_packages,
            granted,
            defaults,
            limits,
            log_otlp,
            log_levels,
            architecture: (self.root.as_deref())
                .and_then(|root| crate::architecture::of(root).ok())
                .unwrap_or_default(),
            library: (self.root.as_deref())
                .and_then(|root| crate::Layout::from(&self.layout, root).ok())
                .is_some_and(|layout| layout.lib.is_file()),
        }
    }
}
