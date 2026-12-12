// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus gaps [spec | group | group/item]`: what the corpus
//! lacks. With no argument, the items' gaps and then the spec's; `spec`
//! gives only the spec's sections and functions no case covers
//! (spec_gaps.rs).
//!
//! An item folder accounts for each category of format.md with a case,
//! or with a README row that links one or says `n/a` with its reason; it
//! has a positive case and a negative or failure case, unless its README
//! marks both `misuse` and `fails` `n/a` (an experimental item, spec
//! 12.8). A type family's group accounts for its dimensions the same
//! way. A `habits` folder is a language, not an item, so it only needs a
//! case. Until the item catalog exists (docs/architecture/usage-tests.md),
//! every item needs every category, and `shapes` isn't asked for, as which
//! types are collections comes from the catalog.

use super::case::{self, Kind};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;
use toml::Value;

/// The groups that are no type family (format.md, "Where a test goes").
const NOT_TYPES: [&str; 6] = [
    "syntax",
    "operators",
    "habits",
    "kavach-cli",
    "kavach-toml",
    "gpu",
];

/// The dimensions every type family has.
const TYPE_DIMENSIONS: [&str; 5] = ["limits", "literals", "declare", "convert", "ops"];

const KINDS: [Kind; 4] = [Kind::Positive, Kind::Negative, Kind::Failure, Kind::Warning];

pub(super) fn gaps(root: &Path, only: Option<&str>) -> ExitCode {
    let only = only.map(|o| o.replace('\\', "/").trim_matches('/').to_string());
    let only = only.as_deref();
    let mut count = 0;
    let groups = if only == Some("spec") {
        Vec::new()
    } else {
        super::entries(root).1
    };
    for group in groups {
        if only.is_some_and(|o| o.split('/').next() != Some(group.as_str())) {
            continue;
        }
        let dir = root.join(&group);
        let mut found: Vec<(String, String)> = Vec::new();
        if !NOT_TYPES.contains(&group.as_str()) && !group.starts_with("std-") {
            let lacking = missing(&covered(&dir).words, &TYPE_DIMENSIONS);
            if !lacking.is_empty() {
                found.push((group.clone(), format!("no {}", lacking.join(", "))));
            }
        }
        for item in super::entries(&dir).1 {
            let facts = item_facts(&covered(&dir.join(&item)), group == "habits");
            let path = format!("{group}/{item}");
            found.extend(facts.into_iter().map(|f| (path.clone(), f)));
        }
        for (path, fact) in found {
            if only.is_none_or(|o| path == o || path.starts_with(&format!("{o}/"))) {
                println!("{path}: {fact}");
                count += 1;
            }
        }
    }
    if only.is_none_or(|o| o == "spec") {
        for fact in super::spec_gaps::spec_gaps(root) {
            println!("{fact}");
            count += 1;
        }
    }
    match count {
        0 => eprintln!("no gaps"),
        1 => eprintln!("1 gap"),
        n => eprintln!("{n} gaps"),
    }
    ExitCode::SUCCESS
}

/// What a folder accounts for.
#[derive(Default)]
struct Covered {
    /// Categories and dimensions.
    words: BTreeSet<String>,
    /// The kinds of its cases.
    kinds: BTreeSet<&'static str>,
    /// Its case files, and the cases its README links.
    cases: usize,
    /// The categories its README marks `n/a` with a reason.
    not_applicable: BTreeSet<String>,
}

/// A folder's case files and its README's rows.
fn covered(dir: &Path) -> Covered {
    let mut c = readme_rows(&super::read(&dir.join("README.md")));
    for name in super::entries(dir).0 {
        if !case::EXTENSIONS.iter().any(|e| name.ends_with(e)) {
            continue;
        }
        c.cases += 1;
        c.words.insert(super::first_word(&name).to_string());
        let text = super::read(&dir.join(&name));
        if name.ends_with(".kav") {
            c.kinds.insert(case::kav_kind(&text).word());
            continue;
        }
        let table = case::parse(&text).unwrap_or_default();
        c.kinds.insert(case::table_kind(&table).word());
        // A matrix's bad values carry their own `expect_` keys.
        let axes = table.get("axes").and_then(Value::as_table);
        let values = axes
            .into_iter()
            .flat_map(|a| a.values())
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(Value::as_table);
        for value in values {
            if value.keys().any(|k| k.starts_with("expect_")) {
                c.kinds.insert(case::table_kind(value).word());
            }
        }
    }
    c
}

/// The rows of a README table that link a case or say `n/a` with a reason:
/// `| Case | Category | Check | About |`, where a row may name several
/// categories (`nest, chain`) and the Check cell names kinds.
fn readme_rows(text: &str) -> Covered {
    let mut c = Covered::default();
    for line in text.lines().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let [_, first, words, check, about, ..] = cells.as_slice() else {
            continue;
        };
        let linked = first.starts_with('[');
        if !linked && !(*first == "n/a" && !about.is_empty()) {
            continue;
        }
        if linked {
            c.cases += 1;
            let named = KINDS
                .map(Kind::word)
                .into_iter()
                .filter(|k| check.contains(k));
            c.kinds.extend(named);
        }
        for word in words.split(',') {
            let word = word.trim().split([' ', ':', '(']).next().unwrap_or("");
            c.words.insert(word.to_string());
            if !linked {
                c.not_applicable.insert(word.to_string());
            }
        }
    }
    c
}

/// Which of `wanted` aren't in `words`.
fn missing<'a>(words: &BTreeSet<String>, wanted: &[&'a str]) -> Vec<&'a str> {
    wanted
        .iter()
        .copied()
        .filter(|w| !words.contains(*w))
        .collect()
}

/// What an item folder lacks.
fn item_facts(c: &Covered, habits: bool) -> Vec<String> {
    if c.cases == 0 {
        return vec!["no case".to_string()];
    }
    if habits {
        return Vec::new();
    }
    let mut out = Vec::new();
    let lacking = missing(&c.words, &super::CATEGORIES);
    if !lacking.is_empty() {
        out.push(format!("no {}", lacking.join(", ")));
    }
    if !c.kinds.contains("positive") {
        out.push("no positive case".to_string());
    }
    // An item that can't be misused and can't fail, as an experimental
    // item whose cases are `basic` only (spec 12.8), says so with `n/a`.
    let none_wrong = ["misuse", "fails"]
        .iter()
        .all(|w| c.not_applicable.contains(*w));
    if !c.kinds.contains("negative") && !c.kinds.contains("failure") && !none_wrong {
        out.push("no negative or failure case".to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{item_facts, missing, readme_rows};

    const README: &str = "# int.abs\n\nThe absolute value | not a row.\n\n\
        | Case | Category | Check | About |\n|---|---|---|---|\n\
        | [basic-one](basic-one.kav) | basic | positive | abs of 5 |\n\
        | n/a | layout | | made by the tool |\n\
        | n/a | types | | |\n\
        | [edges.cases.toml](edges.cases.toml) | nest, edges: empty | positive, 7 rows | edges |\n\
        | [conformance: a](../a.kav) | fails | conformance | linked |\n\
        | [stages-same](../stages-same.cases.toml) | stages (fake disk) | failure, 1 row | x |\n";

    #[test]
    fn a_readme_accounts_for_linked_rows_and_reasoned_n_a() {
        let c = readme_rows(README);
        let words: Vec<&str> = c.words.iter().map(String::as_str).collect();
        assert_eq!(
            words,
            ["basic", "edges", "fails", "layout", "nest", "stages"]
        );
        let kinds: Vec<&str> = c.kinds.iter().copied().collect();
        assert_eq!(kinds, ["failure", "positive"]);
        assert_eq!(c.cases, 4);
    }

    #[test]
    fn an_item_s_facts() {
        let c = readme_rows(README);
        let facts = item_facts(&c, false);
        assert_eq!(
            facts,
            ["no forms, inputs, types, chain, places, mix, misuse, recipes"]
        );
        assert!(item_facts(&c, true).is_empty());
        let empty = readme_rows("");
        assert_eq!(item_facts(&empty, true), ["no case"]);
        let only_good = readme_rows("| [a](a.kav) | basic | positive | a |\n");
        let facts = item_facts(&only_good, false);
        assert_eq!(facts[1..], ["no negative or failure case"]);
        let only_bad = readme_rows("| [a](a.kav) | basic | negative | a |\n");
        assert_eq!(item_facts(&only_bad, false)[1..], ["no positive case"]);
        let basic_only = readme_rows(
            "| [a](a.kav) | basic | positive | a |\n| n/a | misuse, fails | | experimental (12.8) |\n",
        );
        let facts = item_facts(&basic_only, false);
        assert_eq!(facts.len(), 1, "only the missing categories: {facts:?}");
    }

    #[test]
    fn missing_keeps_the_wanted_order() {
        let words = ["ops".to_string(), "limits".to_string()].into();
        let wanted = ["limits", "literals", "declare", "convert", "ops"];
        assert_eq!(missing(&words, &wanted), ["literals", "declare", "convert"]);
    }
}
