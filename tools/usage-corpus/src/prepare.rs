// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a corpus gives each of its cases before it runs: the project, the
//! modules and fixtures in `src/`, `{repo}`, and the stages its headers
//! leave.

use super::case;
use super::corpus::{Corpus, slashes};
use super::runcase::RunCase;
use std::collections::BTreeMap;
use toml::Value;

/// The `kavach.toml` of a case in a corpus with `[dependencies]`, when
/// neither the case nor the corpus gives one.
const PROJECT: &str = "[package]\nname = \"usage_case\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";

impl Corpus {
    /// Whether every case runs as a project, with the case as
    /// `src/main.kav`.
    pub(super) fn is_project(&self) -> bool {
        self.project.is_some() || !self.dependencies.is_empty() || !self.modules.is_empty()
    }

    /// The text of the fixture `name`.
    pub(super) fn fixture(&self, name: &str) -> Option<String> {
        let path = self.root.join("fixtures").join(format!("{name}.kav"));
        path.is_file().then(|| super::read(&path))
    }

    /// Gives a case what its corpus gives every case: the project, the
    /// modules, its fixtures, `{repo}`, and the stages `Needs: c` leaves.
    pub(super) fn prepare(&self, case: &mut RunCase) {
        let mut shared: BTreeMap<String, String> = BTreeMap::new();
        for (name, text) in &self.modules {
            shared.insert(format!("src/{name}"), text.clone());
        }
        for name in &case.fixtures {
            if let Some(text) = self.fixture(name) {
                shared.insert(format!("src/{name}.kav"), text);
            }
        }
        if !self.own {
            let repo = slashes(&self.repo.to_string_lossy());
            for (_, text) in &mut case.files {
                *text = text.replace("{repo}", &repo);
            }
            let given = case
                .files
                .iter_mut()
                .find(|(path, _)| path == "kavach.toml");
            if let Some((_, text)) = given {
                *text = self.with_dependencies(text);
            } else if self.is_project() {
                let base = self.project.as_deref().unwrap_or(PROJECT);
                let text = self.with_dependencies(&base.replace("{repo}", &repo));
                shared.insert("kavach.toml".into(), text);
            }
        }
        // Files in `src/` need a project, in this repository's corpus too.
        let given = case.files.iter().any(|(path, _)| path == "kavach.toml");
        if !shared.is_empty() && !given {
            let project = shared.entry("kavach.toml".into());
            project.or_insert_with(|| PROJECT.to_string());
        }
        self.allow_unused(case, &mut shared);
        // C runs only in native code (spec 10.7); `kavach test` builds a
        // test that reaches C itself.
        if case.list("Needs").iter().any(|n| n == "c") {
            let mut stages = case.list("Stages");
            if stages.is_empty() {
                stages = ["check", "build", "release"].map(str::to_string).to_vec();
                stages.extend(case.expect.test.map(|_| "test".to_string()));
            }
            stages.retain(|s| s != "run");
            case.headers.insert("Stages".into(), stages.join(", "));
        }
        // The second run `same-twice` compares the first with.
        if case.list("Check").iter().any(|c| c == "same-twice") {
            case.repeat = case.repeat.max(2);
        }
        case.probe = !self.own;
        // A case's own file wins over a shared one.
        shared.retain(|path, _| case.files.iter().all(|(own, _)| own != path));
        case.shared = shared.into_iter().collect();
        let in_src = !case.shared.is_empty() || self.is_project();
        if in_src && case.get("Main").is_empty() {
            case.main = "src/main.kav".into();
        }
    }

    /// A release build stops at a warning (spec 12.7), and what a case
    /// doesn't use of a shared file is one. So a case with shared code
    /// allows them, unless it is about a warning or sets this itself.
    fn allow_unused(&self, case: &mut RunCase, shared: &mut BTreeMap<String, String>) {
        let code = shared.keys().any(|path| path.ends_with(".kav"));
        if !code || case.marks().iter().any(|m| m.severity == "warning") {
            return;
        }
        let given = case
            .files
            .iter_mut()
            .find(|(path, _)| path == "kavach.toml");
        let text = match given {
            Some((_, text)) => text,
            None => match shared.get_mut("kavach.toml") {
                Some(text) => text,
                None => return,
            },
        };
        let table = case::parse(text).unwrap_or_default();
        if !table.is_empty() && table.get("build").and_then(|b| b.get("release")).is_none() {
            text.push_str("\n[build.release]\nwarnings = \"allow\"\n");
        }
    }

    /// A `kavach.toml` with the corpus's dependencies it doesn't name
    /// itself, each a table at its end, so its own lines keep their
    /// numbers. One that can't be read stays as it is: the case is about
    /// that mistake.
    pub(super) fn with_dependencies(&self, text: &str) -> String {
        let Ok(table) = case::parse(text) else {
            return text.to_string();
        };
        let named = table.get("dependencies").and_then(Value::as_table);
        let mut out = text.to_string();
        for (name, _, keys) in &self.dependencies {
            if named.is_none_or(|n| !n.contains_key(name)) {
                out.push_str(&format!("\n[dependencies.{name}]\n{keys}"));
            }
        }
        out
    }
}
