// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The forms of two mistakes in a function's body: a path that comes to
//! the end without the value the function must give (spec 4.1), and a
//! method that changes `self` (spec 2.5). Each declares the function it
//! needs, and the statement put in the program calls it.

use crate::mutate::Form;
use crate::program::{Gen, Ty};

/// A body for a function that takes `m_n: Int` and `m_o: Int?` and gives
/// a `String`: one path of it gives nothing in the mistake.
pub(crate) fn ending(g: &mut Gen) -> Form {
    let (name, bad, good) = broken(g);
    let (mut bad, mut good) = (bad, good);
    for _ in 0..g.rng.below(4) {
        let other = whole(g);
        let pick = g.rng.below(8);
        (bad, good) = (nest(pick, &bad, &other), nest(pick, &good, &other));
    }
    let n = g.expr(Ty::Int, 1);
    let place = g.rng.below(4);
    let declare = |body: &str| match place {
        0 => format!("fn m_end(m_n: Int, m_o: Int?) -> String {{\n{body}\n}}\n"),
        1 => format!(
            "type MEnd {{\n    k: Int\n\n    fn m_end(self, m_o: Int?) -> String {{\n    const m_n = self.k\n{body}\n}}\n}}\n\nfn m_end(m_n: Int, m_o: Int?) -> String {{\n    MEnd(k: m_n).m_end(m_o)\n}}\n"
        ),
        2 => format!(
            "fn m_end(m_n: Int, m_o: Int?) -> String {{\n    const m_v: String = if m_n > 2 {{\n{body}\n}} else {{\n    \"v\"\n}}\n    m_v\n}}\n"
        ),
        _ => format!(
            "fn m_call(f: fn(Int, Int?) -> String, n: Int, o: Int?) -> String {{\n    f(n, o)\n}}\n\nfn m_end(m_a: Int, m_b: Int?) -> String {{\n    m_call((m_n, m_o) => {{\n{body}\n}}, m_a, m_b)\n}}\n"
        ),
    };
    let call = vec![format!("print(m_end({n}, none))")];
    Form {
        name,
        code: "no-value or type-mismatch",
        bad: call.clone(),
        good: call,
        decls: Some((declare(&bad), declare(&good))),
    }
}

/// A body that gives nothing on some path, and the same one mended.
fn broken(g: &mut Gen) -> (&'static str, String, String) {
    let k = g.rng.below(6);
    let leave = format!("if m_n > {k} {{ return \"a\" }}");
    let ended = |bad: &str| (bad.to_string(), format!("{bad}\n\"z\""));
    let (name, (bad, good)) = match g.rng.below(10) {
        0 => (
            "if-without-else",
            (leave.clone(), format!("{leave} else {{ \"z\" }}")),
        ),
        1 => ("if-then-more", ended(&leave)),
        2 => ("empty", ended("")),
        3 => ("const", ended("const _m_x = m_n + 1")),
        4 => ("assign", ended("let m_x = m_n\nm_x += 1")),
        5 => ("for", ended("for _ in 0..m_n { return \"a\" }")),
        6 => (
            "while",
            ended(&format!("while m_n > {k} {{ return \"a\" }}")),
        ),
        7 => {
            let lines = |out: &str| {
                format!("while true {{\n{out}\nif m_n > {k} {{ return \"a\" }}\nreturn \"b\"\n}}")
            };
            let test = format!("if m_n == {k} {{ break }}");
            ("while-true", (lines(&test), lines("")))
        }
        8 => (
            "if-let",
            (
                "if let m_x = m_o { return `{m_x}` }".to_string(),
                "if let m_x = m_o { return `{m_x}` } else { return \"z\" }".to_string(),
            ),
        ),
        _ => ("assert", ended(&format!("assert m_n != {}", 1_000_000 + k))),
    };
    (name, bad, good)
}

/// A body that gives its value, or leaves, on every path.
fn whole(g: &mut Gen) -> String {
    const ALL: [&str; 6] = [
        "\"w\"",
        "return \"w\"",
        "panic(\"w\")",
        "while true { return \"w\" }",
        "if m_n > 1 { return \"w\" }\n\"x\"",
        "match m_n { 1 => return \"w\", _ => \"x\" }",
    ];
    ALL[g.rng.below(ALL.len())].to_string()
}

/// `body` put inside a statement whose other paths all give a value.
fn nest(pick: usize, body: &str, other: &str) -> String {
    match pick {
        0 => format!("if m_n > 1 {{\n{body}\n}} else {{\n{other}\n}}"),
        1 => format!("if m_n > 1 {{\n{other}\n}} else {{\n{body}\n}}"),
        2 => format!(
            "if m_n > 7 {{\n{other}\n}} else if m_n > 3 {{\n{body}\n}} else {{\n{other}\n}}"
        ),
        3 => format!("match m_n {{\n2 => {{\n{body}\n}}\n_ => {{\n{other}\n}}\n}}"),
        4 => format!("match m_n {{\n2 => {{\n{other}\n}}\n_ => {{\n{body}\n}}\n}}"),
        5 => format!("if let _m_y = m_o {{\n{body}\n}} else {{\n{other}\n}}"),
        6 => format!("if let _m_y = m_o {{\n{other}\n}} else {{\n{body}\n}}"),
        _ => format!("arena {{\n{body}\n}}"),
    }
}

/// A method that changes `self`; the twin changes a copy, `out`.
pub(crate) fn self_change(g: &mut Gen) -> Form {
    const WAYS: [(&str, &str); 19] = [
        ("field", "{}.n = 5"),
        ("add", "{}.n += 5"),
        ("item", "{}.xs[0] = 5"),
        ("slice", "{}.xs[0:1] = [5, 6]"),
        ("push", "{}.xs.push(5)"),
        ("pop", "const _ = {}.xs.pop()"),
        ("sort", "{}.xs.swap(0, 1)"),
        ("nested-push", "{}.rows[0].push(5)"),
        ("nested-item", "{}.rows[0][0] += 5"),
        ("dict-set", "{}.ages[\"a\"] = 5"),
        ("dict-remove", "{}.ages.remove(\"a\")"),
        ("set-add", "{}.seen.add(5)"),
        ("tuple", "{}.pair.1.push(5)"),
        ("inner-field", "{}.inner.k += 5"),
        ("inner-push", "{}.inner.ks.push(5)"),
        ("inout", "m_bump({}.n)"),
        ("inout-item", "m_bump({}.xs[0])"),
        ("two", "({}.n, {}.inner.k) = (5, 6)"),
        ("builder", "{}.text.push(\"a\")"),
    ];
    const AROUND: [&str; 6] = [
        "[]",
        "if out.n < 9 {\n[]\n}",
        "for _ in 0..2 {\n[]\n}",
        "while true {\n[]\nbreak\n}",
        "match out.n {\n100 => {}\n_ => {\n[]\n}\n}",
        "[1].for_each(_ => {\n[]\n})",
    ];
    let (name, way) = WAYS[g.rng.below(WAYS.len())];
    let around = AROUND[g.rng.below(AROUND.len())];
    let declare = |who: &str| {
        let change = around.replace("[]", &way.replace("{}", who));
        format!(
            "type MInner {{
    k: Int = 0
    ks: [Int] = []
}}

type MHeld {{
    n: Int = 1
    xs: [Int] = [1, 2]
    rows: [[Int]] = [[1], [2]]
    ages: {{String: Int}} = {{\"a\": 1}}
    seen: Set<Int> = Set.of(1)
    pair: (Int, [Int]) = (1, [2])
    inner: MInner = MInner()
    text: TextBuilder = TextBuilder()

    fn m_change(self) -> MHeld {{
        let out = self
        {change}
        out
    }}
}}

fn m_bump(inout n: Int) {{
    n += 1
}}
"
        )
    };
    let call = vec!["print(MHeld().m_change().n)".to_string()];
    Form {
        name,
        code: "cannot-change",
        bad: call.clone(),
        good: call,
        decls: Some((declare("self"), declare("out"))),
    }
}
