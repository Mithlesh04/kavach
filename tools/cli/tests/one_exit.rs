// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code lets go of a function's locals in one place: every return
//! of the function goes to one exit block (`compiler/backend/cranelift/
//! src/locals.rs`). When each return released every local itself, a
//! function with n `try` calls had n² releases, and a `main` of 70 took
//! 50 s to compile in `kavach run --native`.

use std::process::Command;

/// A function of 60 `try` calls, so 61 ways out, and `for` loops that
/// return from inside: one whose variable borrows its item and one that
/// returns the item itself.
fn program() -> String {
    let mut tries = String::new();
    let mut sum = Vec::new();
    for i in 0..60 {
        tries += &format!("    const a{i} = try need(words.get({}), {i})\n", i % 3);
        sum.push(format!("a{i}.len()"));
    }
    format!(
        "type Missing = Gone(at: Int)

fn need<T>(x: T?, at: Int) -> T ! Missing {{
    if let v = x {{
        return v
    }}
    fail Missing.Gone(at: at)
}}

fn first_long(words: [String]) -> String {{
    for w in words {{
        if w.len() > 3 {{
            return \"long\"
        }}
    }}
    \"short\"
}}

fn pick(words: [String]) -> String {{
    for w in words {{
        if w.len() > 3 {{
            return w
        }}
    }}
    \"none\"
}}

fn many(words: [String]) -> Int ! Missing {{
{tries}    {}
}}

fn main() {{
    const words = [\"Anna\", \"muffin\", \"soda\"]
    print(first_long(words))
    print(pick(words))
    print(many(words) catch e => -1)
    print(many([\"Liam\"]) catch e => -2)
}}
",
        sum.join(" + ")
    )
}

fn run_native(env: (&str, &str)) -> (String, String) {
    let name = format!("kavach-one-exit-{}-{}", env.0, std::process::id());
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    std::fs::write(&file, program()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env(env.0, env.1)
        .args(["run", "--native"])
        .arg(&file)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const EXPECTED: &str = "long\nAnna\n280\n-2\n";

#[test]
fn every_return_lets_go_of_the_locals_once() {
    let (out, said) = run_native(("KAVACH_CHECK_LEAKS", "1"));
    assert_eq!(out, EXPECTED, "{said}");
    assert!(!said.contains("not freed"), "{said}");
}

#[test]
fn a_function_with_many_ways_out_has_one_return() {
    let (out, ir) = run_native(("KAVACH_CLIF", "1"));
    assert_eq!(out, EXPECTED);
    let many = (ir.split("\n; "))
        .find(|f| f.lines().next().is_some_and(|l| l.ends_with("many")))
        .unwrap();
    assert_eq!(many.matches(" return").count(), 1, "{many}");
}
