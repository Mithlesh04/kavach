// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus find`: cases by what they cover, one ID per line.
//!
//! - `find std.fs` gives every case whose `Item:` or `Uses:` names
//!   `std.fs` or something in it, as `std.fs.read`.
//! - `find Needs: net` gives every case with that header; `find Known-bug:`
//!   every case that has one. A table's keys count as its headers
//!   (`known_bug` is `Known-bug:`), and `About:` matches any part of it.
//!
//! A table whose every row matches is one line, with its count; else each
//! row that matches is its own line, `int/abs/edges#Int-zero`.

use super::case::{self, Row};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use toml::Table;

pub(super) fn find(root: &Path, query: &str) -> ExitCode {
    let query = Query::parse(query);
    let values = case::values(root);
    let mut count = 0;
    for path in super::files(root) {
        let rel = super::rel(root, &path);
        let Some(ext) = case::EXTENSIONS.iter().find(|e| rel.ends_with(**e)) else {
            continue;
        };
        let id = &rel[..rel.len() - ext.len()];
        for line in found_in(id, ext, &super::read(&path), &query, &values) {
            println!("{line}");
            count += 1;
        }
    }
    match count {
        0 => eprintln!("nothing found"),
        n => eprintln!("{n} found"),
    }
    ExitCode::SUCCESS
}

/// What to look for: an item, or a header and its value.
struct Query {
    header: Option<String>,
    value: String,
}

impl Query {
    fn parse(text: &str) -> Query {
        if let Some((name, value)) = text.split_once(':') {
            let name = header_name(name.trim());
            if case::is_header_name(&name) {
                return Query {
                    header: Some(name),
                    value: value.trim().to_string(),
                };
            }
        }
        Query {
            header: None,
            value: text.trim().to_string(),
        }
    }

    /// The headers this query reads.
    fn headers(&self) -> Vec<&str> {
        match &self.header {
            Some(h) => vec![h.as_str()],
            None => vec!["Item", "Uses"],
        }
    }

    fn matches(&self, fields: &BTreeMap<String, String>) -> bool {
        let wanted = self.value.as_str();
        match self.header.as_deref() {
            None => self
                .headers()
                .iter()
                .any(|h| fields.get(*h).is_some_and(|v| listed(v, wanted))),
            Some("About") => fields
                .get("About")
                .is_some_and(|v| v.to_lowercase().contains(&wanted.to_lowercase())),
            Some(h) => fields
                .get(h)
                .is_some_and(|v| wanted.is_empty() || listed(v, wanted)),
        }
    }
}

/// A table key, or a header typed in any case, as a `.kav` header's name:
/// `known_bug` is `Known-bug`, `needs` is `Needs`.
fn header_name(key: &str) -> String {
    let mut chars = key.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + &chars.as_str().replace('_', "-"),
        None => String::new(),
    }
}

/// Whether a list header (`string.trim, list.map`) names `wanted`, or
/// something inside it: `std.fs` names `std.fs.read`.
pub(super) fn listed(value: &str, wanted: &str) -> bool {
    value.split(',').map(str::trim).any(|v| {
        v == wanted
            || v.strip_prefix(wanted)
                .is_some_and(|rest| rest.starts_with('.'))
    })
}

/// The lines `find` prints for one case file.
fn found_in(id: &str, ext: &str, text: &str, query: &Query, values: &[Table]) -> Vec<String> {
    if ext == ".kav" {
        let hit = query.matches(&case::header(text));
        return if hit {
            vec![id.to_string()]
        } else {
            Vec::new()
        };
    }
    let Ok(table) = case::parse(text) else {
        return Vec::new();
    };
    let fields: BTreeMap<String, String> = (table.iter())
        .map(|(k, v)| (header_name(k), case::text(v)))
        .collect();
    let rows = match ext {
        ".cases.toml" => case::rows(&table, values),
        _ => Vec::new(),
    };
    if rows.is_empty() {
        let kind = if ext == ".matrix.toml" {
            "matrix"
        } else {
            "table"
        };
        let hit = query.matches(&fields);
        return if hit {
            vec![format!("{id} ({kind})")]
        } else {
            Vec::new()
        };
    }
    // A row's own values are put in first: `item = "{func}"`.
    let hits: Vec<&Row> = rows
        .iter()
        .filter(|row| {
            let filled: BTreeMap<String, String> = (query.headers().into_iter())
                .filter_map(|h| {
                    fields
                        .get(h)
                        .map(|v| (h.to_string(), case::fill(v, &row.vars)))
                })
                .collect();
            query.matches(&filled)
        })
        .collect();
    let n = rows.len();
    if hits.len() == n {
        let word = if n == 1 { "row" } else { "rows" };
        return vec![format!("{id} ({n} {word})")];
    }
    hits.iter().map(|r| format!("{id}#{}", r.id)).collect()
}

#[cfg(test)]
mod tests {
    use super::{Query, found_in, header_name};

    const KAV: &str = "// Item: string.split\n// Category: chain\n// About: Parts Trimmed\n\
                       // Uses: list.map, string.trim\n// Needs: files\n// expect output: a\n";

    const TABLE: &str = "item = \"std.math.{func}\"\nabout = \"x\"\nknown_bug = { sin = \"#1\" }\n\
                         columns = [\"func\"]\nrows = [[\"sin\"], [\"cos\"]]\n";

    #[test]
    fn header_names_are_written_as_in_a_case() {
        for (key, name) in [
            ("known_bug", "Known-bug"),
            ("needs", "Needs"),
            ("Uses", "Uses"),
        ] {
            assert_eq!(header_name(key), name);
        }
    }

    #[test]
    fn a_case_is_found_by_item_uses_or_header() {
        for (query, found) in [
            ("string.split", true),
            ("string", true),
            ("string.trim", true),
            ("list", true),
            ("str", false),
            ("needs: files", true),
            ("Needs: net", false),
            ("Needs:", true),
            ("Known-bug:", false),
            ("About: parts trim", true),
            ("Category: chain", true),
        ] {
            let lines = found_in("s/split/chain-x", ".kav", KAV, &Query::parse(query), &[]);
            assert_eq!(lines.len(), usize::from(found), "{query}");
        }
    }

    #[test]
    fn a_table_is_found_whole_or_by_row() {
        for (query, lines) in [
            ("std.math", vec!["m/trig (2 rows)"]),
            ("std.math.cos", vec!["m/trig#cos"]),
            ("Known-bug:", vec!["m/trig (2 rows)"]),
            ("std.fs", vec![]),
        ] {
            let found = found_in("m/trig", ".cases.toml", TABLE, &Query::parse(query), &[]);
            assert_eq!(found, lines, "{query}");
        }
        let matrix = found_in("m/all", ".matrix.toml", TABLE, &Query::parse("std.fs"), &[]);
        assert!(matrix.is_empty(), "{matrix:?}");
        let matrix = found_in(
            "m/all",
            ".matrix.toml",
            TABLE,
            &Query::parse("About: X"),
            &[],
        );
        assert_eq!(matrix, ["m/all (matrix)"]);
    }
}
