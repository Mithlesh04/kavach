// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An error with a `context`, named by a `catch`: printed, it has its
//! context; used in any other way, it is a value of its own type (spec
//! 5.7).

use super::{TYPES, wrong};
use std::fmt::Write;

/// Each error type, an error of it, and uses of the error `e` a `catch`
/// names, each with what it prints.
type Uses = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

const USES: &[Uses] = &[
    (
        "Int",
        "7",
        &[
            ("e", "in: 7"),
            ("`{e}`", "in: 7"),
            ("e + 1", "8"),
            ("e == 7", "true"),
            ("[e]", "[7]"),
            ("same(e)", "7"),
        ],
    ),
    ("Float", "1.5", &[("e", "in: 1.5"), ("e * 2.0", "3.0")]),
    ("Decimal", "2.50", &[("e", "in: 2.50"), ("e * 2", "5.00")]),
    (
        "String",
        "\"bad\"",
        &[
            ("e", "in: bad"),
            ("e.upper()", "BAD"),
            ("e.len()", "3"),
            ("e == \"bad\"", "true"),
            ("e + \"!\"", "bad!"),
            ("same(e)", "bad"),
            (
                "[1, 2].map(n => `{n} {e} {e.len()}`)",
                "[\"1 in: bad 3\", \"2 in: bad 3\"]",
            ),
            ("called(() => `{e} {e.len()}`)", "in: bad 3"),
        ],
    ),
    (
        "[Int]",
        "[4, 5]",
        &[
            ("e", "in: [4, 5]"),
            ("e.len()", "2"),
            ("e[1]", "5"),
            ("e + [6]", "[4, 5, 6]"),
            ("e == [4, 5]", "true"),
        ],
    ),
    (
        "{String: Int}",
        "{\"a\": 1}",
        &[
            ("e", "in: {\"a\": 1}"),
            ("e[\"a\"] ?? 0", "1"),
            ("e.len()", "1"),
        ],
    ),
    (
        "(Int, String)",
        "(4, \"x\")",
        &[("e", "in: (4, \"x\")"), ("e.0 + 1", "5"), ("e.1", "x")],
    ),
    (
        "Spot",
        "Spot(name: \"r\", lines: [1])",
        &[
            ("e", "in: Spot(name: \"r\", lines: [1])"),
            ("e.name", "r"),
            ("e.lines.len()", "1"),
            ("same(e).name", "r"),
            ("[e]", "[Spot(name: \"r\", lines: [1])]"),
        ],
    ),
    (
        "FileError",
        "FileError.Missing(path: \"p\")",
        &[
            ("e", "in: Missing(path: \"p\")"),
            ("e.name()", "Missing"),
            ("e == FileError.Missing(path: \"p\")", "true"),
        ],
    ),
    (
        "Mixed",
        "FileError.Locked",
        &[
            ("e", "in: Locked"),
            ("e is FileError", "true"),
            ("e is SizeProblem", "false"),
        ],
    ),
];

#[test]
fn an_error_with_a_context_is_a_value_of_its_own_type() {
    let mut bad = Vec::new();
    for (i, (ty, value, uses)) in USES.iter().enumerate() {
        let mut src = format!(
            "{TYPES}fn same<T>(x: T) -> T {{
    x
}}

fn called(f: fn() -> String) -> String {{
    f()
}}

fn source(k: Int) -> Int ! {ty} {{
    if k == 1 {{
        fail {value}
    }}
    k
}}

fn wrapped(k: Int) -> Int ! {ty} {{
    try source(k) context \"in\"
}}

fn main() {{
    const n = wrapped(1) catch e => {{
"
        );
        let mut expected = String::new();
        for (code, shown) in *uses {
            let _ = writeln!(src, "        print({code})");
            let _ = writeln!(expected, "{shown}");
        }
        src.push_str("        5\n    }\n    print(n)\n}\n");
        expected.push_str("5\n");
        bad.extend(wrong(&format!("use-{i}"), &src, &expected));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}
