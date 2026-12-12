// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names of `gaps spec` that are no function or type: each
//! environment variable the spec names (`KAVACH_PAR_LOG`), each setting
//! of 10.11's table (`[build] icon`), and each option of 10.5's commands
//! (`--unsafe`) that no case sets or passes. The corpus README's table
//! "Spec items with no cases" excuses one by its name, as `[log] keep`
//! or `--hot`.

use std::collections::BTreeSet;
use std::path::Path;

/// The settings reference (10.11) and the command line (10.5).
const SETTINGS: &str = "10-modules-and-packages/11-settings-reference.md";
const COMMAND_LINE: &str = "10-modules-and-packages/05-command-line.md";

/// One line per name no case uses.
pub(super) fn name_gaps(spec: &Path, written: &str, excused: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for path in super::files(spec) {
        if !path.to_string_lossy().ends_with(".md") {
            continue;
        }
        let rel = super::rel(spec, &path);
        let text = super::read(&path);
        let mut found = env_names(&text);
        if rel == COMMAND_LINE {
            found.extend(options(&text));
        }
        if rel == SETTINGS {
            for setting in settings(&text) {
                let name = format!("{} {}", setting.0, setting.1);
                if !set_in(written, &setting) && !excused.contains(&name) {
                    out.push(format!("spec 10.11 `{name}`: no case sets it"));
                }
            }
        }
        for (section, name) in found {
            let used = written.contains(&name);
            if !used && !excused.contains(&name) && seen.insert(name.clone()) {
                out.push(format!("spec {section} `{name}`: no case uses it"));
            }
        }
    }
    out
}

/// Each `KAVACH_…` name in a file, with the section it is under.
fn env_names(text: &str) -> Vec<(String, String)> {
    words_under_sections(text, |word| {
        word.strip_prefix("KAVACH_")
            .is_some_and(|rest| !rest.is_empty())
    })
}

/// Each `--option` a command takes, after a space or a backtick, with
/// the section it is under.
fn options(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut section = String::new();
    for line in text.lines() {
        if let Some((number, _)) = super::spec_gaps::headings(line).pop() {
            section = number;
        }
        for (at, _) in line.match_indices("--") {
            let before = line[..at].chars().next_back();
            if !matches!(before, Some(' ' | '`' | '[')) {
                continue;
            }
            let rest = &line[at + 2..];
            let len = rest
                .find(|c: char| !(c.is_ascii_lowercase() || c == '-'))
                .unwrap_or(rest.len());
            if len > 1 && rest.starts_with(|c: char| c.is_ascii_lowercase()) {
                out.push((section.clone(), format!("--{}", &rest[..len])));
            }
        }
    }
    out
}

/// Each word for which `wanted` holds, with the section it is under.
fn words_under_sections(text: &str, wanted: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut section = String::new();
    for line in text.lines() {
        if let Some((number, _)) = super::spec_gaps::headings(line).pop() {
            section = number;
        }
        let words = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        out.extend(
            words
                .filter(|w| wanted(w))
                .map(|w| (section.clone(), w.to_string())),
        );
    }
    out
}

/// The rows of 10.11's table: `` | `[build]` | `icon` | `` is
/// `("[build]", "icon")`.
fn settings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let [_, section, key, ..] = cells.as_slice() else {
            continue;
        };
        let (Some(section), Some(key)) = (unquote(section), unquote(key)) else {
            continue;
        };
        if section.starts_with('[') && !key.contains(' ') {
            out.push((section.to_string(), key.to_string()));
        }
    }
    out
}

/// A cell's text inside backticks.
fn unquote(cell: &str) -> Option<&str> {
    cell.strip_prefix('`')?.strip_suffix('`')
}

/// Whether some case's `kavach.toml` sets `key` in `section`: a line
/// `key = …` after the line `[section]`, before the next section. The
/// lines may be a case header's comments (`//     icon = "a.png"`).
fn set_in(written: &str, (section, key): &(String, String)) -> bool {
    let mut inside = false;
    for line in written.lines() {
        let line = line.trim_start().trim_start_matches('/').trim();
        if line.starts_with('[') {
            inside = line == section;
        } else if inside
            && let Some(rest) = line.strip_prefix(key.as_str())
            && rest.trim_start().starts_with('=')
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{env_names, options, set_in, settings};

    #[test]
    fn names_are_found_under_their_section() {
        let text = "## 11.5 Fakes\nSet `KAVACH_TEST_SEED=7`; not KAVACH_ alone.\n\
                    ## 10.5 Commands\n| `kavach add --git <url> --tag v1` | `--` |\n";
        let env = env_names(text);
        assert_eq!(env, [("11.5".to_string(), "KAVACH_TEST_SEED".to_string())]);
        let opts: Vec<String> = options(text).into_iter().map(|(_, o)| o).collect();
        assert_eq!(opts, ["--git", "--tag"]);
    }

    #[test]
    fn a_setting_counts_only_in_its_own_section() {
        let rows = settings(
            "| Section | Key |\n|---|---|\n| `[build]` | `icon` | x |\n| `[c]` | `a file's path` |\n",
        );
        assert_eq!(rows, [("[build]".to_string(), "icon".to_string())]);
        let case = "// File: kavach.toml\n//     [build]\n//     icon = \"a.png\"\n//     [log]\n//     keep = 3\n";
        let has = |s: &str, k: &str| set_in(case, &(s.to_string(), k.to_string()));
        assert!(has("[build]", "icon"));
        assert!(has("[log]", "keep"));
        assert!(!has("[build]", "keep"));
    }
}
