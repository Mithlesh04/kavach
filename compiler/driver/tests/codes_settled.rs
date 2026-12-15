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
