// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus gaps spec`: what of the spec no case covers.
//!
//! - A section of `docs/spec/` that no case's `Spec:` header cites, itself
//!   or by one of its subsections, unless the corpus README's table
//!   "Spec items with no cases" gives it a reason.
//! - A function or method the standard library's chapters (14 and 15)
//!   write as `` `module.name(` `` whose name no case uses; a type's own
//!   function, `` `List.capacity(` ``, anywhere in the spec, which no case
//!   writes whole.
//! - A type's parameter, `Int<bits: 12>` or `Channel<T>(capacity: n)`,
//!   that no case gives that type: each type with each of its sizes,
//!   lengths, bounds and capacities.
//!
//! Each round that adds to the spec runs this, so new sections get cases.

use std::collections::BTreeSet;
use std::path::Path;

/// The chapters whose `` `x.name(` `` are functions a case should call.
const STD_CHAPTERS: [&str; 2] = ["14-standard-library", "15-gpu"];

/// The types every program has (spec 2.1, 2.2): with the types the
/// standard library declares or extends, the types whose own functions,
/// `` `List.capacity(` ``, a case should call. A type a spec example makes
/// up, `Order.blank`, is none of them.
const BUILT_IN: [&str; 22] = [
    "Int",
    "Int8",
    "Int16",
    "Int32",
    "UInt8",
    "UInt16",
    "UInt32",
    "UInt64",
    "Float",
    "Float32",
    "Decimal",
    "BigInt",
    "Bool",
    "Char",
    "String",
    "Unknown",
    "List",
    "Dict",
    "Set",
    "Ring",
    "Channel",
    "TextBuilder",
];

/// One line per section or function no case covers.
pub(super) fn spec_gaps(root: &Path) -> Vec<String> {
    let Some(repo) = root.parent().and_then(Path::parent) else {
        return Vec::new();
    };
    let spec = repo.join("docs").join("spec");
    let excused = excused(&super::read(&root.join("README.md")));
    let cited = super::map::cited(root);
    let (used, written) = names_used(root);
    let given = params(&written);
    let types = std_types(repo);
    let mut out = Vec::new();
    for path in super::files(&spec) {
        if !path.to_string_lossy().ends_with(".md") {
            continue;
        }
        let rel = super::rel(&spec, &path);
        let text = super::read(&path);
        for (section, title) in headings(&text) {
            let covered = cited
                .iter()
                .any(|c| *c == section || c.starts_with(&format!("{section}.")));
            if !covered && !excused.contains(&section) {
                out.push(format!("spec {section} {title}: no case cites it"));
            }
        }
        let std = STD_CHAPTERS.iter().any(|c| rel.starts_with(c));
        for (section, call) in calls(&text) {
            let (receiver, name) = call.rsplit_once('.').unwrap_or(("", &call));
            let missing = if receiver.starts_with(|c: char| c.is_ascii_uppercase()) {
                types.contains(receiver) && !written.contains(&format!("{call}("))
            } else {
                std && !used.contains(name)
            };
            if missing {
                out.push(format!("spec {section} `{call}`: no case uses it"));
            }
        }
        let mut seen = BTreeSet::new();
        for (section, ty, param) in sections_params(&text) {
            if !given.contains(&(ty.clone(), param.clone()))
                && seen.insert((ty.clone(), param.clone()))
            {
                out.push(format!(
                    "spec {section} `{ty}<{param}: …>`: no case writes it"
                ));
            }
        }
    }
    out.extend(super::spec_names::name_gaps(&spec, &written, &excused));
    out
}

/// [`BUILT_IN`], and every type `stdlib/` declares (`pub type Mat4`) or
/// extends (`extend Bytes {`, `extend<T> [T] {`).
fn std_types(repo: &Path) -> BTreeSet<String> {
    let mut types: BTreeSet<String> = BUILT_IN.iter().map(|t| t.to_string()).collect();
    for path in super::files(&repo.join("stdlib")) {
        if !path.to_string_lossy().ends_with(".kav") {
            continue;
        }
        for line in super::read(&path).lines() {
            types.extend(declared_type(line));
        }
    }
    types
}

/// The type a line of a library declares or extends, if it does.
fn declared_type(line: &str) -> Option<String> {
    let line = line.trim_start();
    let rest = line.strip_prefix("pub type ").or_else(|| {
        let after = line.strip_prefix("extend")?;
        let after = match after.strip_prefix('<') {
            Some(generic) => &generic[generic.find('>')? + 1..],
            None => after,
        };
        after.strip_prefix(' ')
    })?;
    let name: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    name.starts_with(|c: char| c.is_ascii_uppercase())
        .then_some(name)
}

/// A Markdown file's numbered headings: `## 14.3 Text` is `("14.3", "Text")`.
pub(super) fn headings(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let hashes = line.len() - line.trim_start_matches('#').len();
        if !(1..=4).contains(&hashes) {
            continue;
        }
        let rest = line[hashes..].trim_start();
        let (number, title) = rest.split_once(' ').unwrap_or((rest, ""));
        let number = number.trim_end_matches('.');
        let numbered = !number.is_empty()
            && number
                .split('.')
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
        if numbered {
            out.push((number.to_string(), title.trim().to_string()));
        }
    }
    out
}

/// Every `` `module.name(` `` in a file, with the section it is under,
/// each call once.
fn calls(text: &str) -> Vec<(String, String)> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let mut section = String::new();
    for line in text.lines() {
        if let Some((number, _)) = headings(line).pop() {
            section = number;
        }
        for (at, _) in line.match_indices('`') {
            let rest = &line[at + 1..];
            let len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            let (call, after) = rest.split_at(len);
            let Some((receiver, name)) = call.rsplit_once('.') else {
                continue;
            };
            let lower = name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_');
            let first = receiver.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
            if after.starts_with('(') && lower && first && seen.insert(call.to_string()) {
                out.push((section.clone(), call.to_string()));
            }
        }
    }
    out
}

/// The sections and names the corpus README's table says need no case:
/// `| 13.1 | why |` and `` | `KAVACH_CLIF` | why | `` rows under "Spec
/// items with no cases".
pub(super) fn excused(readme: &str) -> BTreeSet<String> {
    let Some(start) = readme.find("## Spec items with no cases") else {
        return BTreeSet::new();
    };
    let body = &readme[start..];
    let end = body[3..].find("\n## ").map_or(body.len(), |e| e + 3);
    body[..end]
        .lines()
        .filter_map(|l| l.strip_prefix('|'))
        .filter_map(|l| l.split('|').next())
        .map(|s| s.trim().trim_matches('`'))
        .filter(|s| !s.is_empty() && *s != "Item" && !s.starts_with('-'))
        .map(str::to_string)
        .collect()
}

/// The parameters each type is given in `text`: `List<Int, max: 5>` gives
/// `("List", "max")`, `Channel<T>(capacity: 0)` gives `("Channel",
/// "capacity")`. A `<` opens a type only right after a name with a capital.
fn params(text: &str) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        out.extend(line_params(line));
    }
    out
}

/// [`params`] for each line of a spec file, with the section it is under.
fn sections_params(text: &str) -> Vec<(String, String, String)> {
    let mut section = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((number, _)) = headings(line).pop() {
            section = number;
        }
        let found = line_params(line);
        out.extend(found.into_iter().map(|(t, p)| (section.clone(), t, p)));
    }
    out
}

/// The type parameters of one line.
fn line_params(line: &str) -> Vec<(String, String)> {
    let bytes = line.as_bytes();
    let mut open: Vec<String> = Vec::new();
    let mut out = Vec::new();
    let mut closed = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let next = bytes.get(i).copied();
            if word.starts_with(|c: char| c.is_ascii_uppercase()) {
                if next == Some(b'<') {
                    open.push(word.to_string());
                    i += 1;
                }
                continue;
            }
            let keyed = next == Some(b':') && bytes.get(i + 1) == Some(&b' ');
            if keyed && let Some(ty) = open.last() {
                out.push((ty.clone(), word.to_string()));
            } else if keyed && word == "capacity" && line[..start].ends_with(">(") {
                out.push((closed.clone(), word.to_string()));
            }
            continue;
        }
        let arrow = i > 0 && matches!(bytes[i - 1], b'-' | b'=');
        if c == b'>' && !arrow {
            closed = open.pop().unwrap_or_default();
        }
        i += 1;
    }
    out
}

/// Every word of every case, the names the cases use, and the cases' text.
fn names_used(root: &Path) -> (BTreeSet<String>, String) {
    let mut words = BTreeSet::new();
    let mut all = String::new();
    for path in super::files(root) {
        let name = path.to_string_lossy();
        if !super::case::EXTENSIONS.iter().any(|e| name.ends_with(e)) {
            continue;
        }
        let text = super::read(&path);
        let parts = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        words.extend(parts.filter(|w| !w.is_empty()).map(str::to_string));
        all.push_str(&text);
        all.push('\n');
    }
    (words, all)
}

#[cfg(test)]
mod tests {
    use super::{calls, declared_type, excused, headings, line_params};

    #[test]
    fn a_library_s_types_are_what_it_declares_or_extends() {
        for (line, want) in [
            ("pub type Mat4 {", Some("Mat4")),
            ("  extend Bytes {", Some("Bytes")),
            ("extend<K, V> Dict<K, V> {", Some("Dict")),
            ("extend<T> [T] {", None),
            ("type Hidden {", None),
            ("pub fn extend_all() {", None),
        ] {
            assert_eq!(declared_type(line).as_deref(), want, "{line}");
        }
    }

    #[test]
    fn each_type_s_parameters_are_found() {
        let line = "`List<Bytes<len: 2>, max: 3>`, `Channel<Int>(capacity: 0)`, \
                    `fn f(x: Int) -> Int<range: 0..=9>`, a < b, `Dict<K, V>`, `x: Int`";
        let want = [
            ("Bytes", "len"),
            ("List", "max"),
            ("Channel", "capacity"),
            ("Int", "range"),
        ];
        let got = line_params(line);
        let got: Vec<(&str, &str)> = got.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn numbered_headings_are_sections() {
        let text = "# 14.10 std.net\n\n## 14.10.2. TLS\n### Not numbered\n\
                    ##### 1.2.3.4.5 too deep\n## 2025 notes\nbody # 3.1 x\n";
        let want = [("14.10", "std.net"), ("14.10.2", "TLS"), ("2025", "notes")];
        let got = headings(text);
        let got: Vec<(&str, &str)> = got.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn calls_are_found_under_their_section_once() {
        let text = "## 14.10 std.net\n| `net.connect(addr)` | `s.set_keepalive(on)` |\n\
                    `net.connect(x)` again, `Socket.Kind(` and `x.Y(` and `.z(`\n\
                    ## 14.11 std.http\nsee `http.get` and `a` b.c( and `http.post(url)`\n";
        let want = [
            ("14.10", "net.connect"),
            ("14.10", "s.set_keepalive"),
            ("14.11", "http.post"),
        ];
        let got = calls(text);
        let got: Vec<(&str, &str)> = got.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn only_the_table_s_sections_are_excused() {
        let readme = "## Groups\n| 1.1 | not this |\n## Spec items with no cases\n\n\
                      | Item | Why |\n|---|---|\n| 8.9 | plan |\n| `KAVACH_CLIF` | debug |\n\
                      ## Not covered yet\n| 2.2 | no |\n";
        let got: Vec<String> = excused(readme).into_iter().collect();
        assert_eq!(got, ["8.9", "KAVACH_CLIF"]);
    }
}
