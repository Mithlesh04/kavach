// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if` and `for` items in a list literal (spec 2.2): each item is
//! checked against the list's item type, and `break` can't leave the
//! list's `for`.

use kavach_checker::{Options, check};

/// All errors from parsing, resolving and checking `src`.
fn errors(src: &str) -> Vec<String> {
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let syntax = parsed.errors.iter().map(|e| e.message.clone());
    let later = (resolved.errors.iter().chain(&checked.errors)).map(|e| e.message.clone());
    syntax.chain(later).collect()
}

/// Each case: source, and a part of the one error it must give (or
/// none).
#[test]
fn items_are_checked_as_the_list_type() {
    let cases: &[(&str, Option<&str>)] = &[
        (
            "fn f(c: Bool, xs: [Int]) -> [Int] { [0, if c { 1 }, for x in xs { x * 2 }] }",
            None,
        ),
        (
            "fn f(xs: [Int]) -> [String] { [for x in xs { x }] }",
            Some("expected `String`, found `Int`"),
        ),
        (
            "fn f(xs: [Int]) -> [Int] { [for x in xs { if x > 1 { break }\n x }] }",
            Some("can't leave the `for` of a list literal"),
        ),
        (
            "fn f(xs: [[Int]]) -> [Int] { [for r in xs { for x in r { x } }] }",
            None,
        ),
        (
            "fn f(xs: [Int]) -> [Int] { [for x in xs {\n for y in xs { if y > 1 { break } }\n x\n}] }",
            None,
        ),
        (
            "fn f(u: String?) -> [String] { [\"a\", if let n = u { n }] }",
            None,
        ),
    ];
    for (src, want) in cases {
        let got = errors(src);
        match want {
            None => assert!(got.is_empty(), "{src}: {got:?}"),
            Some(w) => assert!(got.iter().any(|e| e.contains(w)), "{src}: {got:?}"),
        }
    }
}
