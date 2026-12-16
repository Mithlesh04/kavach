// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reading usage cases as tests/usage/format.md writes them: a `.kav`
//! case's headers, a table's rows, the values tables take rows from, and
//! the kind a case's `expect` lines give.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use toml::{Table, Value};

/// The fields of each type in `values.toml`, in format.md's order. A
/// row taken from there has them as its columns, `type` first.
pub(super) const VALUE_FIELDS: [&str; 7] =
    ["type", "family", "sample", "other", "shown", "min", "max"];

/// The extensions of the three kinds of case file.
pub(super) const EXTENSIONS: [&str; 3] = [".kav", ".cases.toml", ".matrix.toml"];

/// What a case checks, worked out from its `expect` lines (format.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Positive,
    Negative,
    Failure,
    Warning,
}

impl Kind {
    /// The word format.md and the README tables use.
    pub(super) fn word(self) -> &'static str {
        match self {
            Kind::Positive => "positive",
            Kind::Negative => "negative",
            Kind::Failure => "failure",
            Kind::Warning => "warning",
        }
    }
}

/// One row of a table: its ID (the first column) and its values by column.
pub(super) struct Row {
    pub(super) id: String,
    pub(super) vars: BTreeMap<String, String>,
}

/// A header's name: a capital letter, then letters and `-`.
pub(super) fn is_header_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_uppercase())
        && chars.all(|c| c.is_ascii_alphabetic() || c == '-')
}

/// The headers of a `.kav` case: the `// Name: value` lines of the
/// comment block at its top. `Fix:`, `File:` and `Stdin:` hold their text
/// on the lines after them, so only that they are there is kept.
pub(super) fn header(text: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("//") else {
            break;
        };
        let Some((name, value)) = rest.trim_start().split_once(':') else {
            continue;
        };
        if !is_header_name(name) {
            continue;
        }
        let value = value.strip_prefix(char::is_whitespace).unwrap_or(value);
        let value = match name {
            "Fix" | "File" | "Stdin" => "",
            _ => value,
        };
        found
            .entry(name.to_string())
            .or_insert_with(|| value.to_string());
    }
    found
}

/// A table or matrix file, read; the error names its line.
pub(super) fn parse(text: &str) -> Result<Table, String> {
    text.parse::<Table>().map_err(|e| {
        let before = e.span().and_then(|s| text.get(..s.start)).unwrap_or(text);
        let line = before.matches('\n').count() + 1;
        format!("line {line}: {}", e.message().trim())
    })
}

/// A TOML value as text: a string as it is, anything else as TOML writes it.
pub(super) fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// A key that holds one text or a list of them, as a list.
pub(super) fn texts(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items.iter().map(text).collect(),
        Some(other) => vec![text(other)],
        None => Vec::new(),
    }
}

/// The `[[value]]` entries of `values.toml`, or none if it can't be read.
pub(super) fn values(root: &Path) -> Vec<Table> {
    values_in(&root.join("values.toml"))
}

/// The `[[value]]` entries of one file.
pub(super) fn values_in(path: &Path) -> Vec<Table> {
    let Ok(file) = parse(&super::read(path)) else {
        return Vec::new();
    };
    let entries = file.get("value").and_then(Value::as_array);
    entries
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .cloned()
        .collect()
}

/// A table's rows: its own `rows`, or with `rows_from`, the entries of
/// `values.toml` its `where` picks, with every field as a column. An entry
/// with a `name` has the fields it gives and is named by that; any other
/// is a type, with every field of `VALUE_FIELDS`, named by its `type`.
pub(super) fn rows(table: &Table, values: &[Table]) -> Vec<Row> {
    if table.contains_key("rows_from") {
        let pick = table.get("where").and_then(Value::as_table);
        return values
            .iter()
            .filter(|entry| pick.is_none_or(|pick| picked(entry, pick)))
            .map(|entry| {
                let mut vars: BTreeMap<String, String> =
                    entry.iter().map(|(f, v)| (f.clone(), text(v))).collect();
                if let Some(name) = vars.get("name") {
                    return Row {
                        id: name.clone(),
                        vars,
                    };
                }
                for field in VALUE_FIELDS {
                    vars.entry(field.to_string()).or_default();
                }
                Row {
                    id: vars["type"].clone(),
                    vars,
                }
            })
            .collect();
    }
    let columns = texts(table.get("columns"));
    let rows = table.get("rows").and_then(Value::as_array);
    rows.into_iter()
        .flatten()
        .map(|row| {
            let cells = texts(Some(row));
            Row {
                id: cells.first().cloned().unwrap_or_default(),
                vars: columns.iter().cloned().zip(cells).collect(),
            }
        })
        .collect()
}

/// Whether a `values.toml` entry has every field `pick` asks for; a list
/// takes any of its values.
fn picked(entry: &Table, pick: &Table) -> bool {
    pick.iter().all(|(field, wanted)| {
        let have = entry.get(field).map(text);
        match wanted {
            Value::Array(any) => any
                .iter()
                .any(|w| have.as_deref() == Some(text(w).as_str())),
            one => have.as_deref() == Some(text(one).as_str()),
        }
    })
}

/// `{name}` at the start of `text`, where a name is a letter or `_`, then
/// letters, digits, `_` and `.`: the name, and the text after it.
fn placeholder(text: &str) -> Option<(&str, &str)> {
    let inner = text.strip_prefix('{')?;
    let end = inner.find('}')?;
    let name = &inner[..end];
    let mut chars = name.chars();
    let first = chars.next()?;
    let named = (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.'));
    named.then_some((name, &inner[end + 1..]))
}

/// `text` with each `{name}` that names one of `vars` put in, and `{{`
/// and `}}` made a plain `{` and `}`. A value put in isn't read again.
pub(super) fn fill(text: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("{{") {
            out.push('{');
            rest = after;
        } else if let Some(after) = rest.strip_prefix("}}") {
            out.push('}');
            rest = after;
        } else if let Some((name, after)) = placeholder(rest)
            && let Some(value) = vars.get(name)
        {
            out.push_str(value);
            rest = after;
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// The names `text` puts in as `{name}`, leaving out `{{` and `}}`.
pub(super) fn placeholders(text: &str) -> BTreeSet<String> {
    let plain = text.replace("{{", "").replace("}}", "");
    let mut found = BTreeSet::new();
    let mut rest = plain.as_str();
    while let Some(at) = rest.find('{') {
        rest = &rest[at..];
        match placeholder(rest) {
            Some((name, after)) => {
                found.insert(name.to_string());
                rest = after;
            }
            None => rest = &rest[1..],
        }
    }
    found
}

/// The kind of a `.kav` case, from the `// expect` lines of its header.
pub(super) fn kav_kind(text: &str) -> Kind {
    let expects: Vec<&str> = text
        .lines()
        .take_while(|l| l.starts_with("//"))
        .filter_map(|l| l.strip_prefix("// expect "))
        .collect();
    let has = |word: &str| expects.iter().any(|e| e.starts_with(word));
    let exit_fails = expects
        .iter()
        .filter_map(|e| e.strip_prefix("exit:"))
        .any(|code| code.trim() != "0");
    if has("compile error") {
        Kind::Negative
    } else if has("panic") || has("test fail") || exit_fails {
        Kind::Failure
    } else if has("warning") {
        Kind::Warning
    } else {
        Kind::Positive
    }
}

/// The kind of a table's cases, from its `expect_` keys; a matrix's bad
/// value is read the same way.
pub(super) fn table_kind(table: &Table) -> Kind {
    let yes = |key: &str| table.get(key).and_then(Value::as_bool) == Some(true);
    let exit = table.get("expect_exit").and_then(Value::as_integer);
    let test = table.get("expect_test").and_then(Value::as_str);
    if yes("expect_compile_error") {
        Kind::Negative
    } else if table.contains_key("expect_panic") || test == Some("fail") || exit.unwrap_or(0) != 0 {
        Kind::Failure
    } else if yes("expect_warning") {
        Kind::Warning
    } else {
        Kind::Positive
    }
}

/// `text` with every character but ASCII letters, digits and `-` made
/// `-`, as a value goes into a case's ID (format.md).
pub(super) fn id_part(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn headers_are_read_until_the_comments_end() {
        let case = "// Item: int.abs\n// Category: misuse\n// Fix:\n//     print(1)\n\
                    // expect compile error\n\nfn main() {}\n// Late: no\n";
        let h = header(case);
        assert_eq!(h["Item"], "int.abs");
        assert_eq!(h["Category"], "misuse");
        assert_eq!(h["Fix"], "");
        assert!(!h.contains_key("Late"));
        assert!(!h.contains_key("expect compile error"));
    }

    #[test]
    fn placeholders_are_filled_once() {
        let v = vars(&[("type", "Int8"), ("min", "{max}"), ("elem.type", "Bool")]);
        for (text, filled) in [
            ("const lo: {type} = {min}", "const lo: Int8 = {max}"),
            ("print(`{{lo}}`)", "print(`{lo}`)"),
            ("{{{type}}}", "{Int8}"),
            ("[{elem.type}] {other} { x }", "[Bool] {other} { x }"),
            ("fn main() {\n}", "fn main() {\n}"),
        ] {
            assert_eq!(fill(text, &v), filled, "{text}");
        }
    }

    #[test]
    fn placeholders_leave_out_doubled_braces_and_blocks() {
        for (text, names) in [
            ("{type} {{lo}} {min}", vec!["min", "type"]),
            ("fn main() { print(1) }", vec![]),
            ("{a{b} {fill.code}", vec!["b", "fill.code"]),
            ("{1x} {_y}", vec!["_y"]),
        ] {
            let found: Vec<String> = placeholders(text).into_iter().collect();
            assert_eq!(found, names, "{text}");
        }
    }

    #[test]
    fn a_kav_case_s_kind_comes_from_its_expect_lines() {
        for (lines, kind) in [
            ("// expect output: 1", Kind::Positive),
            ("// expect compile error", Kind::Negative),
            ("// expect panic", Kind::Failure),
            ("// expect warning\n// expect panic: x", Kind::Failure),
            ("// expect exit: 3", Kind::Failure),
            ("// expect exit: 0", Kind::Positive),
            ("// expect test fail", Kind::Failure),
            ("// expect warning", Kind::Warning),
        ] {
            assert_eq!(
                kav_kind(&format!("// Item: x\n{lines}\n\nfn main() {{}}")),
                kind
            );
        }
    }

    #[test]
    fn a_table_s_kind_comes_from_its_expect_keys() {
        for (keys, kind) in [
            ("expect_output = [\"1\"]", Kind::Positive),
            ("expect_compile_error = true", Kind::Negative),
            ("expect_panic = \"\"", Kind::Failure),
            ("expect_exit = 2", Kind::Failure),
            ("expect_test = \"fail\"", Kind::Failure),
            ("expect_warning = true", Kind::Warning),
        ] {
            assert_eq!(table_kind(&parse(keys).unwrap()), kind, "{keys}");
        }
    }

    #[test]
    fn rows_come_from_the_table_or_from_values() {
        let values = parse(
            "[[value]]\ntype = \"Int8\"\nfamily = \"int\"\nmin = \"-128\"\n\
             [[value]]\ntype = \"Float\"\nfamily = \"float\"\n\
             [[value]]\ntype = \"Bool\"\nfamily = \"bool\"\n",
        )
        .unwrap();
        let values: Vec<Table> = values["value"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_table)
            .cloned()
            .collect();
        let own =
            parse("columns = [\"case\", \"n\"]\nrows = [[\"zero\", \"0\"], [\"one\", 1]]").unwrap();
        let own = rows(&own, &values);
        assert_eq!(own[1].id, "one");
        assert_eq!(own[1].vars["n"], "1");
        for (pick, ids) in [
            ("", vec!["Int8", "Float", "Bool"]),
            ("where = { family = \"int\" }", vec!["Int8"]),
            (
                "where = { family = [\"int\", \"bool\"] }",
                vec!["Int8", "Bool"],
            ),
        ] {
            let table = parse(&format!("rows_from = \"values\"\n{pick}")).unwrap();
            let found: Vec<String> = rows(&table, &values).into_iter().map(|r| r.id).collect();
            assert_eq!(found, ids, "{pick}");
        }
        assert_eq!(
            rows(&parse("rows_from = \"values\"").unwrap(), &values)[0].vars["min"],
            "-128"
        );
    }

    #[test]
    fn a_parse_error_names_its_line() {
        let e = parse("a = 1\nb = \n").unwrap_err();
        assert!(e.starts_with("line 2: "), "{e}");
    }

    #[test]
    fn an_id_keeps_letters_digits_and_dashes() {
        assert_eq!(id_part("Int<bits: 12>"), "Int-bits--12-");
        assert_eq!(id_part("many"), "many");
    }
}
