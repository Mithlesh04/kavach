// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The editor's grammar keeps step with the lexer: every reserved word
//! (spec 1.6) is colored as a word of its own by some rule of
//! `editors/vscode/syntaxes/kavach.tmLanguage.json`, so a keyword added
//! to the lexer and not to the grammar fails here.

use serde_json::Value;

const TOKENS: &str = include_str!("../../../compiler/lexer/src/token.rs");
const GRAMMAR: &str = include_str!("../../../editors/vscode/syntaxes/kavach.tmLanguage.json");

/// The words of the lexer's `keywords!` list: each `Name = "word"`.
fn keywords() -> Vec<&'static str> {
    let list = TOKENS
        .split("keywords! {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("the `keywords!` list in token.rs");
    list.split(',')
        .filter_map(|pair| pair.split('"').nth(1))
        .collect()
}

/// Every word in the grammar's `match` and `begin` patterns.
fn words(rule: &Value, out: &mut Vec<String>) {
    match rule {
        Value::Object(fields) => {
            for (key, value) in fields {
                if let ("match" | "begin", Value::String(pattern)) = (key.as_str(), value) {
                    out.extend(split(pattern));
                }
                words(value, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|i| words(i, out)),
        _ => {}
    }
}

/// The words of a pattern, with its escapes (`\b`, `\s`…) left out.
fn split(pattern: &str) -> Vec<String> {
    let mut plain = String::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            chars.next();
            plain.push(' ');
        } else {
            plain.push(c);
        }
    }
    plain
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .map(str::to_string)
        .collect()
}

#[test]
fn every_keyword_is_in_the_grammar() {
    let found = keywords();
    assert!(found.len() > 40, "read the list: {found:?}");
    assert!(
        found.contains(&"fn") && found.contains(&"while"),
        "{found:?}"
    );
    let grammar: Value = serde_json::from_str(GRAMMAR).unwrap();
    let mut seen = Vec::new();
    words(&grammar, &mut seen);
    let missing: Vec<&str> = found
        .into_iter()
        .filter(|k| !seen.iter().any(|w| w == k))
        .collect();
    assert!(
        missing.is_empty(),
        "keywords the grammar doesn't color: {missing:?}"
    );
}
