// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The types `llvm_frees.rs` writes programs about, and what each can do.

/// A type: its functions, and what makes, turns into another, reads (as
/// an `Int`) and changes a value of it. `X` is a value, `N` a number.
pub struct Kind {
    pub ty: &'static str,
    pub functions: &'static str,
    pub makes: &'static [&'static str],
    pub turns: &'static [&'static str],
    pub reads: &'static [&'static str],
    pub changes: &'static [&'static str],
}

pub const KINDS: [Kind; 8] = [
    Kind {
        ty: "Bytes",
        functions: "fn b_cut(x: Bytes, n: Int = 3) -> Bytes { x[:n] }
fn b_tail(x: Bytes, n: Int) -> Bytes { x[n:] }
fn b_grown(x: Bytes, n: Int) -> Bytes {
    let y = x
    y.push_varint(UInt64(n))
    y
}
fn b_size(x: Bytes) -> Int { x.len() }
fn b_sum(x: Bytes) -> Int {
    let t = 0
    for i in 0..x.len() { t += Int(x[i]) }
    t
}
fn b_first(x: Bytes) -> Int { if x.len() > 0 { Int(x[0]) } else { -1 } }
",
        makes: &[
            "\"ab\".bytes()",
            "\"abcdef\".bytes()",
            "Bytes([1, 2, 3])",
            "\"\".bytes()",
        ],
        turns: &[
            "b_cut(X)",
            "b_cut(X, n: N)",
            "b_tail(X, N)",
            "b_grown(X, N)",
            "X[:N]",
            "X[1:]",
            "(X + X)",
        ],
        reads: &["X.len()", "b_size(X)", "b_sum(X)", "b_first(X)"],
        changes: &[
            "X.push_varint(300)",
            "X = b_cut(X, n: N)",
            "X = \"q\".bytes()",
            "X += \"rs\".bytes()",
        ],
    },
    Kind {
        ty: "String",
        functions: "fn s_cut(x: String, n: Int) -> String { x[:n] }
fn s_grown(x: String, n: Int) -> String {
    let y = x
    y += `-{n}`
    y
}
fn s_size(x: String) -> Int { x.len() }
fn s_first(x: String) -> Int { if x.starts_with(\"a\") { 1 } else { 0 } }
",
        makes: &[
            "\"ab\"",
            "\"a longer text than fits in place\"",
            "`n{N}`",
            "\"\"",
        ],
        turns: &[
            "s_cut(X, N)",
            "s_grown(X, N)",
            "X.upper()",
            "X[:N]",
            "(X + X)",
            "X.repeat(2)",
        ],
        reads: &["X.len()", "s_size(X)", "s_first(X)"],
        changes: &[
            "X += \"+\"",
            "X = s_cut(X, N)",
            "X = \"another text, long enough to be kept apart\"",
        ],
    },
    Kind {
        ty: "[Int]",
        functions: "fn l_cut(x: [Int], n: Int) -> [Int] { x[:n] }
fn l_grown(x: [Int], n: Int) -> [Int] {
    let y = x
    y.push(n)
    y
}
fn l_size(x: [Int]) -> Int { x.len() }
fn l_sum(x: [Int]) -> Int {
    let t = 0
    for v in x { t += v }
    t
}
",
        makes: &["[1, 2]", "[3, 4, 5, 6, 7]", "[N]", "(0..N).to_list()"],
        turns: &[
            "l_cut(X, N)",
            "l_grown(X, N)",
            "X[1:]",
            "X[:N]",
            "X.map(v => v + N)",
            "(X + X)",
        ],
        reads: &[
            "X.len()",
            "l_size(X)",
            "l_sum(X)",
            "(X.first() ?? -1)",
            "(X.last() ?? -2)",
        ],
        changes: &[
            "X.push(N)",
            "const _ = X.pop()",
            "X = l_cut(X, N)",
            "X = [8, 9]",
            "X.push(1)",
        ],
    },
    Kind {
        ty: "[UInt8]",
        functions: "fn p_cut(x: [UInt8], n: Int) -> [UInt8] { x[:n] }
fn p_size(x: [UInt8]) -> Int { x.len() }
fn p_sum(x: [UInt8]) -> Int {
    let t = 0
    for i in 0..x.len() { t += Int(x[i]) }
    t
}
",
        makes: &["\"ab\".bytes().to_list()", "\"abcdef\".bytes().to_list()"],
        turns: &["p_cut(X, N)", "X[1:]", "Bytes(X).to_list()", "(X + X)"],
        reads: &["X.len()", "p_size(X)", "p_sum(X)", "Bytes(X).len()"],
        changes: &["X.push(7)", "const _ = X.pop()", "X = p_cut(X, N)"],
    },
    Kind {
        ty: "[Bytes]",
        functions: "fn n_cut(x: [Bytes], n: Int) -> [Bytes] { x[:n] }
fn n_size(x: [Bytes]) -> Int { x.len() }
fn n_sum(x: [Bytes]) -> Int {
    let t = 0
    for b in x { t += b.len() }
    t
}
fn n_one(x: [Bytes]) -> Int { if x.len() > 0 { x[0].len() } else { -1 } }
",
        makes: &["[\"ab\".bytes()]", "[\"abc\".bytes(), \"d\".bytes()]"],
        turns: &["n_cut(X, N)", "X[1:]", "X.map(b => b[:N])", "(X + X)"],
        reads: &["X.len()", "n_size(X)", "n_sum(X)", "n_one(X)"],
        changes: &[
            "X.push(\"xyz\".bytes())",
            "const _ = X.pop()",
            "X = n_cut(X, N)",
        ],
    },
    Kind {
        ty: "{Int: Int}",
        functions: "fn m_with(x: {Int: Int}, n: Int) -> {Int: Int} {
    let y = x
    y[n] = n * 2
    y
}
fn m_less(x: {Int: Int}, n: Int) -> {Int: Int} {
    let y = x
    y.remove(n)
    y
}
fn m_size(x: {Int: Int}) -> Int { x.len() }
fn m_at(x: {Int: Int}, n: Int) -> Int { x[n] ?? -1 }
fn m_sum(x: {Int: Int}) -> Int {
    let t = 0
    for i in 0..9 { t += x[i] ?? 0 }
    t
}
",
        makes: &["{1: 2}", "{1: 2, 3: 4, 5: 6}", "m_with({7: 1}, N)"],
        turns: &["m_with(X, N)", "m_less(X, N)", "m_with(m_with(X, 40), N)"],
        reads: &[
            "X.len()",
            "m_size(X)",
            "m_at(X, N)",
            "m_sum(X)",
            "(X[N] ?? -5)",
        ],
        changes: &[
            "X[N] = 11",
            "X.remove(N)",
            "X = {:}",
            "X[N] = (X[N] ?? 0) + 1",
        ],
    },
    Kind {
        ty: "{String: Int}",
        functions: "fn t_with(x: {String: Int}, n: Int) -> {String: Int} {
    let y = x
    y[`k{n}`] = n
    y
}
fn t_size(x: {String: Int}) -> Int { x.len() }
fn t_at(x: {String: Int}, n: Int) -> Int { x[`k{n}`] ?? -1 }
",
        makes: &["{\"k1\": 2}", "{\"k1\": 2, \"k2\": 4}"],
        turns: &["t_with(X, N)", "t_with(t_with(X, 1), N)"],
        reads: &["X.len()", "t_size(X)", "t_at(X, N)", "(X[\"k2\"] ?? -5)"],
        changes: &["X[\"k2\"] = N", "X.remove(\"k1\")", "X = {:}"],
    },
    Kind {
        ty: "Set<Int>",
        functions: "fn u_with(x: Set<Int>, n: Int) -> Set<Int> {
    let y = x
    y.add(n)
    y
}
fn u_size(x: Set<Int>) -> Int { x.len() }
fn u_has(x: Set<Int>, n: Int) -> Int { if x.contains(n) { 1 } else { 0 } }
",
        makes: &["Set.of(1, 2)", "Set.of(N)"],
        turns: &["u_with(X, N)", "X.union(Set.of(N))"],
        reads: &["X.len()", "u_size(X)", "u_has(X, N)"],
        changes: &["X.add(N)", "X.remove(N)", "X = Set.of(6)"],
    },
];
