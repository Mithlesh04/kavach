// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus map`: every case by spec section, as JSON, for the docs
//! site's "Tests for this section" links. The object's keys are the
//! sections of the cases' `Spec:` headers, in the spec's order; a case
//! that names several sections is under each. Each value is a list,
//! sorted by `path`, of
//! `{"path", "file", "line", "item", "category", "about", "kind"}`:
//!
//! - `path` is the case's ID (format.md): `int/abs/basic-one`, a table's
//!   row `int/abs/edges#Int-zero`, a matrix `int/declare`, whose
//!   combinations the runner will make.
//! - `file` is the file from the repository's folder, and `line` the line
//!   the case starts on: 1 for a whole file, the row's line in a table,
//!   and the `rows_from` line for rows from `values.toml`.
//! - `kind` is `positive`, `negative`, `failure` or `warning`.
//!
//! The shape stays as it is: the docs site reads it.

use super::case::{self, Kind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;
use toml::Table;

/// One case, as the map lists it.
#[derive(Clone)]
struct Entry {
    path: String,
    file: String,
    line: usize,
    item: String,
    category: String,
    about: String,
    kind: Kind,
}

pub(super) fn map(root: &Path) -> ExitCode {
    let values = case::values(root);
    let mut found = Vec::new();
    for path in super::files(root) {
        let rel = super::rel(root, &path);
        found.extend(entries(&rel, &super::read(&path), &values));
    }
    print!("{}", json(found));
    ExitCode::SUCCESS
}

/// Every spec section some case's `Spec:` header names.
pub(super) fn cited(root: &Path) -> BTreeSet<String> {
    let values = case::values(root);
    let mut sections = BTreeSet::new();
    for path in super::files(root) {
        let rel = super::rel(root, &path);
        let found = entries(&rel, &super::read(&path), &values);
        sections.extend(found.into_iter().map(|(section, _)| section));
    }
    sections
}

/// The cases of one file, `rel` from the corpus's folder, each with the
/// spec sections it names.
fn entries(rel: &str, text: &str, values: &[Table]) -> Vec<(String, Entry)> {
    let Some(ext) = case::EXTENSIONS.iter().find(|e| rel.ends_with(**e)) else {
        return Vec::new();
    };
    let id = &rel[..rel.len() - ext.len()];
    let file = format!("tests/usage/{rel}");
    let mut out = Vec::new();
    let mut add = |spec: &str, entry: Entry| {
        let sections = spec.split(',').map(str::trim).filter(|s| !s.is_empty());
        out.extend(sections.map(|s| (s.to_string(), entry.clone())));
    };
    if *ext == ".kav" {
        let header = case::header(text);
        let get = |name: &str| header.get(name).map_or("", |v| v.trim()).to_string();
        let entry = Entry {
            path: id.to_string(),
            file,
            line: 1,
            item: get("Item"),
            category: get("Category"),
            about: get("About"),
            kind: case::kav_kind(text),
        };
        add(&get("Spec"), entry);
        return out;
    }
    let Ok(table) = case::parse(text) else {
        return out;
    };
    let get = |key: &str| table.get(key).map(case::text).unwrap_or_default();
    let kind = case::table_kind(&table);
    let rows = match *ext {
        ".cases.toml" => case::rows(&table, values),
        _ => Vec::new(),
    };
    if rows.is_empty() {
        let entry = Entry {
            path: id.to_string(),
            file,
            line: 1,
            item: get("item"),
            category: get("category"),
            about: get("about"),
            kind,
        };
        add(&get("spec"), entry);
        return out;
    }
    let at_rows_from = key_at(text, "rows_from").map(|at| line_of(text, at));
    let mut lines = row_lines(text);
    if lines.len() != rows.len() {
        lines = vec![at_rows_from.unwrap_or(1); rows.len()];
    }
    for (row, line) in rows.iter().zip(lines) {
        let filled = |key: &str| case::fill(&get(key), &row.vars);
        let entry = Entry {
            path: format!("{id}#{}", row.id),
            file: file.clone(),
            line,
            item: filled("item"),
            category: get("category"),
            about: filled("about"),
            kind,
        };
        add(&filled("spec"), entry);
    }
    out
}

/// Where the line that sets `key` starts, as `key = …`.
fn key_at(text: &str, key: &str) -> Option<usize> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let rest = line.trim_start().strip_prefix(key);
        if rest.is_some_and(|r| r.trim_start().starts_with('=')) {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// The line, counted from 1, that byte `at` is on.
fn line_of(text: &str, at: usize) -> usize {
    text.as_bytes()[..at]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// The line each row of a table's `rows = [ … ]` starts on, in order:
/// the line of each `[` one level inside it, outside strings and comments.
fn row_lines(text: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    let Some(start) = key_at(text, "rows") else {
        return lines;
    };
    let bytes = text.as_bytes();
    let (mut i, mut line, mut depth) = (start, line_of(text, start), 0);
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => line += 1,
            b'#' => {
                while i + 1 < bytes.len() && bytes[i + 1] != b'\n' {
                    i += 1;
                }
            }
            mark @ (b'"' | b'\'') => {
                let triple = [mark; 3];
                let close: &[u8] = if bytes[i..].starts_with(&triple) {
                    &triple
                } else {
                    &triple[..1]
                };
                i += close.len();
                while i < bytes.len() && !bytes[i..].starts_with(close) {
                    if mark == b'"' && bytes[i] == b'\\' {
                        i += 1;
                    }
                    if bytes.get(i) == Some(&b'\n') {
                        line += 1;
                    }
                    i += 1;
                }
                i += close.len() - 1;
            }
            b'[' => {
                depth += 1;
                if depth == 2 {
                    lines.push(line);
                }
            }
            b']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    lines
}

/// The map as JSON: one section per key, in the spec's order, and one
/// case per line.
fn json(found: Vec<(String, Entry)>) -> String {
    let mut sections: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    for (section, entry) in found {
        sections.entry(section).or_default().push(entry);
    }
    let mut keys: Vec<&String> = sections.keys().collect();
    keys.sort_by_cached_key(|s| {
        let parts = s.split('.').map(|p| p.parse::<u32>().unwrap_or(u32::MAX));
        parts.collect::<Vec<_>>()
    });
    let mut out = String::from("{\n");
    for (n, key) in keys.iter().enumerate() {
        let mut cases = sections[*key].clone();
        cases.sort_by_cached_key(|e| e.path.clone());
        let lines: Vec<String> = cases.iter().map(entry_json).collect();
        let comma = if n + 1 < keys.len() { "," } else { "" };
        out.push_str(&format!(
            "  {}: [\n    {}\n  ]{comma}\n",
            quote(key),
            lines.join(",\n    ")
        ));
    }
    out.push_str("}\n");
    out
}

fn entry_json(e: &Entry) -> String {
    format!(
        "{{\"path\": {}, \"file\": {}, \"line\": {}, \"item\": {}, \"category\": {}, \"about\": {}, \"kind\": \"{}\"}}",
        quote(&e.path),
        quote(&e.file),
        e.line,
        quote(&e.item),
        quote(&e.category),
        quote(&e.about),
        e.kind.word()
    )
}

/// `text` as a JSON string.
pub(super) fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{entries, json, row_lines};

    const KAV: &str = "// Item: int.abs\n// Category: basic\n// About: abs of \"-5\" is 5.\n\
                       // Spec: 14.2, 5.6\n// expect output: 5\n\nfn main() {}\n";

    const TABLE: &str = "item = \"int.{op}\"\ncategory = \"edges\"\nabout = \"{op} # at its edge\"\n\
                         spec = \"14.2\"\nexpect_panic = \"\"\ntemplate = '''\n[x] # \"\n'''\n\
                         columns = [\"op\"]\nrows = [ # the edges [\n  [\"abs\"],\n\n  [\"neg\"],\n]\n";

    #[test]
    fn rows_are_found_on_their_lines() {
        assert_eq!(row_lines(TABLE), [11, 13]);
        assert_eq!(row_lines("rows = [[\"a\"], [\"b\"]]"), [1, 1]);
        assert_eq!(row_lines("rows_from = \"values\""), Vec::<usize>::new());
    }

    #[test]
    fn the_map_lists_each_case_under_each_section() {
        let mut found = entries("int/abs/basic-one.kav", KAV, &[]);
        found.extend(entries("int/edges.cases.toml", TABLE, &[]));
        found.extend(entries("int/README.md", "# int", &[]));
        let want = r#"{
  "5.6": [
    {"path": "int/abs/basic-one", "file": "tests/usage/int/abs/basic-one.kav", "line": 1, "item": "int.abs", "category": "basic", "about": "abs of \"-5\" is 5.", "kind": "positive"}
  ],
  "14.2": [
    {"path": "int/abs/basic-one", "file": "tests/usage/int/abs/basic-one.kav", "line": 1, "item": "int.abs", "category": "basic", "about": "abs of \"-5\" is 5.", "kind": "positive"},
    {"path": "int/edges#abs", "file": "tests/usage/int/edges.cases.toml", "line": 11, "item": "int.abs", "category": "edges", "about": "abs # at its edge", "kind": "failure"},
    {"path": "int/edges#neg", "file": "tests/usage/int/edges.cases.toml", "line": 13, "item": "int.neg", "category": "edges", "about": "neg # at its edge", "kind": "failure"}
  ]
}
"#;
        assert_eq!(json(found), want);
    }
}
