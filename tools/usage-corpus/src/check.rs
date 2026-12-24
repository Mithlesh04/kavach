// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus check`: the rules of tests/usage/format.md that need no
//! compiler. Every folder has a README that lists its files; every case
//! has its headers, a known category that its file name starts with, and
//! `Fix:` when it is a `misuse` case; a table's rows fit its columns and
//! its first column is unique; a template puts in only columns and axis
//! fields. One line per problem.

use super::case::{self, VALUE_FIELDS};
use super::corpus::Corpus;
use super::runcase;
use std::collections::BTreeSet;
use std::process::ExitCode;
use toml::Value;

/// The headers every `.kav` case has.
const REQUIRED: [&str; 7] = [
    "Item", "Category", "About", "Spec", "Since", "Source", "Schema",
];

/// The keys every table and matrix has.
const TABLE_REQUIRED: [&str; 7] = [
    "schema", "item", "category", "about", "spec", "since", "source",
];

/// The longest file the repository takes (AGENTS.md, section 3).
const MOST_LINES: usize = 500;

pub(super) fn check(corpus: &Corpus) -> ExitCode {
    let found = problems(corpus);
    for problem in &found {
        println!("{problem}");
    }
    match found.len() {
        0 => eprintln!("no problems"),
        1 => eprintln!("1 problem"),
        n => eprintln!("{n} problems"),
    }
    ExitCode::from(u8::from(!found.is_empty()))
}

/// Every problem in the corpus, as `path: problem`.
fn problems(corpus: &Corpus) -> Vec<String> {
    let root = corpus.root.as_path();
    let mut out = Vec::new();
    for dir in corpus.folders() {
        let (files, _) = super::entries(&dir);
        let top = dir == root;
        let readme = files.iter().any(|f| f == "README.md");
        if !top && !readme {
            out.push(format!(
                "{}: folder without README.md",
                super::rel(root, &dir)
            ));
        }
        let listed = if readme {
            super::read(&dir.join("README.md"))
        } else {
            String::new()
        };
        for name in &files {
            let path = dir.join(name);
            let shown = super::rel(root, &path);
            let Ok(raw) = std::fs::read(path) else {
                out.push(format!("{shown}: can't be read"));
                continue;
            };
            let mut found = Vec::new();
            if raw.windows(2).any(|w| w == b"\r\n") {
                found.push("CRLF line ends".to_string());
            }
            let lines = raw.iter().filter(|&&b| b == b'\n').count();
            if lines > MOST_LINES {
                found.push(format!("{lines} lines, over {MOST_LINES}"));
            }
            if name != "README.md" && !top {
                if !listed.contains(name.as_str()) {
                    found.push("not listed in its folder's README".to_string());
                }
                let text = String::from_utf8_lossy(&raw);
                if name.ends_with(".kav") {
                    found.extend(kav_problems(corpus, &text, name));
                } else if name.ends_with(".toml") {
                    found.extend(table_problems(corpus, &text, name));
                }
            }
            out.extend(found.into_iter().map(|p| format!("{shown}: {p}")));
        }
    }
    out
}

/// A category that is no category or dimension, or that the file name
/// doesn't start with.
fn category_problems(corpus: &Corpus, category: &str, name: &str, out: &mut Vec<String>) {
    if category.is_empty() {
        return;
    }
    if !super::CATEGORIES.contains(&category)
        && !super::DIMENSIONS.contains(&category)
        && !corpus.categories.contains(category)
    {
        out.push(format!("unknown category `{category}`"));
    }
    if super::first_word(name) != category {
        out.push(format!(
            "the file name doesn't start with its category `{category}`"
        ));
    }
}

/// The problems of a hand-written case.
fn kav_problems(corpus: &Corpus, text: &str, name: &str) -> Vec<String> {
    let header = case::header(text);
    let mut out: Vec<String> = REQUIRED
        .iter()
        .filter(|h| !header.contains_key(**h))
        .map(|h| format!("no `{h}:` header"))
        .collect();
    let category = header.get("Category").map_or("", |c| c.trim());
    category_problems(corpus, category, name, &mut out);
    if category == "misuse" && !header.contains_key("Fix") {
        out.push("a misuse case without `Fix:`".to_string());
    }
    if let Some(since) = header.get("Since")
        && corpus.own
        && !is_release(since.trim())
    {
        out.push(format!(
            "`Since: {}`: a release, as 1.0.0 or 1.1.0",
            since.trim()
        ));
    }
    let case = runcase::parse("", "", text, true);
    fixture_problems(corpus, &case.fixtures, &mut out);
    main_problems(header.get("Main"), &mut out);
    out
}

/// `MAJOR.MINOR.PATCH`, from 1.0.0 on: the release a case came in.
fn is_release(v: &str) -> bool {
    let parts: Vec<_> = v.split('.').map(str::parse::<u32>).collect();
    matches!(parts.as_slice(), [Ok(major), Ok(_), Ok(_)] if *major >= 1)
}

/// A `Main:` that is no Kavach file inside the case's project.
fn main_problems(path: Option<&String>, out: &mut Vec<String>) {
    let Some(path) = path.map(|p| p.trim()) else {
        return;
    };
    let inside = path.split('/').all(|part| !["", ".", ".."].contains(&part));
    // A table's path may end in a column, `app/{file}`.
    let named = path.ends_with(".kav") || path.ends_with('}');
    if !inside || !named || path.contains(['\\', ':']) {
        out.push(format!(
            "`Main: {path}`: the path of a .kav file inside the case's project"
        ));
    }
}

/// A fixture the corpus doesn't have.
fn fixture_problems(corpus: &Corpus, names: &[String], out: &mut Vec<String>) {
    for name in names {
        if corpus.fixture(name).is_none() {
            out.push(format!("no fixture `fixtures/{name}.kav`"));
        }
    }
}

/// A text without its `use` lines: `use swarm.{World}` takes one name, and
/// looks like a placeholder for it.
fn without_imports(text: &str) -> String {
    let lines = text.lines().filter(|l| !l.trim_start().starts_with("use "));
    lines.collect::<Vec<_>>().join("\n")
}

/// The problems of a table or a matrix.
fn table_problems(corpus: &Corpus, text: &str, name: &str) -> Vec<String> {
    let table = match case::parse(text) {
        Ok(t) => t,
        Err(e) => return vec![format!("not valid TOML: {e}")],
    };
    let mut out: Vec<String> = TABLE_REQUIRED
        .iter()
        .filter(|k| !table.contains_key(**k))
        .map(|k| format!("no `{k}` key"))
        .collect();
    let category = table.get("category").map(case::text).unwrap_or_default();
    category_problems(corpus, &category, name, &mut out);
    fixture_problems(corpus, &case::texts(table.get("fixtures")), &mut out);
    main_problems(table.get("main").map(case::text).as_ref(), &mut out);
    let mut names: BTreeSet<String> = BTreeSet::new();
    if name.ends_with(".cases.toml") {
        let columns = case::texts(table.get("columns"));
        names.extend(columns.iter().cloned());
        if table.contains_key("rows_from") {
            names.extend(VALUE_FIELDS.map(String::from));
            let rows = case::rows(&table, &corpus.values);
            if rows.is_empty() && !corpus.values.is_empty() {
                out.push("`where` picks no entry of values.toml".to_string());
            }
            names.extend(rows.into_iter().flat_map(|row| row.vars.into_keys()));
        }
        let rows: Vec<Vec<String>> = (table.get("rows").and_then(Value::as_array))
            .into_iter()
            .flatten()
            .map(|row| case::texts(Some(row)))
            .collect();
        if !columns.is_empty()
            && let Some(row) = rows.iter().find(|r| r.len() != columns.len())
        {
            out.push(format!(
                "a row has {} values for {} columns: {}",
                row.len(),
                columns.len(),
                row.first().map_or("", String::as_str)
            ));
        }
        let firsts: Vec<&String> = rows.iter().filter_map(|r| r.first()).collect();
        let unique: BTreeSet<&String> = firsts.iter().copied().collect();
        if unique.len() != firsts.len() {
            out.push("the first column isn't unique".to_string());
        }
    } else if name.ends_with(".matrix.toml") {
        let axes = table.get("axes").and_then(Value::as_table);
        for (axis, values) in axes.into_iter().flatten() {
            names.insert(axis.clone());
            if let Some((_, count)) = super::matrix::range(values) {
                if count == 0 {
                    out.push(format!(
                        "the axis `{axis}`: range = [first, end] takes two whole numbers, the end after the first"
                    ));
                }
            } else if values.as_table().is_some() {
                names.extend(VALUE_FIELDS.iter().map(|f| format!("{axis}.{f}")));
                let fields = super::matrix::value_fields(axis, values, &corpus.values);
                if fields.is_empty() && !corpus.values.is_empty() {
                    out.push(format!("the axis `{axis}` picks no entry of values.toml"));
                }
                names.extend(fields);
            }
            let fields = values
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_table);
            for field in fields.flat_map(|v| v.keys()) {
                names.insert(format!("{axis}.{field}"));
            }
        }
        // Run axes, such as `cores`, may be put in too.
        let run = table.get("run").and_then(Value::as_table);
        names.extend(run.into_iter().flat_map(|r| r.keys().cloned()));
    }
    for name in case::texts(table.get("check")) {
        if !super::probe::CHECKS.contains(&name.as_str()) {
            out.push(format!("unknown check `{name}`"));
        }
    }
    let mut texts: Vec<String> = [
        "template",
        "about",
        "item",
        "budget_ms",
        "trace",
        "ticks",
        "main",
    ]
    .iter()
    .map(|k| table.get(*k).map(case::text).unwrap_or_default())
    .collect();
    if let Some(lines) = table.get("expect_output").and_then(Value::as_array) {
        texts.extend(lines.iter().map(case::text));
    }
    for key in ["files", "fix", "env"] {
        match table.get(key) {
            Some(Value::Table(map)) => {
                texts.extend(map.values().map(case::text));
                texts.extend(map.keys().cloned());
            }
            Some(Value::String(s)) => texts.push(s.clone()),
            _ => {}
        }
    }
    let unknown: BTreeSet<String> = texts
        .iter()
        .flat_map(|t| case::placeholders(&without_imports(t)))
        .filter(|n| !names.contains(n) && (corpus.own || n != "repo"))
        .collect();
    if !unknown.is_empty() && !names.is_empty() {
        let list: Vec<String> = unknown.into_iter().collect();
        out.push(format!(
            "puts in what is no column or axis: {}",
            list.join(", ")
        ));
    }
    if !table.contains_key("template") {
        out.push("no `template`".to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::Corpus;

    fn kav_problems(text: &str, name: &str) -> Vec<String> {
        super::kav_problems(&own(), text, name)
    }

    fn table_problems(text: &str, name: &str) -> Vec<String> {
        super::table_problems(&own(), text, name)
    }

    fn own() -> Corpus {
        Corpus::own(std::path::PathBuf::new())
    }

    const HEAD: &str = "// Item: int.abs\n// About: a\n// Spec: 14.2\n// Since: 1.0.0\n\
                        // Source: ai\n// Schema: 1\n";

    #[test]
    fn a_kav_case_s_problems() {
        for (category, name, extra, want) in [
            ("basic", "basic-one.kav", "", vec![]),
            (
                "misuse",
                "misuse-arg.kav",
                "",
                vec!["a misuse case without `Fix:`"],
            ),
            ("misuse", "misuse-arg.kav", "// Fix:\n//     x\n", vec![]),
            (
                "chain",
                "basic-one.kav",
                "",
                vec!["the file name doesn't start with its category `chain`"],
            ),
            (
                "tricks",
                "tricks-one.kav",
                "",
                vec!["unknown category `tricks`"],
            ),
            ("limits", "limits-past.kav", "", vec![]),
            ("forms", "forms-x.kav", "// Main: app/start.kav\n", vec![]),
            (
                "forms",
                "forms-x.kav",
                "// Main: ../start.kav\n",
                vec!["`Main: ../start.kav`: the path of a .kav file inside the case's project"],
            ),
        ] {
            let text = format!("{HEAD}// Category: {category}\n{extra}\nfn main() {{}}\n");
            assert_eq!(kav_problems(&text, name), want, "{name}");
        }
        let bare = kav_problems("// Item: x\n// Category: basic\n", "basic-x.kav");
        assert!(bare.contains(&"no `Since:` header".to_string()), "{bare:?}");
        let later = kav_problems(&format!("{HEAD}// Category: basic\n"), "basic-x.kav");
        assert!(later.is_empty(), "{later:?}");
        let text = HEAD.replace("1.0.0", "1.1.0") + "// Category: basic\n";
        assert!(kav_problems(&text, "basic-x.kav").is_empty());
        for bad in ["0.9.0", "1.1", "next"] {
            let text = HEAD.replace("1.0.0", bad) + "// Category: basic\n";
            assert_eq!(
                kav_problems(&text, "basic-x.kav"),
                vec![format!("`Since: {bad}`: a release, as 1.0.0 or 1.1.0")]
            );
        }
    }

    const KEYS: &str = "schema = 1\nitem = \"int\"\nabout = \"{type}\"\nspec = \"2.1\"\n\
                        since = \"1.0.0\"\nsource = \"ai\"\n";

    #[test]
    fn a_table_s_problems() {
        for (name, body, want) in [
            (
                "limits.cases.toml",
                "category = \"limits\"\ntemplate = '''{type} {{x}}'''\ncolumns = [\"type\"]\n\
                 rows = [[\"Int8\"], [\"Int16\"]]",
                vec![],
            ),
            (
                "limits.cases.toml",
                "category = \"limits\"\ntemplate = '''{size}'''\ncolumns = [\"type\"]\n\
                 rows = [[\"Int8\"], [\"Int8\", \"2\"]]",
                vec![
                    "a row has 2 values for 1 columns: Int8",
                    "the first column isn't unique",
                    "puts in what is no column or axis: size",
                ],
            ),
            (
                "limits.cases.toml",
                "category = \"limits\"\ntemplate = '''\nuse cars.{Car}\n{type}'''\n\
                 columns = [\"type\"]\nrows = [[\"Int8\"]]",
                vec![],
            ),
            (
                "limits.cases.toml",
                "category = \"limits\"\nmain = \"app/{type}\"\ntemplate = ''\n\
                 columns = [\"type\"]\nrows = [[\"a.kav\"]]",
                vec![],
            ),
            (
                "limits.cases.toml",
                "category = \"limits\"\nmain = \"/{file}\"\ntemplate = ''\n\
                 columns = [\"type\"]\nrows = [[\"a.kav\"]]",
                vec![
                    "`Main: /{file}`: the path of a .kav file inside the case's project",
                    "puts in what is no column or axis: file",
                ],
            ),
            (
                "limits.cases.toml",
                "category = \"limits\"\ntemplate = '''{min}'''\nrows_from = \"values\"",
                vec![],
            ),
            (
                "shapes.matrix.toml",
                "category = \"shapes\"\ntemplate = '''{bind} {elem.type} {fill.code} {cores}'''\n\
                 [axes]\nbind = [\"let\"]\nelem = { from = \"values\" }\n\
                 fill = [{ name = \"one\", code = \"[1]\" }]\n[run]\ncores = [1]",
                vec!["puts in what is no column or axis: type"],
            ),
            (
                "shapes-seeds.matrix.toml",
                "category = \"shapes\"\ntemplate = '''{seed} {cut} {seed.type}'''\n\
                 [axes]\nseed = { range = [0, 1000] }\ncut = { range = [5, 5] }",
                vec![
                    "the axis `cut`: range = [first, end] takes two whole numbers, the end after the first",
                    "puts in what is no column or axis: seed.type, type",
                ],
            ),
            (
                "ops.cases.toml",
                "category = \"limits\"\ncolumns = [\"type\"]\nrows = []",
                vec![
                    "the file name doesn't start with its category `limits`",
                    "no `template`",
                ],
            ),
        ] {
            assert_eq!(
                table_problems(&format!("{KEYS}{body}"), name),
                want,
                "{body}"
            );
        }
        let bad = table_problems("a = ", "x.cases.toml");
        assert!(bad[0].starts_with("not valid TOML: line "), "{bad:?}");
    }
}
