// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Errors that go from one type to another (spec 5.2, 5.5, 5.7, 2.6): a
//! program for each pair of error types, whose errors leave through every
//! way there is (`try`, `catch`, `match`, `context`, a lambda, a function
//! value, an interface, generic code, a list method, tasks), and are then
//! matched and printed. And an error with a `context` used as a value of
//! its own type (`error_mixes/uses.rs`). The interpreter and native code
//! both print what the tables say.

#[path = "error_mixes/uses.rs"]
mod uses;

use std::fmt::Write;
use std::process::Command;

const TYPES: &str = "type Spot {
    name: String
    lines: [Int]
}

type FileError = Missing(path: String) | Locked
type SizeProblem = TooBig(size: Int, at: Spot)
type Mixed = FileError | SizeProblem
type Wide = FileError | SizeProblem | Spot | Int | String | [String]

";

/// An error: the code that makes it, what `print` shows for it, and what
/// the arm of a `match` that takes it gives. `K` is the number the
/// function was called with.
type Made = (&'static str, &'static str, &'static str);

const MISSING: Made = (
    "FileError.Missing(path: `a{k}.txt`)",
    "Missing(path: \"aK.txt\")",
    "missing aK.txt",
);
const LOCKED: Made = ("FileError.Locked", "Locked", "locked");
const TOO_BIG: Made = (
    "SizeProblem.TooBig(size: k, at: Spot(name: `n{k}`, lines: [k, 7]))",
    "TooBig(size: K, at: Spot(name: \"nK\", lines: [K, 7]))",
    "too big K nK [K, 7]",
);
const SPOT: Made = (
    "Spot(name: `r{k}`, lines: [k, 8])",
    "Spot(name: \"rK\", lines: [K, 8])",
    "spot rK 2",
);
const INT: Made = ("k + 100", "1K", "int 1K");
const TEXT: Made = ("`t{k}`", "tK", "text TK");
const LIST: Made = ("[`x{k}`, \"y\"]", "[\"xK\", \"y\"]", "list 2");
const MESSAGE: Made = ("Error(`m{k}`)", "mK", "other");

/// Each error type a function fails with, its errors, and the types its
/// errors fit: itself, a union it is a member of, and `Error`.
const SOURCES: &[(&str, &[Made], &[&str])] = &[
    (
        "FileError",
        &[MISSING, LOCKED],
        &["FileError", "Mixed", "Wide", "Error"],
    ),
    (
        "SizeProblem",
        &[TOO_BIG],
        &["SizeProblem", "Mixed", "Wide", "Error"],
    ),
    ("Spot", &[SPOT], &["Spot", "Wide", "Error"]),
    ("Int", &[INT], &["Int", "Wide", "Error"]),
    ("String", &[TEXT], &["String", "Wide", "Error"]),
    ("[String]", &[LIST], &["[String]", "Wide", "Error"]),
    (
        "Mixed",
        &[MISSING, LOCKED, TOO_BIG],
        &["Mixed", "Wide", "Error"],
    ),
    (
        "Wide",
        &[MISSING, LOCKED, TOO_BIG, SPOT, INT, TEXT, LIST],
        &["Wide", "Error"],
    ),
    (
        "Error",
        &[MISSING, LOCKED, TOO_BIG, SPOT, INT, TEXT, LIST, MESSAGE],
        &["Error"],
    ),
];

/// Each way an error leaves a function: its name, its body, and the
/// context the error has then.
const WAYS: &[(&str, &str, &str)] = &[
    ("by_try", "try source(k)", ""),
    ("by_two", "const a = try by_try(k)\n    a", ""),
    ("by_context", "try source(k) context `c{k}`", "cK: "),
    (
        "by_contexts",
        "try by_context(k) context \"outer\"",
        "outer: cK: ",
    ),
    ("by_handler", "source(k) catch e => fail e", ""),
    (
        "by_match",
        "match source(k) {\n        ok(n) => n\n        err(e) => fail e\n    }",
        "",
    ),
    (
        "by_lambda",
        "const f = (n: Int) => try source(n)\n    try f(k)",
        "",
    ),
    ("by_value", "const f = source\n    try f(k)", ""),
    (
        "by_interface",
        "const s: Source = Disk(base: 0)\n    try s.load(k)",
        "",
    ),
    ("by_generic", "try pass(source, k)", ""),
    (
        "by_items",
        "const all = try [k].map(n => try source(n))\n    all[0]",
        "",
    ),
    ("by_wrapped", "try wrapped(k)", "in: "),
    ("by_wrapped_handler", "wrapped(k) catch e => fail e", "in: "),
    (
        "by_wrapped_match",
        "match wrapped(k) {\n        ok(n) => n\n        err(e) => fail e\n    }",
        "in: ",
    ),
];

/// The ways that give an `Error` only.
const ERROR_WAYS: &[(&str, &str, &str)] = &[
    ("by_given", "try given(source, k)", ""),
    ("by_task", "const t = spawn source(k)\n    try t.wait()", ""),
    (
        "by_block",
        "const t = spawn {\n        try wrapped(k)\n    }\n    try t.wait()",
        "in: ",
    ),
    (
        "by_cores",
        "const t = spawn cores wrapped(k)\n    t.wait() catch e => fail e",
        "in: ",
    ),
    (
        "by_limit",
        "const t = spawn wrapped(k)\n    try t.wait().timeout(60.seconds) context \"wait\"",
        "wait: in: ",
    ),
];

/// The arms of a `match` on an error of type `ty`, and whether an arm
/// names what a record, a number, text or a list holds.
fn arms(ty: &str) -> (&'static str, bool) {
    const FILE: &str = "FileError.Missing(path) => `missing {path}`
            FileError.Locked => \"locked\"";
    match ty {
        "FileError" => (FILE, true),
        "SizeProblem" => (
            "SizeProblem.TooBig(size, at) => `too big {size} {at.name} {at.lines}`",
            true,
        ),
        "Mixed" => (
            "f: FileError => file(f)
            s: SizeProblem => size(s)",
            true,
        ),
        "Wide" => (
            "f: FileError => file(f)
            s: SizeProblem => size(s)
            p: Spot => `spot {p.name} {p.lines.len()}`
            n: Int => `int {n + 0}`
            t: String => `text {t.upper()}`
            l: [String] => `list {l.len()}`",
            true,
        ),
        "Spot" => ("Spot(name, lines) => `spot {name} {lines.len()}`", true),
        "Int" => ("n => `int {n + 0}`", true),
        "String" => ("t => `text {t.upper()}`", true),
        "[String]" => ("l => `list {l.len()}`", true),
        _ => (
            "FileError.Missing(path) => `missing {path}`
            FileError.Locked => \"locked\"
            SizeProblem.TooBig(size, at) => `too big {size} {at.name} {at.lines}`
            _ => \"other\"",
            false,
        ),
    }
}

/// The program whose errors of type `from` become errors of type `to`,
/// and what it prints.
fn program(from: &str, errors: &[Made], to: &str) -> (String, String) {
    let mut src = TYPES.to_string();
    let _ = write!(
        src,
        "fn file(f: FileError) -> String {{
    match f {{
        FileError.Missing(path) => `missing {{path}}`
        FileError.Locked => \"locked\"
    }}
}}

fn size(s: SizeProblem) -> String {{
    match s {{
        SizeProblem.TooBig(size, at) => `too big {{size}} {{at.name}} {{at.lines}}`
    }}
}}

interface Source {{
    fn load(self, k: Int) -> Int ! {from}
}}

type Disk: Source {{
    base: Int

    fn load(self, k: Int) -> Int ! {from} {{
        try source(self.base + k)
    }}
}}

fn pass<X>(f: fn(Int) -> Int ! X, k: Int) -> Int ! X {{
    try f(k)
}}

fn given(f: fn(Int) -> Int ! Error, k: Int) -> Int ! Error {{
    try f(k)
}}

fn wrapped(k: Int) -> Int ! {from} {{
    try source(k) context \"in\"
}}

fn source(k: Int) -> Int ! {from} {{
"
    );
    // The numbers have two digits; the last one has no error.
    for (i, (value, ..)) in errors.iter().enumerate() {
        let _ = writeln!(
            src,
            "    if k == {} {{\n        fail {value}\n    }}",
            10 + i
        );
    }
    src.push_str("    k\n}\n");
    let extra = if to == "Error" { ERROR_WAYS } else { &[] };
    let ways: Vec<_> = WAYS.iter().chain(extra).collect();
    for (name, body, _) in &ways {
        let _ = write!(
            src,
            "\nfn {name}(k: Int) -> Int ! {to} {{\n    {body}\n}}\n"
        );
    }
    let (arms, held) = arms(to);
    let _ = write!(
        src,
        "
fn say(name: String, k: Int, f: fn(Int) -> Int ! {to}) {{
    const n = f(k) catch e => {{
        const what = match e {{
            {arms}
        }}
        print(`{{name}} {{k}}: {{what}} | {{e}}`)
        return
    }}
    print(`{{name}} {{k}}: ok {{n}}`)
}}

fn text(k: Int) -> String ! {to} {{
    `ok {{try by_context(k)}}`
}}

fn direct(k: Int) -> String {{
    text(k) catch e => match e {{
        {arms}
    }}
}}

fn main() ! {to} {{
    for k in 10..={} {{
",
        10 + errors.len()
    );
    for (name, ..) in &ways {
        let _ = writeln!(src, "        say(\"{name}\", k, {name})");
    }
    src.push_str("        print(direct(k))\n    }\n    print(try by_contexts(10))\n}\n");

    let mut out = String::new();
    for (i, (_, shown, arm)) in errors.iter().enumerate() {
        let k = (10 + i).to_string();
        // An `Error`'s arms name variants only.
        let named = held
            || ["missing", "locked", "too big"]
                .iter()
                .any(|w| arm.starts_with(w));
        let what = if named { arm } else { "other" };
        for (name, _, context) in &ways {
            let line = format!("{name} K: {what} | {context}{shown}\n");
            out.push_str(&line.replace('K', &k));
        }
        out.push_str(&format!("{what}\n").replace('K', &k));
    }
    let k = 10 + errors.len();
    for (name, ..) in &ways {
        let _ = writeln!(out, "{name} {k}: ok {k}");
    }
    let _ = writeln!(out, "ok {k}");
    let last = format!("error: outer: cK: {}", errors[0].1);
    (src, out + &last.replace('K', "10") + "\n")
}

/// Runs `src` in the interpreter or as native code: what it printed, and
/// the first line of standard error that names an error or a panic.
fn run(name: &str, src: &str, native: bool) -> String {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-error-mixes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}-{native}.kav"));
    std::fs::write(&file, src).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_kavach"));
    command.arg("run").args(native.then_some("--native"));
    let ran = command.arg(&file).output().expect("runs");
    let errors = String::from_utf8_lossy(&ran.stderr).into_owned();
    let last = errors
        .lines()
        .find(|l| l.starts_with("error") || l.starts_with("panic"));
    let mut out = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
    if let Some(l) = last {
        out.push_str(l);
        out.push('\n');
    }
    match ran.status.code() {
        Some(0 | 1) => out,
        code => format!("{out}ended with {code:?}\n{errors}"),
    }
}

/// What is wrong with the program `name` in either engine, if anything.
fn wrong(name: &str, src: &str, expected: &str) -> Option<String> {
    [false, true].iter().find_map(|&native| {
        let got = run(name, src, native);
        let engine = if native {
            "native code"
        } else {
            "the interpreter"
        };
        (got != expected).then(|| {
            format!("{name} in {engine}:\n{got}--- expected:\n{expected}--- program:\n{src}")
        })
    })
}

#[test]
fn an_error_is_the_same_whichever_way_it_goes() {
    let mut bad = Vec::new();
    for (i, (from, errors, targets)) in SOURCES.iter().enumerate() {
        for to in *targets {
            let (src, expected) = program(from, errors, to);
            let name = format!("{i}-{}", to.trim_matches(['[', ']']));
            bad.extend(wrong(&name, &src, &expected));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}
