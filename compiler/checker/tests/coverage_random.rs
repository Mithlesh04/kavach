// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a `match` covers (spec 4.3), on thousands of random matches: the
//! checker must refuse exactly those that miss a value. The model here
//! knows nothing of the checker's way: it lists every value of the type
//! matched and tries each arm on it.

use kavach_checker::{Options, check};

/// The types the programs declare: a union, one holding it, and a record.
const TYPES: &str = "type Small = Off | On(by: Bool?)
type Big = None0 | One(a: Bool) | Two(s: Small, b: Bool)
type Pair {
    left: Bool
    right: Small
}
";

/// A type a value may have. `Int` stands for its values 0, 1 and 2, and
/// no list of them covers it.
#[derive(Clone, PartialEq)]
enum T {
    Bool,
    Int,
    Optional(Box<T>),
    Tuple(Vec<T>),
    Small,
    Big,
    Pair,
}

/// A value, and a pattern: each case of a type by its number, with what is
/// inside it.
#[derive(Clone, Debug, PartialEq)]
struct Value(usize, Vec<Value>);

#[derive(Clone)]
enum P {
    Any,
    Case(usize, Vec<P>),
    /// `0..=1` on an `Int`.
    Range,
}

/// The cases of `t`: each one's name, and the types inside it.
fn cases(t: &T) -> Vec<(&'static str, Vec<(&'static str, T)>)> {
    match t {
        T::Bool => vec![("false", vec![]), ("true", vec![])],
        T::Int => vec![("0", vec![]), ("1", vec![]), ("2", vec![])],
        // `none`, then each case of what is inside.
        T::Optional(inner) => {
            let mut all = vec![("none", vec![])];
            all.extend(cases(inner));
            all
        }
        T::Tuple(ts) => vec![("", ts.iter().map(|t| ("", t.clone())).collect())],
        T::Small => vec![
            ("Small.Off", vec![]),
            ("Small.On", vec![("by", T::Optional(Box::new(T::Bool)))]),
        ],
        T::Big => vec![
            ("Big.None0", vec![]),
            ("Big.One", vec![("a", T::Bool)]),
            ("Big.Two", vec![("s", T::Small), ("b", T::Bool)]),
        ],
        T::Pair => vec![("Pair", vec![("left", T::Bool), ("right", T::Small)])],
    }
}

/// How many values `t` has.
fn size(t: &T) -> usize {
    let inside = |parts: &[(&str, T)]| parts.iter().map(|(_, t)| size(t)).product::<usize>();
    cases(t).iter().map(|(_, parts)| inside(parts)).sum()
}

fn values(t: &T) -> Vec<Value> {
    let mut out = Vec::new();
    for (k, (_, parts)) in cases(t).iter().enumerate() {
        let mut rows: Vec<Vec<Value>> = vec![vec![]];
        for (_, part) in parts {
            let inside = values(part);
            rows = (rows.iter())
                .flat_map(|r| {
                    inside.iter().map(move |v| {
                        let mut r = r.clone();
                        r.push(v.clone());
                        r
                    })
                })
                .collect();
        }
        out.extend(rows.into_iter().map(|r| Value(k, r)));
    }
    out
}

fn matches(p: &P, v: &Value) -> bool {
    match p {
        P::Any => true,
        P::Range => v.0 <= 1,
        P::Case(k, parts) => *k == v.0 && parts.iter().zip(&v.1).all(|(p, v)| matches(p, v)),
    }
}

/// Numbers that look random and are the same on every run.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }
}

fn some_type(r: &mut Random, depth: usize) -> T {
    match r.below(if depth == 0 { 6 } else { 8 }) {
        0 => T::Bool,
        1 => T::Int,
        2 => T::Small,
        3 => T::Big,
        4 => T::Pair,
        5 => T::Optional(Box::new(
            [T::Bool, T::Small, T::Big, T::Pair][r.below(4)].clone(),
        )),
        _ => {
            let n = 2 + r.below(2);
            T::Tuple((0..n).map(|_| some_type(r, depth - 1)).collect())
        }
    }
}

fn some_pattern(r: &mut Random, t: &T, any: usize) -> P {
    if r.below(10) < any {
        return P::Any;
    }
    if *t == T::Int && r.below(3) == 0 {
        return P::Range;
    }
    let all = cases(t);
    let k = r.below(all.len());
    let inside = all[k].1.iter().map(|(_, t)| some_pattern(r, t, any));
    P::Case(k, inside.collect())
}

/// `p`, for a value of type `t`, as arms that match the same values
/// between them: a random hole in it split into its type's cases.
fn split(r: &mut Random, p: &P, t: &T) -> Vec<P> {
    match p {
        P::Any if *t == T::Int => vec![P::Case(r.below(3), vec![]), P::Any],
        P::Any => (cases(t).iter().enumerate())
            .map(|(k, (_, parts))| P::Case(k, vec![P::Any; parts.len()]))
            .collect(),
        P::Case(k, parts) if !parts.is_empty() => {
            let i = r.below(parts.len());
            let ty = &cases(t)[*k].1[i].1;
            (split(r, &parts[i], ty).into_iter())
                .map(|x| {
                    let mut parts = parts.clone();
                    parts[i] = x;
                    P::Case(*k, parts)
                })
                .collect()
        }
        p => vec![p.clone()],
    }
}

/// `p` as it is written, by place, by field name, or with the parts that
/// match everything left out.
fn written(r: &mut Random, p: &P, t: &T) -> String {
    let (k, parts) = match p {
        P::Any => return ["_", "_v"][r.below(2)].to_string(),
        P::Range => return "0..=1".to_string(),
        P::Case(k, parts) => (*k, parts),
    };
    let (name, types) = &cases(t)[k];
    let by_name = r.below(2) == 0;
    let mut shown = Vec::new();
    for (p, (field, t)) in parts.iter().zip(types) {
        // One name only once in a pattern, so `_` inside it.
        let text = match p {
            P::Any => "_".to_string(),
            _ => written(r, p, t),
        };
        match by_name && !field.is_empty() {
            true if matches!(p, P::Any) && r.below(2) == 0 => {}
            true => shown.push(format!("{field}: {text}")),
            false => shown.push(text),
        }
    }
    match (shown.is_empty(), parts.is_empty()) {
        (true, true) => name.to_string(),
        // A record's or a variant's fields, all left out.
        (true, false) => format!("{name}({}: _)", types[0].0),
        _ => format!("{name}({})", shown.join(", ")),
    }
}

fn type_text(t: &T) -> String {
    match t {
        T::Bool => "Bool".to_string(),
        T::Int => "Int".to_string(),
        T::Optional(t) => format!("{}?", type_text(t)),
        T::Tuple(ts) => {
            let ts: Vec<String> = ts.iter().map(type_text).collect();
            format!("({})", ts.join(", "))
        }
        T::Small => "Small".to_string(),
        T::Big => "Big".to_string(),
        T::Pair => "Pair".to_string(),
    }
}

/// The arms of a random `match` on a `t`, each with whether it has a guard.
fn some_arms(r: &mut Random, t: &T) -> Vec<(P, bool)> {
    let mut arms = vec![P::Any];
    if r.below(4) == 0 {
        // Arms at random, which rarely cover the type.
        arms = (0..1 + r.below(8)).map(|_| some_pattern(r, t, 4)).collect();
    } else {
        // Arms that cover it, made by splitting one; then, in half of
        // them, one less.
        for _ in 0..1 + r.below(8) {
            let i = r.below(arms.len());
            let p = arms.remove(i);
            arms.extend(split(r, &p, t));
        }
        for i in 0..arms.len() {
            arms.swap(i, r.below(i + 1));
        }
        if r.below(2) == 0 {
            arms.remove(r.below(arms.len()));
        }
    }
    let mut arms: Vec<(P, bool)> = arms.into_iter().map(|p| (p, r.below(12) == 0)).collect();
    if arms.is_empty() {
        arms.push((P::Any, true));
    }
    arms
}

/// Each `match` as a function of its own in one program: the errors are
/// told apart by their lines.
fn check_matches(seed: u64, count: usize) -> (usize, usize) {
    let r = &mut Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut src = TYPES.to_string();
    let mut wanted = Vec::new();
    for i in 0..count {
        let mut t = some_type(r, 2);
        while size(&t) > 300 {
            t = some_type(r, 2);
        }
        let arms = some_arms(r, &t);
        let line = src.matches('\n').count() + 2;
        src.push_str(&format!(
            "fn f{i}(x: {}) -> Int {{\n    match x {{\n",
            type_text(&t)
        ));
        for (p, guard) in &arms {
            let guard = if *guard { " if 1 + 1 == 2" } else { "" };
            src.push_str(&format!("        {}{guard} => 1,\n", written(r, p, &t)));
        }
        src.push_str("    }\n}\n");
        let covered = (values(&t).iter())
            .all(|v| arms.iter().any(|(p, guard)| !guard && matches(p, v)))
            && !int_left_open(&arms, &t);
        wanted.push((line, covered));
    }
    let mut parsed = kavach_parser::parse(&src);
    assert!(parsed.errors.is_empty(), "{:?}\n{src}", parsed.errors);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, &src, Options::default());
    let line = |start: u32| src[..start as usize].matches('\n').count() + 1;
    let mut missed = std::collections::HashMap::new();
    for e in resolved.errors.iter().chain(&checked.errors) {
        assert!(
            e.message.contains("does not cover"),
            "line {}: {}\n{src}",
            line(e.span.start),
            e.message
        );
        missed.insert(line(e.span.start), e.message.clone());
    }
    for (at, covered) in &wanted {
        let code = || -> String {
            let rest = src.lines().skip(at - 2);
            rest.take_while(|l| *l != "}")
                .collect::<Vec<_>>()
                .join("\n")
        };
        match missed.get(at) {
            Some(m) => assert!(
                !covered,
                "seed {seed}: refused, and it covers all: {m}\n{}",
                code()
            ),
            None => assert!(
                covered,
                "seed {seed}: taken, and it misses a value\n{}",
                code()
            ),
        }
    }
    (wanted.len(), missed.len())
}

/// Whether the arms cover every `Int` of the model only by naming 0, 1
/// and 2, which leaves the other numbers: found by asking for a value
/// with a number no pattern names.
fn int_left_open(arms: &[(P, bool)], t: &T) -> bool {
    fn open(v: &Value, t: &T) -> Vec<Value> {
        // Each copy of `v` with some of its numbers made 3.
        let parts = &cases(t)[v.0].1;
        let mut rows: Vec<Vec<Value>> = vec![vec![]];
        for (v, (_, t)) in v.1.iter().zip(parts) {
            let each = open(v, t);
            rows = (rows.iter())
                .flat_map(|r| {
                    each.iter().map(move |v| {
                        let mut r = r.clone();
                        r.push(v.clone());
                        r
                    })
                })
                .collect();
        }
        let mut out: Vec<Value> = rows.into_iter().map(|r| Value(v.0, r)).collect();
        if *t == T::Int && v.0 == 2 {
            out.push(Value(3, vec![]));
        }
        out
    }
    (values(t).iter())
        .flat_map(|v| open(v, t))
        .any(|v| !arms.iter().any(|(p, guard)| !guard && matches(p, &v)))
}

#[test]
fn random_matches_are_refused_only_when_they_miss_a_value() {
    let (mut all, mut missed) = (0, 0);
    for seed in 1..=30 {
        let (n, m) = check_matches(seed, 200);
        all += n;
        missed += m;
    }
    // Both kinds come often, or the test says little.
    assert!(
        missed > all / 5 && missed < all * 4 / 5,
        "{missed} of {all}"
    );
}
