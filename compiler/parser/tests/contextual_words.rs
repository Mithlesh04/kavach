// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every word the parser treats specially is in spec 1.6's table of
//! contextual keywords, so a reader can look each one up.

use std::path::Path;

/// Words of other languages, refused where they are that habit (spec
/// 13.6), the arguments of `uses Net(host: …, port: …)` (8.1), which
/// are names before a `:` as any argument's, and the method `.unwrap()`,
/// which ends a `?.` chain (2.7).
const OTHERS: &[&str] = &[
    "await",
    "mut",
    "elif",
    "include",
    "instanceof",
    "host",
    "port",
    "unwrap",
];

#[test]
fn spec_1_6_lists_every_word_the_parser_compares() {
    let spec = include_str!("../../../docs/spec/01-basics/06-keywords.md");
    let table = &spec[spec.find("| Word | Keyword only in |").expect("the table")..];
    let listed: Vec<&str> = (table.lines().skip(2))
        .take_while(|l| l.starts_with('|'))
        .flat_map(|l| {
            l.split('|')
                .nth(1)
                .expect("a column")
                .split('`')
                .skip(1)
                .step_by(2)
        })
        .collect();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut missing = Vec::new();
    for file in std::fs::read_dir(src).expect("the parser") {
        let path = file.expect("a file").path();
        // `habits.rs` and `other_….rs` hold only other languages' words.
        let name = path.file_name().expect("a name").to_string_lossy();
        if name == "habits.rs" || name.starts_with("other_") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        // `at_word("on")`, `word(at, "on")`, `text() == "only"`, and a
        // `match` arm on a word: `"can" => {`.
        for line in text.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            let compares = [
                "at_word(\"",
                "word(",
                "text() == \"",
                "text(n) == \"",
                "nth_text(",
            ];
            let arm = line.starts_with('"') && line.contains("=>");
            let pair = line.starts_with("(TokenKind::Ident, \"");
            if !(arm || pair || compares.iter().any(|c| line.contains(c))) {
                continue;
            }
            for word in line.split('"').skip(1).step_by(2) {
                let is_word = !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase());
                if is_word && !listed.contains(&word) && !OTHERS.contains(&word) {
                    missing.push(format!("`{word}` in {}", path.display()));
                }
            }
        }
    }
    assert!(missing.is_empty(), "not in spec 1.6's table: {missing:#?}");
}
