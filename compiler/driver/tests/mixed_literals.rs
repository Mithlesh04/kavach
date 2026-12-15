// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The help under a list or dict literal of several types (spec 2.6)
//! writes a type: each one, put where the help says, compiles.

use kavach_driver::{Options, Severity, compile};

const DECLARATIONS: &str = "use std.fs
use std.math

type Size = Small | Large

type User {
    name: String
}

type Box<T> {
    item: T
}

fn half(n: Int) -> Int {
    n / 2
}

";

/// Literals of several types, with the type the help writes for each.
const MIXED: &[(&str, &str)] = &[
    ("[\"a\", 2]", "[String | Int]"),
    ("[\"a\", 2, 3.05]", "[String | Int | Float]"),
    ("[\"a\", 2, 3, true, 4]", "[String | Int | Bool]"),
    ("[none, \"a\", 2]", "[String | Int | none]"),
    ("[2, \"a\", math.nan]", "[Int | String | Float]"),
    ("[Size.Small, User(name: \"Anna\")]", "[Size | User]"),
    ("[Box(item: 1), \"a\"]", "[Box<Int> | String]"),
    ("[(1, \"a\"), 2]", "[(Int, String) | Int]"),
    ("[(name: \"Liam\"), 2]", "[(name: String) | Int]"),
    ("[\"a\", half]", "[String | (fn(Int) -> Int)]"),
    ("[\"a\", Bytes([1]), Bytes([1, 2])]", "[String | Bytes]"),
    ("[fs.FsError.NotFound(path: \"a\"), 1]", "[FsError | Int]"),
    ("{\"a\": 1, \"b\": \"c\"}", "{String: Int | String}"),
    ("{1: 'a', 2: none, 3: 4}", "{Int: Char | Int | none}"),
    ("[\"a\", 2, 3.05, true]", "[Json]"),
    ("[\"a\", 2, 3.05, true, none]", "[Json]"),
    ("[1, [2, 3]]", "[Json]"),
    ("[[1], \"a\", [half(4)]]", "[Json]"),
    ("{\"a\": 1, \"b\": {\"c\": [2]}}", "{String: Json}"),
    ("[\"a\", 2, true, math.nan]", "[Unknown]"),
    ("[\"a\", 2, true, -math.inf]", "[Unknown]"),
    ("[\"a\", 2, true, User(name: \"Anna\")]", "[Unknown]"),
    ("[\"a\", 2, true, User(name: \"Anna\"), none]", "[Unknown?]"),
    ("[{1: \"a\"}, 2]", "[Unknown]"),
    ("{\"a\": [half], \"b\": 2}", "{String: Unknown}"),
];

fn errors(src: &str) -> Vec<String> {
    let compiled = compile(src, "mixed.kav", Options::default());
    (compiled.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| m.text.clone())
        .collect()
}

#[test]
fn every_type_the_help_writes_compiles() {
    for (literal, want) in MIXED {
        for (before, after, help) in [
            ("let xs = ", "", format!("`let xs: {want} = …`")),
            ("const xs = ", "", format!("`const xs: {want} = …`")),
            // Outside a `let` or `const`, the type alone.
            ("for x in ", " { print(x) }", format!("`{want}`")),
            ("print(", ")", format!("`{want}`")),
        ] {
            let src = format!("{DECLARATIONS}fn main() {{\n    {before}{literal}{after}\n}}\n");
            let found = errors(&src);
            assert_eq!(found.len(), 1, "one error for `{literal}`: {found:?}");
            let line = found[0].lines().last().unwrap_or_default();
            let line = line.split_once("write the type: ").map(|(_, w)| w);
            assert_eq!(line, Some(help.as_str()), "`{literal}`: {}", found[0]);
        }
        let src = format!(
            "{DECLARATIONS}fn main() {{\n    const xs: {want} = {literal}\n    print(xs.len())\n}}\n"
        );
        assert_eq!(errors(&src), [""; 0], "`{want}` for `{literal}`");
    }
}

/// Numbers of different types are nearly always a slip, and a literal
/// with a type of its own has nothing to write: no type is advised.
#[test]
fn no_type_is_advised_for_numbers_or_a_written_type() {
    for line in [
        "const xs = [1, 2.5]",
        "const xs = [2.5, 1]",
        "const d: Decimal = 1.5\n    const f: Float = 2.5\n    const xs = [d, f]",
        "const a: Int8 = 1\n    const b: Int = 2\n    const xs = {\"a\": a, \"b\": b}",
        "const xs: [String] = [\"a\", 2]",
        "const xs = [[], half]",
    ] {
        let src = format!("{DECLARATIONS}fn main() {{\n    {line}\n    print(xs.len())\n}}\n");
        for e in errors(&src) {
            assert!(!e.contains("write the type: "), "{line}: {e}");
        }
    }
}
