// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways of `limited_ways.rs`. In each, `$N` is the number type, `$o`
//! the operator, `$m` its method's name, `$B` its interface and `$i` the
//! way's number, so that names differ; `$C` converts a total to `$N`.

use super::generic::{GENERIC, GENERIC_SUMS};
use super::values::{SUMS, VALUES};

pub struct Way {
    pub name: &'static str,
    /// Its declarations.
    pub with: &'static str,
    /// What gives `a $o b`, for `a` and `b` of type `$N`.
    pub gives: &'static str,
}

pub const fn way(name: &'static str, with: &'static str, gives: &'static str) -> Way {
    Way { name, with, gives }
}

/// A type, an operator, and pairs of values, each with its result: "" for
/// one the type can't hold, which must panic.
pub struct Case {
    pub ty: &'static str,
    pub op: &'static str,
    pub pairs: &'static [(&'static str, &'static str, &'static str)],
}

const fn case(
    ty: &'static str,
    op: &'static str,
    pairs: &'static [(&'static str, &'static str, &'static str)],
) -> Case {
    Case { ty, op, pairs }
}

const PERCENT: &str = "Int<range: 0..=100>";
const TWELVE: &str = "UInt<bits: 12>";
const WIDE: &str = "Int<bits: 100>";
const MONEY: &str = "Decimal<digits: 6, places: 2>";
const MOST: &str = "633825300114114700748351602687";

pub const CASES: &[Case] = &[
    case(PERCENT, "+", &[("80", "70", ""), ("3", "4", "7")]),
    case(PERCENT, "-", &[("3", "5", ""), ("5", "3", "2")]),
    case(PERCENT, "*", &[("60", "2", ""), ("6", "2", "12")]),
    case(TWELVE, "+", &[("4095", "1", ""), ("3", "4", "7")]),
    case(TWELVE, "-", &[("3", "5", ""), ("5", "3", "2")]),
    case(TWELVE, "*", &[("64", "64", ""), ("6", "2", "12")]),
    case(WIDE, "+", &[(MOST, "1", ""), ("3", "4", "7")]),
    case(WIDE, "*", &[(MOST, "2", ""), ("6", "2", "12")]),
    case("Int8", "+", &[("100", "100", ""), ("3", "4", "7")]),
    case(MONEY, "+", &[("9999.99", "0.01", ""), ("3", "4.5", "7.5")]),
    case(
        MONEY,
        "-",
        &[("-9999.99", "0.01", ""), ("3", "4.5", "-1.5")],
    ),
    case(
        MONEY,
        "*",
        &[("19.99", "1.15", "22.99"), ("9999.99", "1.15", "")],
    ),
    case(
        MONEY,
        "/",
        &[("19.99", "3", "6.66"), ("9999.99", "0.5", "")],
    ),
];

/// A program that tries some of a case's ways, and their names.
pub struct Program {
    pub name: String,
    pub src: String,
    pub ways: Vec<&'static str>,
}

/// The case's programs. Each has 40 ways at most: a longer `main` takes
/// much longer to build.
pub fn programs(case: &Case) -> Vec<Program> {
    let mut ways: Vec<&Way> = VALUES.iter().collect();
    let whole = !case.ty.starts_with("Decimal");
    if whole {
        ways.extend(GENERIC);
    }
    // A table made by `map` of one is not built yet for a wide number.
    ways.retain(|w| case.ty != WIDE || w.name != "a row made of a table");
    if case.op == "+" {
        ways.extend(SUMS);
        ways.extend(GENERIC_SUMS.iter().filter(|_| whole));
    }
    let (method, bound) = match case.op {
        "+" => ("add", "Add"),
        "-" => ("sub", "Sub"),
        "*" => ("mul", "Mul"),
        _ => ("div", "Div"),
    };
    // What `$C` is: the total of these two keeps the type.
    let total = match whole && case.ty != WIDE {
        true => case.ty,
        false => "",
    };
    let ty: String = case
        .ty
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let mut all: Vec<Program> = Vec::new();
    for (i, way) in ways.into_iter().enumerate() {
        let text = format!(
            "{}\nfn f$i(a: $N, b: $N) -> $N {{ {} }}\n",
            way.with, way.gives
        );
        let text = (text.replace("$N", case.ty).replace("$o", case.op))
            .replace("$m", method)
            .replace("$C", total)
            .replace("$B", bound)
            .replace("$i", &i.to_string());
        // Each in a task, so that a panic ends only it.
        let run = format!(
            "    match (spawn f{i}(a, b)).wait() {{ ok(v) => print(v), err(e) => print(e) }}\n"
        );
        if i % 40 == 0 {
            all.push(Program {
                name: format!("{method}_{ty}_{}", all.len()),
                src: start(case),
                ways: Vec::new(),
            });
        }
        let last = all.last_mut().expect("one");
        last.src = text + &last.src + &run;
        last.ways.push(way.name);
    }
    for p in &mut all {
        p.src = format!("use std.cli\nuse std.json\nuse std.table\n{}}}\n", p.src);
    }
    all
}

/// The start of `main`, which picks the pair of values.
fn start(case: &Case) -> String {
    let mut src = "fn main() {\n    const given = cli.args()\n".to_string();
    for k in ["a", "b"] {
        src += &format!("    const {k}: {} = match given[0] {{\n", case.ty);
        for (i, (a, b, _)) in case.pairs.iter().enumerate() {
            src += &format!("        \"{i}\" => {}\n", if k == "a" { a } else { b });
        }
        src += "        _ => 0\n    }\n";
    }
    src
}
