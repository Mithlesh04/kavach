// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus export --root <folder> [<id or folder>…]`: the
//! cases as a dataset, one JSON line each, in `dataset/` of the corpus's
//! output folder, in the same shards as the results. Nothing runs: what
//! the cases gave is in `results/`, and their trace lines, as their own
//! field, in `traces/` (docs/architecture/usage-tests.md, "The dataset
//! export"). Written new each time.

use super::batch::split;
use super::case::Kind;
use super::corpus::Corpus;
use super::count::{Estimate, estimate};
use super::map::quote;
use super::output::{Output, Shards, size};
use super::run::Options;
use super::runcase::RunCase;
use super::select::select;
use std::collections::BTreeMap;
use std::process::ExitCode;

pub(super) fn export(corpus: &Corpus, o: &Options) -> ExitCode {
    match written(corpus, o) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::from(2)
        }
    }
}

fn written(corpus: &Corpus, o: &Options) -> Result<String, String> {
    let output = Output::open(corpus)?;
    let picked = select(corpus, o);
    let mut all = Estimate::default();
    for p in &picked {
        all += estimate(corpus, p, &BTreeMap::new());
    }
    output.room(all.dataset, corpus.min_free)?;
    let dir = output.cleared("dataset")?;
    let mut lines = Shards::new(dir.clone(), corpus.shard_lines);
    let mut count = 0;
    for p in &picked {
        for k in 0..p.len() {
            let case = p.file.get(corpus, p.at(k));
            let written = lines.add(&case.id, &line(corpus, &case));
            written.map_err(|e| format!("{}: {e}", dir.display()))?;
            count += 1;
            if count % 100_000 == 0 {
                output.room(0, corpus.min_free)?;
            }
        }
    }
    Ok(format!(
        "{count} cases in {}, about {}",
        dir.display(),
        size(all.dataset)
    ))
}

/// One case as JSON. An optional header without a value is left out.
fn line(corpus: &Corpus, case: &RunCase) -> String {
    let mut out = format!(
        "{{\"schema\": 1, \"id\": {}, \"split\": \"{}\"",
        quote(&case.id),
        split(corpus, &case.id)
    );
    let mut add = |name: &str, value: String| out.push_str(&format!(", \"{name}\": {value}"));
    for (name, header) in [
        ("item", "Item"),
        ("category", "Category"),
        ("uses", "Uses"),
        ("about", "About"),
        ("spec", "Spec"),
        ("since", "Since"),
        ("changed", "Changed"),
        ("deprecated", "Deprecated"),
        ("source", "Source"),
        ("needs", "Needs"),
        ("known_bug", "Known-bug"),
        ("main", "Main"),
    ] {
        if !case.get(header).is_empty() {
            add(name, quote(case.get(header)));
        }
    }
    add("code", quote(&case.text));
    let map = |files: &[(String, String)]| {
        let files = files
            .iter()
            .map(|(p, t)| format!("{}: {}", quote(p), quote(t)));
        format!("{{{}}}", files.collect::<Vec<_>>().join(", "))
    };
    if !case.files.is_empty() {
        add("files", map(&case.files));
    }
    let kind = kind(case);
    add("kind", quote(kind.word()));
    let wrong = kind == Kind::Negative || case.get("Category") == "misuse";
    add("valid", (!wrong).to_string());
    if !case.fixes.is_empty() {
        let fixes = case.fixes.iter().map(|(path, text)| {
            let path = path.as_deref().unwrap_or(case.main_path());
            (path.to_string(), text.clone())
        });
        add("fix", map(&fixes.collect::<Vec<_>>()));
        let codes = case.marks().into_iter().map(|m| quote(&m.code));
        add(
            "codes",
            format!("[{}]", codes.collect::<Vec<_>>().join(", ")),
        );
    }
    let output: Vec<String> = case.expect.output.iter().map(|l| quote(l)).collect();
    let mut expect = vec![format!("\"output\": [{}]", output.join(", "))];
    let e = &case.expect;
    expect.extend(e.exit.map(|n| format!("\"exit\": {n}")));
    expect.extend((e.panic.as_ref()).map(|p| format!("\"panic\": {}", quote(p))));
    expect.extend(
        e.compile_error
            .then(|| "\"compile_error\": true".to_string()),
    );
    expect.extend(e.test.map(|ok| format!("\"test\": {ok}")));
    add("expect", format!("{{{}}}", expect.join(", ")));
    out.push('}');
    out
}

/// The kind a case's `expect` lines give (tests/usage/format.md).
fn kind(case: &RunCase) -> Kind {
    let e = &case.expect;
    if e.compile_error {
        Kind::Negative
    } else if e.panic.is_some() || e.test == Some(false) || e.exit.unwrap_or(0) != 0 {
        Kind::Failure
    } else if case.marks().iter().any(|m| m.severity == "warning") {
        Kind::Warning
    } else {
        Kind::Positive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_case_is_one_json_line_with_its_mistake_and_fix() {
        let text = "// Item: cors.policy\n// Category: misuse\n// About: A \"star\".\n\
                    // Spec: guide 5\n// Fix:\n//     ok()\n// expect compile error\n\n\
                    fn main() { no() } // error: arguments\n";
        let case = crate::runcase::parse("cors/policy/misuse-x", "x", text, true);
        let corpus = Corpus {
            eval_below: 255,
            ..Corpus::default()
        };
        let want = concat!(
            r#"{"schema": 1, "id": "cors/policy/misuse-x", "split": "eval", "#,
            r#""item": "cors.policy", "category": "misuse", "about": "A \"star\".", "spec": "guide 5", "#,
            r#""code": "fn main() { no() } // error: arguments\n", "kind": "negative", "valid": false, "#,
            r#""fix": {"misuse-x.kav": "ok()\n"}, "codes": ["arguments"], "#,
            r#""expect": {"output": [], "compile_error": true}}"#
        );
        assert_eq!(line(&corpus, &case), want);
        assert_eq!(split(&Corpus::default(), "x"), "train");
    }
}
