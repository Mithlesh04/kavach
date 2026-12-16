// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus show <id>`: one case. A hand-written case or a matrix is
//! printed as it is; a table's row, `int/abs/edges#Int-zero`, is printed
//! as the program the tool makes of it, with its headers as a `.kav`
//! case has them; a table without a row lists its rows' IDs. A matrix's
//! combination, `list/shapes#bind=const,fill=one`, is printed as the
//! program the runner makes of it.

use super::case::{self, Row};
use super::corpus::Corpus;
use std::collections::BTreeMap;
use std::process::ExitCode;
use toml::{Table, Value};

/// A table's keys that become one header line each, in format.md's order.
const HEADERS: [(&str, &str); 17] = [
    ("item", "Item"),
    ("category", "Category"),
    ("about", "About"),
    ("spec", "Spec"),
    ("since", "Since"),
    ("source", "Source"),
    ("schema", "Schema"),
    ("uses", "Uses"),
    ("changed", "Changed"),
    ("deprecated", "Deprecated"),
    ("needs", "Needs"),
    ("only", "Only"),
    ("check", "Check"),
    ("budget_ms", "Budget-ms"),
    ("trace", "Trace"),
    ("ticks", "Ticks"),
    ("main", "Main"),
];

/// How many IDs the answer to a wrong one lists.
const MOST_IDS: usize = 200;

pub(super) fn show(corpus: &Corpus, id: &str) -> ExitCode {
    let root = &corpus.root;
    let id = id.replace('\\', "/");
    let id = id.strip_prefix("tests/usage/").unwrap_or(&id);
    let (base, row) = match id.split_once('#') {
        Some((base, row)) => (base, Some(row)),
        None => (id, None),
    };
    let base = case::EXTENSIONS
        .iter()
        .find_map(|ext| base.strip_suffix(ext))
        .unwrap_or(base);
    let Some(ext) = case::EXTENSIONS
        .iter()
        .find(|ext| root.join(format!("{base}{ext}")).is_file())
    else {
        return fail(&format!("no case `{base}` in the corpus"));
    };
    let text = super::read(&root.join(format!("{base}{ext}")));
    match (*ext, row) {
        (".cases.toml", _) => table(&corpus.values, base, &text, row),
        (_, None) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        (".kav", Some(_)) => fail(&format!("`{base}` is a hand-written case: it has no rows")),
        (_, Some(wanted)) => {
            let Ok(matrix) = case::parse(&text) else {
                return fail(&format!("{base}.matrix.toml can't be read"));
            };
            let combos = super::matrix::Combos::read(&text, &matrix, &corpus.values);
            let count = combos.len(usize::MAX);
            match (0..count)
                .map(|n| combos.get(n))
                .find(|(_, row)| row.id == wanted)
            {
                Some((table, row)) => {
                    print!("{}", expand(&table, &row));
                    ExitCode::SUCCESS
                }
                None => {
                    let ids = (0..count.min(MOST_IDS)).map(|n| combos.get(n).1.id);
                    let ids: Vec<String> = ids.collect();
                    let more = if count > MOST_IDS { " …" } else { "" };
                    fail(&format!(
                        "no combination `{wanted}` in {base}.matrix.toml; it has {count}: {}{more}",
                        ids.join(" ")
                    ))
                }
            }
        }
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(2)
}

/// A table's row as a program, or the IDs of its rows.
fn table(values: &[Table], base: &str, text: &str, wanted: Option<&str>) -> ExitCode {
    let table = match case::parse(text) {
        Ok(t) => t,
        Err(e) => return fail(&format!("{base}.cases.toml: {e}")),
    };
    let rows = case::rows(&table, values);
    let Some(wanted) = wanted else {
        for row in &rows {
            println!("{base}#{}", row.id);
        }
        return ExitCode::SUCCESS;
    };
    // An ID may be written as the row's first column, or as made safe.
    let found = (rows.iter()).find(|r| r.id == wanted || case::id_part(&r.id) == wanted);
    match found {
        Some(row) => {
            print!("{}", expand(&table, row));
            ExitCode::SUCCESS
        }
        None => fail(&format!(
            "no row `{wanted}` in {base}.cases.toml; `kavach-usage-corpus show {base}` lists them"
        )),
    }
}

/// `text`'s lines as a header's block: each after `//`, indented by four.
fn block(text: &str, out: &mut Vec<String>) {
    for line in text.lines() {
        out.push(match line {
            "" => "//".to_string(),
            line => format!("//     {line}"),
        });
    }
}

/// One row of a table, as a `.kav` case: headers, then the program.
pub(super) fn expand(table: &Table, row: &Row) -> String {
    let vars = &row.vars;
    let get = |key: &str| {
        // A list, as `check` takes one, is one header: its words.
        let words = case::texts(Some(table.get(key)?)).join(", ");
        Some(case::fill(&words, vars))
    };
    let all = |key: &str| -> Vec<String> {
        let found = case::texts(table.get(key));
        found.iter().map(|t| case::fill(t, vars)).collect()
    };
    let mut out = Vec::new();
    for (key, name) in HEADERS {
        if let Some(value) = get(key) {
            // A header is one line: a row's value may hold several.
            out.push(format!("// {name}: {}", value.replace('\n', " ")));
        }
    }
    // `known_bug_on` names the engine (`native` or `interp`) of a row's
    // bug, in the same shapes as `known_bug`: a table by row, or a text.
    let engine = match table.get("known_bug_on") {
        Some(Value::Table(on)) => on.get(&row.id).map(case::text),
        Some(on) => Some(case::text(on)),
        None => None,
    };
    let bug = match table.get("known_bug") {
        Some(Value::Table(bugs)) => bugs.get(&row.id).map(case::text),
        Some(bug) => Some(case::text(bug)),
        None => None,
    };
    if let Some(bug) = bug {
        match engine {
            Some(engine) => out.push(format!("// Known-bug: {engine}: {bug}")),
            None => out.push(format!("// Known-bug: {bug}")),
        }
    }
    for fixture in all("fixtures") {
        out.push(format!("// Fixture: {fixture}"));
    }
    if let Some(stages) = get("stages") {
        out.push(format!("// Stages: {stages}"));
    }
    if let Some(Value::Table(env)) = table.get("env") {
        let pairs: Vec<String> = (env.iter())
            .map(|(k, v)| {
                format!(
                    "{}={}",
                    case::fill(k, vars),
                    case::fill(&case::text(v), vars)
                )
            })
            .collect();
        out.push(format!("// Env: {}", pairs.join(" ")));
    }
    for command in all("command") {
        out.push(format!("// Command: {command}"));
    }
    if let Some(stdin) = get("stdin") {
        out.push("// Stdin:".to_string());
        block(&stdin, &mut out);
    }
    if let Some(Value::Table(files)) = table.get("files") {
        for (path, body) in files {
            out.push(format!("// File: {}", case::fill(path, vars)));
            block(&case::fill(&case::text(body), vars), &mut out);
        }
    }
    match table.get("fix") {
        Some(Value::Table(fixes)) => {
            for (path, body) in fixes {
                out.push(format!("// Fix: {}", case::fill(path, vars)));
                block(&case::fill(&case::text(body), vars), &mut out);
            }
        }
        Some(fix) => {
            out.push("// Fix:".to_string());
            block(&case::fill(&case::text(fix), vars), &mut out);
        }
        None => {}
    }
    let args = all("args");
    if !args.is_empty() {
        out.push(format!("// args: {}", args.join(" ")));
    }
    expect_lines(table, vars, &mut out);
    let program = get("template").unwrap_or_default();
    format!("{}\n\n{program}", out.join("\n"))
}

/// The `expect_` keys as the `// expect` lines of a `.kav` case.
fn expect_lines(table: &Table, vars: &BTreeMap<String, String>, out: &mut Vec<String>) {
    // A row's value may hold `\n`, written as two characters in a
    // literal string: in the lines a case prints, it breaks the line.
    let broken: BTreeMap<String, String> = (vars.iter())
        .map(|(k, v)| (k.clone(), v.replace("\\n", "\n")))
        .collect();
    let lines = |key: &str| -> Vec<String> {
        let found = case::texts(table.get(key));
        let filled = found.iter().map(|t| case::fill(t, &broken));
        filled
            .flat_map(|t| t.split('\n').map(str::to_string).collect::<Vec<_>>())
            .collect()
    };
    let yes = |key: &str| table.get(key).and_then(Value::as_bool) == Some(true);
    for line in lines("expect_output") {
        out.push(format!("// expect output: {line}"));
    }
    if let Some(code) = table.get("expect_exit") {
        out.push(format!("// expect exit: {}", case::text(code)));
    }
    if let Some(panic) = table.get("expect_panic") {
        match case::fill(&case::text(panic), vars) {
            text if text.is_empty() => out.push("// expect panic".to_string()),
            text => out.push(format!("// expect panic: {text}")),
        }
    }
    if yes("expect_compile_error") {
        out.push("// expect compile error".to_string());
    }
    if yes("expect_warning") {
        out.push("// expect warning".to_string());
    }
    for line in lines("expect_stderr") {
        out.push(format!("// expect stderr: {line}"));
    }
    if let Some(test) = table.get("expect_test").and_then(Value::as_str) {
        out.push(format!("// expect test {}", case::fill(test, vars)));
    }
}

#[cfg(test)]
mod tests {
    use super::expand;
    use crate::case;

    const TABLE: &str = r##"schema = 1
item = "int.abs"
category = "edges"
about = "abs of {value} is {shown}."
spec = "14.2"
since = "1.0.0"
source = "ai"
known_bug = { "Int-zero" = "#12" }
env = { KAVACH_CORES = "{cores}" }
files = { "kavach.toml" = '''
[package]

name = "{case}"
''' }
template = '''
fn main() {
    print(`{{ {value}.abs() }}`)
}
'''
expect_output = ["{shown}", "done\nend"]
expect_panic = ""
expect_test = "{test}"
columns = ["case", "value", "shown", "cores", "test"]
rows = [
  ["Int-zero", "0", "0", "2", "fail"],
  ["Int-minus", "-5", "5", "1", "pass"],
]
"##;

    #[test]
    fn a_row_becomes_a_case_with_its_headers() {
        let table = case::parse(TABLE).unwrap();
        let rows = case::rows(&table, &[]);
        let want = "// Item: int.abs
// Category: edges
// About: abs of 0 is 0.
// Spec: 14.2
// Since: 1.0.0
// Source: ai
// Schema: 1
// Known-bug: #12
// Env: KAVACH_CORES=2
// File: kavach.toml
//     [package]
//
//     name = \"Int-zero\"
// expect output: 0
// expect output: done
// expect output: end
// expect panic
// expect test fail

fn main() {
    print(`{ 0.abs() }`)
}
";
        assert_eq!(expand(&table, &rows[0]), want);
        let second = expand(&table, &rows[1]);
        assert!(!second.contains("Known-bug"), "{second}");
        assert!(second.contains("// About: abs of -5 is 5.\n"), "{second}");
    }

    #[test]
    fn a_rows_bug_may_name_its_engine() {
        let with = |on: &str| {
            let text = TABLE.replace(
                "known_bug = { \"Int-zero\" = \"#12\" }",
                &format!("known_bug = {{ \"Int-zero\" = \"#12\", \"Int-minus\" = \"#13\" }}\n{on}"),
            );
            let table = case::parse(&text).unwrap();
            let rows = case::rows(&table, &[]);
            (expand(&table, &rows[0]), expand(&table, &rows[1]))
        };
        // A table by row: only the named row is per-engine.
        let (zero, minus) = with("known_bug_on = { \"Int-zero\" = \"native\" }");
        assert!(zero.contains("// Known-bug: native: #12\n"), "{zero}");
        assert!(minus.contains("// Known-bug: #13\n"), "{minus}");
        // A text: every marked row.
        let (zero, minus) = with("known_bug_on = \"interp\"");
        assert!(zero.contains("// Known-bug: interp: #12\n"), "{zero}");
        assert!(minus.contains("// Known-bug: interp: #13\n"), "{minus}");
        // Without `known_bug` there is no mark: the reason lives there.
        let text = TABLE.replace(
            "known_bug = { \"Int-zero\" = \"#12\" }",
            "known_bug_on = \"native\"",
        );
        let table = case::parse(&text).unwrap();
        let rows = case::rows(&table, &[]);
        assert!(!expand(&table, &rows[0]).contains("Known-bug"));
    }
}
