// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names that are allowed (spec 1.6, 1.15): every contextual keyword of
//! spec 1.6's table as an ordinary name of every kind, and every built-in
//! function's name for what can't be called. The programs are generated,
//! and run by the interpreter and as native code. What is refused is in
//! `compiler/driver/tests/names.rs`.

use std::collections::BTreeSet;
use std::process::Command;

/// The words in the first column of spec 1.6's table of contextual
/// keywords.
fn contextual_words() -> BTreeSet<String> {
    let spec = include_str!("../../../docs/spec/01-basics/06-keywords.md");
    let table = &spec[spec.find("| Word | Keyword only in |").expect("the table")..];
    let mut words = BTreeSet::new();
    for row in table.lines().skip(2).take_while(|l| l.starts_with('|')) {
        let first = row.split('|').nth(1).expect("a first column");
        words.extend(first.split('`').skip(1).step_by(2).map(str::to_string));
    }
    words
}

/// Runs `program` both ways, and gives each run's output.
fn run(name: &str, program: &str) -> [String; 2] {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-names-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("names.kav");
    std::fs::write(&file, program).unwrap();
    let runs = [vec!["run"], vec!["run", "--native"]].map(|args| {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(&args)
            .arg(&file)
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{args:?}\n{program}\n{errors}");
        String::from_utf8_lossy(&out.stdout).to_string()
    });
    let _ = std::fs::remove_dir_all(&dir);
    runs
}

/// A variable, a constant, a parameter, a field, an argument, a dict key
/// and value, a lambda's parameter, a loop's and a match's name called `W`.
const VALUES: &str = "type HasN { W: Int }

fn param_N(W: Int) -> Int {
    W + 1
}

fn values_N() -> Int {
    let W = 3
    W += 1
    const r = HasN(W: W)
    const f = W => W * 2
    const d = {W: W}
    let all_of_it = r.W + f(1) + param_N(W: 2) + (d[\"W\"] ?? 0)
    for W in 0..3 {
        all_of_it += W
    }
    const some: Int? = 5
    if let W = some {
        all_of_it += W
    }
    all_of_it
}

fn const_N() -> Int {
    const W = [10, 20]
    W[1]
}
";

/// What `values_N` gives: 4 + 2 + 3 + 4 + (0 + 1 + 2) + 5.
const VALUES_GIVE: &str = "21 20";

#[test]
fn contextual_keywords_are_ordinary_names() {
    let words = contextual_words();
    assert!(words.len() >= 50, "{words:?}");
    let words: Vec<String> = words.into_iter().collect();
    // A file holds at most 500 lines (spec 12.1): ten words each.
    for (part, words) in words.chunks(10).enumerate() {
        let (mut program, mut main, mut want) = (String::new(), String::new(), String::new());
        for (i, w) in words.iter().enumerate() {
            program += &VALUES.replace('N', &i.to_string()).replace('W', w);
            // A function of the name, called first on a line and as a value.
            program += &format!(
                "\nfn {w}(n: Int) -> Int {{\n    n * 10\n}}\n\nfn call_{i}() -> Int {{\n    {w}({w}(1))\n}}\n\n"
            );
            main += &format!("    print(\"{w}\", values_{i}(), const_{i}(), call_{i}())\n");
            want += &format!("{w} {VALUES_GIVE} 100\n");
        }
        program += &format!("fn main() {{\n{main}}}\n");
        for got in run(&format!("words-{part}"), &program) {
            assert_eq!(got, want);
        }
    }
}

#[test]
fn builtin_function_names_for_what_cant_be_called() {
    let names = [
        "print",
        "debug",
        "ask",
        "panic",
        "env",
        "embed",
        "embed_text",
        "embed_dir",
        "site_id",
        "reveal",
        "alloc",
        "free",
    ];
    let (mut program, mut main, mut want) = (String::new(), String::new(), String::new());
    for (i, w) in names.iter().enumerate() {
        program += &VALUES.replace('N', &i.to_string()).replace('W', w);
        // A method of the name, reached through its value.
        program += &format!(
            "\ntype Log{i} {{\n    n: Int\n\n    fn {w}(self, n: Int) -> Int {{\n        self.n + n\n    }}\n}}\n\n"
        );
        main += &format!("    print(\"{w}\", values_{i}(), const_{i}(), Log{i}(n: 1).{w}(2))\n");
        want += &format!("{w} {VALUES_GIVE} 3\n");
    }
    program += &format!("fn main() {{\n{main}}}\n");
    for got in run("builtins", &program) {
        assert_eq!(got, want);
    }
}
