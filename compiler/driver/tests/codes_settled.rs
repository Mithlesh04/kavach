// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The codes of messages settled after `codes.rs` (spec 13.6).

use kavach_driver::{Options, Severity, compile};

/// The first error's code and text for `src`, compiled as `name`.
fn first_error(src: &str, name: &str) -> (&'static str, String) {
    let c = compile(src, name, Options::default());
    let first = (c.messages.iter())
        .find(|m| m.severity == Severity::Error)
        .unwrap_or_else(|| panic!("no error for:\n{src}"));
    (first.code, first.text.clone())
}

/// The kinds settled with the spec's chapters 8 to 14 (13.6): numbers out
/// of range and what must be written in the code, a missing order, and
/// another language's dict.
#[test]
fn numbers_orders_and_written_parts_have_their_kinds() {
    let main = "\nfn main() {}\n";
    for (src, words, code) in [
        (
            "fn f() uses Net(port: 70_000) {}",
            "the port as a whole",
            "literal",
        ),
        (
            "fn f(p: Int) uses Net(port: p) {}",
            "the port as a whole",
            "capability",
        ),
        (
            "fn f(h: String) uses Net(host: h) {}",
            "the host as plain text",
            "capability",
        ),
        (
            "fn f(d: String) uses Fs(d) {}",
            "the folder as plain text",
            "capability",
        ),
        (
            "fn f(x: Int<bits: 70_000>) {}",
            "a width is from 1",
            "literal",
        ),
        ("fn f(x: Int<range: 5..5>) {}", "is empty", "literal"),
        ("fn f(x: Bytes<3>) {}", "has a name", "arguments"),
        (
            "type G<T, n: Int> {\n    xs: [T]\n}\n\nfn f(x: G<Int>) {}",
            "needs its number",
            "arguments",
        ),
        (
            "fn f(n: Int) {\n    const b: Bytes<len: n> = Bytes([1])\n    print(b)\n}",
            "a number in a type is",
            "literal",
        ),
        (
            "fn f() {\n    print(1.5.seconds)\n}",
            "a whole number of a unit",
            "literal",
        ),
        (
            "fn f() {\n    print([\"a\": 1])\n}",
            "written with braces",
            "not-kavach",
        ),
        (
            "fn f() {\n    const d: {String: Int} = [:]\n    print(d)\n}",
            "an empty dict",
            "not-kavach",
        ),
        (
            "type P {\n    x: Int\n}\n\nfn f(ps: [P]) {\n    print(ps.max_by(p => p))\n}",
            "values with an order",
            "operators",
        ),
        (
            "deprecated \"use B\"\nconst A = 3",
            "only goes before a function",
            "wrong-place",
        ),
        (
            "fn f() ! Error uses Ai {\n    print(try ask<Int>(\"x\", model: Model(name: \"m\", max_tokens: 200_000)))\n}",
            "from 1 to 128,000",
            "literal",
        ),
        (
            "fn f() ! Error uses Ai {\n    print(try ask<Bytes>(\"x\"))\n}",
            "answer with `Bytes`",
            "type-mismatch",
        ),
    ] {
        let (got, text) = first_error(&format!("{src}\n{main}"), "main.kav");
        assert!(text.contains(words), "{text}\n{src}");
        assert_eq!(got, code, "{text}\n{src}");
    }
}

/// What the docs session found in batch 12's rules and the docs' programs
/// (2026-12-16): patterns, branches with no value, and known text.
#[test]
fn patterns_branches_and_known_text_have_their_kinds() {
    let assigned = "fn f(k: Int) {\n    let n = 0\n    const x = match k {\n        1 => 5,\n        _ => n = k,\n    }\n    print(x, n)\n}";
    for (src, words, code) in [
        (
            "fn f() {\n    for [a] in [1, 2] {\n        print(a)\n    }\n}",
            "a list pattern takes a list apart",
            "type-mismatch",
        ),
        (
            "fn f() {\n    for {name} in [1, 2] {\n        print(name)\n    }\n}",
            "a record pattern takes a record apart",
            "type-mismatch",
        ),
        (
            assigned,
            "expected `Int`, but this returns nothing",
            "no-value",
        ),
        (
            &assigned.replace("n = k", "print(k)"),
            "one branch gives `Int` and another gives no value",
            "no-value",
        ),
        (
            &assigned.replace("const x =", "const x: Int ="),
            "expected `Int`, but this returns nothing",
            "no-value",
        ),
        (
            "fn ages() -> {String: Int} { {} }",
            "an empty dict is written `{:}`",
            "not-kavach",
        ),
        (
            "fn f() {\n    const d = Decimal(\"1e999999999\") catch _ => 0.0\n    print(d)\n}",
            "`1e999999999` is not a valid Decimal",
            "always-fails",
        ),
        // One rule for numbers (spec 13.6): where only some are allowed,
        // out of a type, and a call that always fails.
        (
            "fn f() {\n    on cores(0) for i in 0..2 {\n        print(i)\n    }\n}",
            "a loop runs on at least one core",
            "literal",
        ),
        (
            "fn f(xs: [Int]) {\n    print(on cores(0) xs.sort())\n}",
            "work runs on at least one core",
            "literal",
        ),
        (
            "use std.tensor\n\nfn f(t: Tensor<Float>) {\n    print(t.sum(axis: -1).items)\n}",
            "axes count from 0",
            "literal",
        ),
        (
            "fn half(x: Float32) -> Float32 {\n    x / 2.0\n}\n\nfn f(xs: [Float32]) uses Gpu {\n    print(on gpu(-1) xs.map(half))\n}",
            "GPUs are numbered from 0",
            "literal",
        ),
        (
            "fn f() {\n    const n: Int8 = 300\n    print(n)\n}",
            "doesn't fit in `Int8`",
            "type-mismatch",
        ),
        (
            "fn f() {\n    print(Int8(300))\n}",
            "300 doesn't fit in Int8",
            "always-fails",
        ),
        (
            "fn f() {\n    print(Int8(\"300\"))\n}",
            "`300` is not a valid Int8",
            "always-fails",
        ),
        (
            "fn f() {\n    const c: Char | Int = \"h\"\n    print(c)\n}",
            "expected `Char | Int`, found `String`",
            "type-mismatch",
        ),
        (
            "fn f(s: Stream<Int>) {\n    print(s[#3:].to_list())\n}",
            "a slice of it can't count from there",
            "type-mismatch",
        ),
        (
            "fn f() {\n    def double(n: int):\n        n * 2\n}",
            "write `const double = (n: …) => …`, with a type for each parameter",
            "not-kavach",
        ),
    ] {
        let (got, text) = first_error(&format!("{src}\n\nfn main() {{}}\n"), "main.kav");
        assert!(text.contains(words), "{text}\n{src}");
        assert_eq!(got, code, "{text}\n{src}");
    }
}

/// The program's own `type Error` takes only its own values, where
/// Kavach's takes any error (spec 1.15).
#[test]
fn an_own_error_type_is_told_from_the_builtin_one() {
    let own = "type Error {\n    why: String\n}\n\nfn f(x: Int) -> Int ! Error {\n";
    let help =
        "help: `Error` here is your type from line 1, not the built-in `Error` that any error fits";
    for body in [
        "    if x > 2 { fail \"too big\" }\n    x\n}\n",
        "    try Int(`{x}`)\n}\n",
    ] {
        let (_, text) = first_error(&format!("{own}{body}\nfn main() {{}}\n"), "main.kav");
        assert!(text.contains(help), "{text}");
    }
}

/// The call meant the function the variable hides (spec 1.15), so the
/// function gets no "never used" beside the error.
#[test]
fn a_function_hidden_where_it_is_called_is_not_unused() {
    let src = |last: &str| {
        format!(
            "fn total() -> Int {{\n    3\n}}\n\nfn main() {{\n    const total = 5\n    print({last})\n}}\n"
        )
    };
    let unused = |src: &str| {
        let c = compile(src, "main.kav", Options::default());
        c.messages.iter().any(|m| m.code == "unused")
    };
    assert!(!unused(&src("total()")));
    assert!(unused(&src("total")));
}
