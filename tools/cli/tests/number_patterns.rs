// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every kind of `match` pattern a number can have (spec 4.3), on every
//! number type (2.1), alone and inside an optional, a tuple, a record, a
//! variant, a list and generic code. The interpreter, Cranelift and LLVM
//! must each take the arm worked out here from the values themselves.

#[allow(dead_code)]
#[path = "common/number_tables.rs"]
mod number_tables;

use number_tables::{Part, run_everywhere};

/// A pattern, and whether it matches a number.
type Arm = (&'static str, fn(f64) -> bool);

/// Whole numbers: one, a range with its end and one without.
const WHOLE: [Arm; 4] = [
    ("7", |x| x == 7.0),
    ("1..=3", |x| (1.0..=3.0).contains(&x)),
    ("3..6", |x| (3.0..6.0).contains(&x)),
    ("9..=9", |x| x == 9.0),
];

/// The same with a minus, for types that have one.
const MINUS: [Arm; 4] = [
    ("-7", |x| x == -7.0),
    ("-3..=-1", |x| (-3.0..=-1.0).contains(&x)),
    ("-1..2", |x| (-1.0..2.0).contains(&x)),
    ("2..=3", |x| (2.0..=3.0).contains(&x)),
];

/// With fractions: floats and `Decimal`s.
const FRACTION: [Arm; 4] = [
    ("7.5", |x| x == 7.5),
    ("-0.5..=2.5", |x| (-0.5..=2.5).contains(&x)),
    ("2.5..5.25", |x| (2.5..5.25).contains(&x)),
    ("9.0..=9.5", |x| (9.0..=9.5).contains(&x)),
];

/// The types, with the kinds of number each has: a minus, a fraction.
const TYPES: [(&str, bool, bool); 19] = [
    ("Int", true, false),
    ("Int8", true, false),
    ("Int16", true, false),
    ("Int32", true, false),
    ("UInt8", false, false),
    ("UInt16", false, false),
    ("UInt32", false, false),
    ("UInt64", false, false),
    ("Int<bits: 12>", true, false),
    ("UInt<bits: 12>", false, false),
    ("UInt<bits: 100>", false, false),
    ("Int<bits: 100>", true, false),
    ("Int<range: 0..=1000>", false, false),
    ("Int<range: -50..=50>", true, false),
    ("BigInt", true, false),
    ("Float", true, true),
    ("Float32", true, true),
    ("Decimal", true, true),
    ("Decimal<digits: 10, places: 2>", true, true),
];

/// Where a number is matched: the parameter's type, the arm for a pattern
/// and the argument for a number. `TY` is its type, and `N` the number the
/// functions of one table end with.
const PLACES: [(&str, &str, &str, &str); 7] = [
    ("plain", "TY", "P", "V"),
    ("optional", "TY?", "P", "V"),
    ("pair", "(TY, Int)", "(P, 1)", "(V, 1)"),
    (
        "deep",
        "((TY, Bool), Int)",
        "((P, true), 1)",
        "((V, true), 1)",
    ),
    ("held", "HeldN", "HeldN(n: P)", "HeldN(n: V, name: \"a\")"),
    (
        "either",
        "EitherN",
        "EitherN.One(n: P)",
        "EitherN.One(n: V)",
    ),
    ("maybe", "(TY?, Int)", "(P, 1)", "(V, 1)"),
];

/// The tables of one type: each place, and generic code where it is built
/// for the type, with `arms`.
fn part(n: usize, ty: &str, arms: &[Arm], values: &[&str]) -> Part {
    let n = &n.to_string();
    let (mut code, mut calls, mut prints) = (String::new(), Vec::new(), String::new());
    let first = |v: &str| {
        let x: f64 = v.parse().expect("a number");
        arms.iter()
            .position(|(_, holds)| holds(x))
            .map_or(0, |i| i + 1)
    };
    let want: Vec<usize> = values.iter().map(|v| first(v)).collect();
    code += &format!(
        "type Held{n} {{\n    n: {ty}\n    name: String\n}}\n\ntype Either{n} = One(n: {ty}) | Two\n\n"
    );
    for (place, of, arm, given) in PLACES {
        let fill = |text: &str| text.replace("TY", ty).replace('N', n);
        code += &format!("fn {place}{n}(x: {}) -> Int {{\n    match x {{\n", fill(of));
        for (i, (p, _)) in arms.iter().enumerate() {
            code += &format!("        {} => {},\n", fill(arm).replace('P', p), i + 1);
        }
        code += "        _ => 0,\n    }\n}\n\n";
        let given = values.iter().map(|v| fill(given).replace('V', v));
        let given: Vec<String> = given.collect();
        code += &format!(
            "fn {place}{n}s(xs: [{}]) {{\n    print(xs.map({place}{n}))\n}}\n\n",
            fill(of)
        );
        calls.push(format!("{place}{n}s([{}])", given.join(", ")));
        prints += &format!("{want:?}\n");
    }
    // Generic code, called and used as a value. It isn't built yet for a
    // `Decimal<digits: …>`, and a fraction in it needs a float (spec 2.9).
    let fraction = arms.iter().any(|(p, _)| p.contains("5."));
    let bound = match (ty.starts_with("Float"), fraction) {
        (true, _) => "Floating",
        (false, false) if !ty.starts_with("Decimal<") => "Number",
        _ => return (code, calls.join("\n    "), prints),
    };
    code += &format!("fn any{n}<T: {bound}>(x: T) -> Int {{\n    match x {{\n");
    for (i, (p, _)) in arms.iter().enumerate() {
        code += &format!("        {p} => {},\n", i + 1);
    }
    code += &format!(
        "        _ => 0,\n    }}\n}}\n\nfn both{n}(xs: [{ty}]) {{\n    print(xs.map(x => any{n}(x)), xs.map(any{n}))\n}}\n\n"
    );
    calls.push(format!("both{n}([{}])", values.join(", ")));
    prints += &format!("{want:?} {want:?}\n");
    (code, calls.join("\n    "), prints)
}

#[test]
fn every_pattern_takes_the_same_values_in_every_type_and_engine() {
    let whole = ["0", "1", "2", "3", "5", "6", "7", "9", "10"];
    let minus = ["-8", "-7", "-4", "-3", "-1", "0", "1", "2", "3", "4"];
    let fraction = [
        "-0.75", "-0.5", "0.0", "2.5", "2.75", "5.0", "5.25", "7.5", "9.0", "9.25", "9.5", "9.75",
    ];
    let mut all = Vec::new();
    let mut n = 0;
    let mut add = |ty: &str, arms: &[Arm], values: &[&str]| {
        all.push(part(n, ty, arms, values));
        n += 1;
    };
    for (ty, negative, parted) in TYPES {
        if !ty.starts_with("Float") {
            add(ty, &WHOLE, &whole);
        }
        if negative && !ty.starts_with("Float") {
            add(ty, &MINUS, &minus);
        }
        if parted {
            add(ty, &FRACTION, &fraction);
        }
    }
    run_everywhere(&all);
}

/// More digits than a float has, and the ends of the widest types.
#[test]
fn a_range_is_exact_for_numbers_of_any_size() {
    let table = |name: &str, ty: &str, arms: [&str; 2], values: &[&str], want: &str| -> Part {
        let code = format!(
            "fn {name}(x: {ty}) -> Int {{\n    match x {{\n        {} => 1,\n        {} => 2,\n        _ => 0,\n    }}\n}}\n\nfn {name}s(xs: [{ty}]) {{\n    print(xs.map({name}))\n}}\n\n",
            arms[0], arms[1]
        );
        let call = format!("{name}s([{}])", values.join(", "));
        (code, call, format!("{want}\n"))
    };
    run_everywhere(&[
        table(
            "cents",
            "Decimal",
            ["0..=10_000", "10_000..=40_000"],
            &[
                "0",
                "9_999.995",
                "10_000.00",
                "10_000.0000000000000000000000001",
                "40_000.01",
            ],
            "[1, 1, 1, 2, 0]",
        ),
        table(
            "most",
            "UInt64",
            [
                "0..10",
                "18_446_744_073_709_551_600..=18_446_744_073_709_551_615",
            ],
            &[
                "9",
                "10",
                "18_446_744_073_709_551_599",
                "18_446_744_073_709_551_615",
            ],
            "[1, 0, 0, 2]",
        ),
        table(
            "big",
            "BigInt",
            [
                "0..=100_000_000_000_000_000_000",
                "200_000_000_000_000_000_000..300_000_000_000_000_000_000",
            ],
            &[
                "100_000_000_000_000_000_000",
                "100_000_000_000_000_000_001",
                "299_999_999_999_999_999_999",
                "300_000_000_000_000_000_000",
            ],
            "[1, 0, 2, 0]",
        ),
        table(
            "letter",
            "Char",
            ["'a'..='f'", "'g'..'k'"],
            &["'a'", "'f'", "'g'", "'j'", "'k'"],
            "[1, 1, 2, 2, 0]",
        ),
    ]);
}
