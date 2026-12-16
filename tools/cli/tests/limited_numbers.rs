// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every operator, method and library function that gives a number, on
//! the types with limits of their own (spec 2.1): `Int<bits: n>`,
//! `UInt<bits: n>`, ranges and `Decimal<digits: …, places: …>`. For
//! values at and near each type's limits, the interpreter, Cranelift and
//! LLVM must print the same number, or panic with the same words: a
//! built program that doesn't check gives a wrong number with no error.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

/// What gives a number from `a` and `b`, two values of a type.
const ALL: &[&str] = &[
    "a + b",
    "a - b",
    "a * b",
    "a / b",
    "a % b",
    "a.add(b)",
    "a.sub(b)",
    "a.mul(b)",
    "a.div(b)",
    "a.rem(b)",
    "a.neg()",
    "a.abs()",
    "a.min(b)",
    "a.max(b)",
    "a.clamp(b, b)",
    "a.compare(b)",
    "[a, b].sum(x => x)",
    "[a, b].map(x => x).sum(x => x)",
    "[a, b].filter(x => x == x).sum(x => x.add(x))",
    "Set.of(a, b).sum(x => x)",
    "[a].map(x => x.neg())",
    "[a, b].min()",
    "{ let x = a\n x += b\n x }",
    "{ let x = a\n x -= b\n x }",
    "{ let x = a\n x *= b\n x }",
    "{ let x = a\n x /= b\n x }",
    "{ let x = [a]\n x[0] *= b\n x }",
    "{ let x = {\"k\": a}\n x[\"k\"] += b\n x }",
    "{ const made = a + b\n {\"k\": made} }",
];

/// Two ways to write one operation: the interpreter gives both the same.
const SAME: &[(&str, &str)] = &[
    ("a.add(b)", "a + b"),
    ("a.sub(b)", "a - b"),
    ("a.mul(b)", "a * b"),
    ("a.div(b)", "a / b"),
    ("a.rem(b)", "a % b"),
    ("{ let x = a\n x += b\n x }", "a + b"),
    ("{ let x = a\n x *= b\n x }", "a * b"),
    (
        "{ let x = {\"k\": a}\n x[\"k\"] += b\n x }",
        "{ const made = a + b\n {\"k\": made} }",
    ),
];

/// Those for whole numbers only: generic code, and `std.math`.
const WHOLE: &[&str] = &[
    "math.abs(a)",
    "math.min(a, b)",
    "math.max(a, b)",
    "math.clamp(a, b, b)",
    "added(a, b)",
    "less(a, b)",
    "times(a, b)",
    "over(a, b)",
    "left(a, b)",
    "minus(a)",
    "twice_less(a, b)",
    "grown(a, b)",
    "Held(value: a).plus(b)",
    "{ let x = Held(value: a)\n x.value -= b\n x }",
    "a ** b",
    "{ let x = a\n x **= b\n x }",
    "a.div_floor(b)",
    "a.mod(b)",
    "a.checked_add(b)",
    "a.checked_sub(b)",
    "a.checked_mul(b)",
    "a.checked_div(b)",
];

/// Those for whole numbers that aren't a range: their bits.
const BITS: &[&str] = &[
    "a & b",
    "a | b",
    "a ^ b",
    "~a",
    "a << 1",
    "a << 2",
    "a >> 1",
    "a.bit_and(b)",
    "a.bit_or(b)",
    "a.bit_not()",
    "both(a, b)",
    "either(a, b)",
    "flipped(a)",
    "a.wrapping_add(b)",
    "a.wrapping_sub(b)",
    "a.wrapping_mul(b)",
    "{ let x = a\n x <<= 1\n x }",
    "{ let x = a\n x &= b\n x }",
];

/// Those for a `bits` type of 64 bits or fewer.
const NARROW: &[&str] = &[
    "a.is_even()",
    "a.is_odd()",
    "a.count_ones()",
    "a.leading_zeros()",
    "a.trailing_zeros()",
];

/// Those for a type with a sign.
const SIGNED: &[&str] = &["-a"];

/// Those for a `Decimal<digits: …, places: …>`.
const PLACES: &[&str] = &[
    "a.round(0)",
    "a.round(1)",
    "a.round_even(0)",
    "a.round_even(1)",
];

const GENERIC: &str = "
fn added<T: Add>(a: T, b: T) -> T { a + b }
fn less<T: Sub>(a: T, b: T) -> T { a - b }
fn times<T: Mul>(a: T, b: T) -> T { a * b }
fn over<T: Div>(a: T, b: T) -> T { a / b }
fn left<T: Rem>(a: T, b: T) -> T { a % b }
fn minus<T: Neg>(a: T) -> T { -a }
fn twice_less<T: Number>(a: T, b: T) -> T { a - b - b }
fn grown<T: Number>(a: T, b: T) -> T {
    let x = a
    x += b
    x
}

type Held<T: Number> {
    value: T

    fn plus(self, other: T) -> T { self.value + other }
}
";

const GENERIC_BITS: &str = "
fn both<T: BitAnd>(a: T, b: T) -> T { a & b }
fn either<T: BitOr>(a: T, b: T) -> T { a | b }
fn flipped<T: BitNot>(a: T) -> T { ~a }
";

/// A type, its extra lists and the values tried.
type Case = (
    &'static str,
    &'static [&'static [&'static str]],
    [&'static str; 5],
);

const CASES: &[Case] = &[
    (
        "UInt<bits: 3>",
        &[WHOLE, BITS, NARROW],
        ["0", "7", "1", "5", "2"],
    ),
    (
        "UInt<bits: 12>",
        &[WHOLE, BITS, NARROW],
        ["0", "4095", "1", "64", "7"],
    ),
    (
        "Int<bits: 12>",
        &[SIGNED, WHOLE, BITS, NARROW],
        ["-2048", "2047", "-1", "64", "3"],
    ),
    (
        "Int<bits: 48>",
        &[SIGNED, WHOLE, BITS, NARROW],
        ["-140737488355328", "140737488355327", "-1", "20000000", "2"],
    ),
    (
        "UInt<bits: 63>",
        &[WHOLE, BITS, NARROW],
        ["0", "9223372036854775807", "1", "4000000000", "3"],
    ),
    (
        "Int<bits: 100>",
        &[SIGNED, WHOLE, BITS],
        [
            "-633825300114114700748351602688",
            "633825300114114700748351602687",
            "-1",
            "1000000000000000",
            "3",
        ],
    ),
    (
        "Int<range: 1..=6>",
        &[SIGNED, WHOLE],
        ["1", "6", "2", "3", "5"],
    ),
    (
        "Int<range: -6..=-1>",
        &[SIGNED, WHOLE],
        ["-1", "-6", "-2", "-3", "-5"],
    ),
    (
        "Int<range: -3..=2>",
        &[SIGNED, WHOLE],
        ["-3", "2", "-1", "0", "1"],
    ),
    (
        "Int<range: 0..=5000000000>",
        &[SIGNED, WHOLE],
        ["0", "5000000000", "1", "70000", "3"],
    ),
    (
        "Decimal<digits: 4, places: 2>",
        &[SIGNED, PLACES],
        ["99.99", "-99.99", "0.01", "12.35", "-3"],
    ),
    (
        "Int8",
        &[SIGNED, WHOLE, BITS, NARROW],
        ["-128", "127", "-1", "16", "3"],
    ),
];

/// The program that shows expression `args[0]` of values `args[1]` and
/// `args[2]`.
fn program(ty: &str, expressions: &[&str], values: &[&str]) -> String {
    let mut src = "use std.cli\nuse std.math\n".to_string() + GENERIC;
    if expressions.contains(&"~a") {
        src += GENERIC_BITS;
    }
    for (i, e) in expressions.iter().enumerate() {
        src += &format!("fn f{i}(a: {ty}, b: {ty}) {{ print({e}) }}\n");
    }
    src += &format!("fn value(n: String) -> {ty} {{\n");
    for (i, v) in values.iter().enumerate() {
        src += &format!("    if n == \"{i}\" {{ return {v} }}\n");
    }
    src += &format!("    {}\n}}\nfn main() {{\n", values[0]);
    src += "    const given = cli.args()\n    const (a, b) = (value(given[1]), value(given[2]))\n";
    src += "    match given[0] {\n";
    for i in 0..expressions.len() {
        src += &format!("        \"{i}\" => f{i}(a, b)\n");
    }
    src + "        _ => print(\"none\")\n    }\n}\n"
}

/// What a run printed, its exit code, and its panic's words.
fn shown(mut c: Command) -> (String, Option<i32>, String) {
    let out = c.output().expect("it runs");
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    let panic = text.lines().find(|l| l.starts_with("panic")).unwrap_or("");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    (stdout, out.status.code(), panic.to_string())
}

fn check(case: &Case, dir: &Path) -> Vec<String> {
    let (ty, extra, values) = case;
    let mut expressions = ALL.to_vec();
    extra.iter().for_each(|e| expressions.extend(*e));
    let kavach = || Command::new(env!("CARGO_BIN_EXE_kavach"));
    let name: String = ty.chars().filter(char::is_ascii_alphanumeric).collect();
    let file = dir.join(format!("{name}.kav"));
    std::fs::write(&file, program(ty, &expressions, values)).expect("written");
    let mut programs = Vec::new();
    for backend in ["cranelift", "llvm"] {
        let exe = dir.join(format!("{name}_{backend}{}", std::env::consts::EXE_SUFFIX));
        let mut build = kavach();
        build.env("KAVACH_BACKEND", backend).arg("build");
        let out = build
            .arg(&file)
            .arg("-o")
            .arg(&exe)
            .output()
            .expect("a build");
        if !out.status.success() {
            return vec![format!("{ty}: {}", String::from_utf8_lossy(&out.stderr))];
        }
        programs.push((backend, exe));
    }
    let mut wrong = Vec::new();
    let mut gave = HashMap::new();
    for (i, e) in expressions.iter().enumerate() {
        for (a, b) in [(0, 1), (1, 1), (2, 0), (3, 3), (0, 4)] {
            let args = [i.to_string(), a.to_string(), b.to_string()];
            let mut run = kavach();
            run.arg("run").arg(&file).args(&args);
            let want = shown(run);
            gave.insert((*e, a, b), want.clone());
            for (backend, exe) in &programs {
                let mut run = Command::new(exe);
                run.args(&args);
                let got = shown(run);
                if got != want {
                    let (a, b) = (values[a], values[b]);
                    wrong.push(format!(
                        "{ty}, {backend}, a = {a}, b = {b}: {}\n  interpreter {want:?}\n  built       {got:?}",
                        e.replace('\n', ";")
                    ));
                }
            }
        }
    }
    for (one, other) in SAME {
        for ((_, a, b), got) in gave.iter().filter(|((e, ..), _)| e == one) {
            let want = &gave[&(*other, *a, *b)];
            if got != want {
                let (a, b) = (values[*a], values[*b]);
                wrong.push(format!(
                    "{ty}, a = {a}, b = {b}: {one:?} isn't {other:?}\n  {got:?}\n  {want:?}"
                ));
            }
        }
    }
    wrong
}

#[test]
fn every_operation_on_a_limited_type_is_checked_alike() {
    let dir = std::env::temp_dir().join(format!("kavach-limited-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let wrong = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for case in CASES {
            s.spawn(|| {
                let found = check(case, &dir);
                wrong.lock().expect("no panic").extend(found);
            });
        }
    });
    let _ = std::fs::remove_dir_all(dir);
    let wrong = wrong.into_inner().expect("no panic");
    assert!(
        wrong.is_empty(),
        "{} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
