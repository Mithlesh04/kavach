// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x op= v` is `x = x op v`, checked as that operator is (spec 1.8): for
//! every type of `x`, every type or literal `v` and every operator, the
//! short form is refused exactly where the long one is, with its message.

use kavach_driver::{Severity, compile};
use std::collections::BTreeMap;

const OPS: &[&str] = &[
    "+", "-", "*", "/", "%", "**", "@", "&", "|", "^", "<<", ">>",
];

/// The types of `x`, and of `v`.
const TYPES: &[&str] = &[
    "Int",
    "Int8",
    "UInt8",
    "UInt64",
    "Int<bits: 40>",
    "UInt<bits: 100>",
    "Int<range: 0..=100>",
    "BigInt",
    "Float",
    "Float32",
    "Decimal",
    "Decimal<digits: 8, places: 2>",
    "Bool",
    "Char",
    "String",
    "String<max: 8>",
    "Bytes",
    "[Int]",
    "[Int]<max: 4>",
    "[Int]<len: 3>",
    "[Float]",
    "{String: Int}",
    "Set<Int>",
    "(Int, Int)",
    "Int?",
    "Float?",
    "Decimal?",
    "String?",
    "[Int]?",
    "Money?",
    "Money",
    "Plain",
    "Id",
    "Duration",
    "fn(Int) -> Int",
    "Int | String",
    "Shared<Int>",
    "T",
    "F",
    "Tensor<Float>",
    "Vec2<Float>",
];

/// What `v` is when it is written out.
const WRITTEN: &[&str] = &[
    "1", "-1", "0", "300", "2.5", "\"a\"", "\"ab\"", "'c'", "[1]", "[2.5]", "[]", "none", "true",
];

const HEAD: &str = "use std.tensor
use std.time
use std.vec
type Plain { n: Int }
type Id = distinct Int
type Money: Add, Mul<Int> {
    cents: Int
    fn add(self, other: Money) -> Money { Money(cents: self.cents + other.cents) }
    fn mul(self, other: Int) -> Money { Money(cents: self.cents * other) }
}
type Holder<A> { held: A }
";

/// One pair: where `x` is, its type, the operator, and `v`.
#[derive(Clone, Copy)]
struct Pair {
    place: &'static str,
    of: &'static str,
    op: &'static str,
    v: &'static str,
}

impl Pair {
    /// The function with the pair's line, the long form or the short one.
    fn function(&self, name: &str, short: bool) -> String {
        let Pair { place, of, op, v } = *self;
        let (given, v) = match WRITTEN.contains(&v) {
            true => (String::new(), v),
            false => (format!(", v: {v}"), "v"),
        };
        let start = match place {
            "a" => "let a = x",
            "a.held" => "let a = Holder(held: x)",
            "a[0]" => "let a = [x, x]",
            "a.0" => "let a = (x, 1)",
            // An entry of a dict is changed as its value is, and a missing
            // key panics (2.2); read, it is an optional.
            "a[\"k\"]" if short => "let a = {\"k\": x}",
            "a[\"k\"]" => "let a = x",
            _ => unreachable!("{place}"),
        };
        let place = match place {
            "a[\"k\"]" if !short => "a",
            _ => place,
        };
        let line = match short {
            true => format!("{place} {op}= {v}"),
            false => format!("{place} = {place} {op} {v}"),
        };
        format!(
            "fn {name}<T: Number, F: Floating>(t: T, f: F, x: {of}{given}) {{\n{start}\n{line}\nprint(a)\n}}\n"
        )
    }
}

/// The errors on each pair's line, by the pair's place in `pairs`.
fn errors(pairs: &[Pair], short: bool) -> BTreeMap<usize, Vec<String>> {
    let functions: String = (pairs.iter().enumerate())
        .map(|(i, p)| p.function(&format!("f{i}"), short))
        .collect();
    let src = format!("{HEAD}{functions}fn main() {{ print(1.seconds) }}\n");
    let first = HEAD.lines().count();
    let mut out: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let compiled = compile(&src, "main.kav", Default::default());
    for m in compiled.messages {
        if m.severity != Severity::Error || m.text.contains("(limit ") {
            continue;
        }
        let before = src.get(..m.span.start as usize).unwrap_or_default();
        let line = before.matches('\n').count();
        assert!(line >= first, "{}", m.text);
        // Every type in the table is one, so no pair is refused for that.
        assert!(
            (line - first) % 5 > 1 || line >= first + 5 * pairs.len(),
            "{}",
            m.text
        );
        out.entry((line - first) / 5).or_default().push(m.text);
    }
    out
}

/// Whether `text` refuses the operator on `x`'s type.
fn about_the_operator(text: &str) -> bool {
    [
        "expected a number, found",
        "expected an integer, found",
        "`@` is the matrix",
    ]
    .iter()
    .any(|start| text.starts_with(start))
}

/// The short form's message as the long form says it.
fn as_long(text: &str, op: &str) -> String {
    text.replace(&format!("`{op}=`"), &format!("`{op}`"))
}

#[test]
fn a_short_form_is_refused_exactly_where_its_long_form_is() {
    let mut pairs = Vec::new();
    for place in ["a", "a.held", "a[0]", "a.0", "a[\"k\"]"] {
        for &of in TYPES {
            for &op in OPS {
                for &v in TYPES.iter().chain(WRITTEN) {
                    // `+=` keeps a list's limit, and `+` gives a list with
                    // none (2.2).
                    let limited = of == "[Int]<max: 4>" && op == "+";
                    // A dict's entry of a type with its own operators:
                    // refused for now, so the safe way.
                    let own = ["Money", "Duration", "Tensor<Float>", "Vec2<Float>"];
                    let entry = place.contains('k') && own.contains(&of);
                    let same = place == "a" || v == of || WRITTEN.contains(&v);
                    if same && !limited && !entry {
                        pairs.push(Pair { place, of, op, v });
                    }
                }
            }
        }
    }
    let files: Vec<&[Pair]> = pairs.chunks(600).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found = std::sync::Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(file) =
                    files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    // Again with the allowed ones alone: some checks wait
                    // until a program has no other error.
                    let mut left = file.to_vec();
                    for _ in 0..2 {
                        let (long, short) = (errors(&left, false), errors(&left, true));
                        let mut found = found.lock().unwrap();
                        for (i, p) in left.iter().enumerate() {
                            let (l, s) = (long.get(&i), short.get(&i));
                            let name =
                                format!("{} {}= {}, {} is `{}`", p.place, p.op, p.v, p.place, p.of);
                            // The operator's own refusal says the same; a
                            // value's may differ, as `x` keeps its type.
                            let same = match (l, s) {
                                (Some(l), Some(s)) if about_the_operator(&l[0]) => {
                                    p.place.contains('k') || l[0] == as_long(&s[0], p.op)
                                }
                                (l, s) => l.is_some() == s.is_some(),
                            };
                            if !same {
                                found.push(format!("{name}\n   long: {l:?}\n  short: {s:?}"));
                            }
                        }
                        let ok = |i: &usize| !long.contains_key(i) && !short.contains_key(i);
                        left = (0..left.len()).filter(ok).map(|i| left[i]).collect();
                    }
                }
            });
        }
    });
    let differ = found.into_inner().unwrap();
    assert!(
        differ.is_empty(),
        "{} differ:\n{}",
        differ.len(),
        differ.join("\n")
    );
}
