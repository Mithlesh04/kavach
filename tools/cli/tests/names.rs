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
    // Other languages' words are refused only as that language's habit
    // (13.6): `switch(2)` calls the program's own function.
    let habits = [
        "class",
        "def",
        "import",
        "public",
        "private",
        "protected",
        "internal",
        "async",
        "await",
        "switch",
        "throw",
        "raise",
        "except",
        "elif",
        "mut",
        "include",
    ];
    let words: Vec<String> = (words.into_iter())
        .chain(habits.map(str::to_string))
        .collect();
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

/// The built-in types a file may have its own of, from spec 1.15's list
/// (`compiler/driver/tests/names.rs` checks the list).
fn free_types() -> Vec<&'static str> {
    let spec = include_str!("../../../docs/spec/01-basics/15-reusing-names.md");
    let list = (spec.lines())
        .find(|l| l.starts_with("**The types a file may have its own of:**"))
        .expect("the list");
    list.split('`').skip(1).step_by(2).collect()
}

/// A program with a type `NAME` of its own that still spawns, counts a
/// range, bounds `T: Number`, parses, orders, drops, shows and adds with
/// the built-in ones. The parts that name `NAME` itself are left out.
const OWN_TYPE: &str = "type NAME {
    n: Int

    fn wait(self) -> Int {
        self.n * 100
    }
}

fn own(x: NAME) -> NAME {
    NAME(n: x.n + 1)
}

fn twice(n: Int) -> Int {
    n * 2
}

fn read(text: String) -> Int {
    Int(text) catch 9
}
//Number
fn plus<T: Number>(a: T, b: T) -> T {
    a + b
}
//Add
type Money: Add {
    cents: Int

    fn add(self, other: Money) -> Money {
        Money(cents: self.cents + other.cents)
    }
}
//Comparable
type Age: Comparable {
    years: Int

    fn compare(self, other: Age) -> Int {
        self.years - other.years
    }
}
//Display
type Point: Display {
    x: Int

    fn display(self) -> String {
        `<{self.x}>`
    }
}
//Drop
type Door: Drop {
    id: Int

    fn drop(self) {
        print(\"closed\", self.id)
    }
}
//
fn main() {
    const task = spawn twice(4)
    print(own(NAME(n: 1)).n, own(NAME(n: 2)).wait(), task.wait() catch 0)
    const list = [own(NAME(n: 3)), NAME(n: 4)]
    print(list.sum(x => x.n), (0..4).sum(i => i), [3, 1, 2].sort())
    for i in 0..2 {
        print(i)
    }
    const d = {\"a\": NAME(n: 7)}
    print(d[\"a\"]?.n ?? 0, read(\"x\"), read(\"12\"))
    //Number plus(1, 2)
    //Add (Money(cents: 2) + Money(cents: 3)).cents
    //Comparable Age(years: 3) < Age(years: 4)
    //Display Point(x: 5)
    //Drop Door(id: 6).id
}
";

const OWN_TYPE_GIVES: &str = "2 300 8
8 6 [1, 2, 3]
0
1
7 9 12
";

/// `OWN_TYPE` for `name`, and what it prints.
fn own_type(name: &str) -> (String, String) {
    let (mut program, mut want) = (String::new(), OWN_TYPE_GIVES.to_string());
    let mut skipping = false;
    for line in OWN_TYPE.lines() {
        if let Some(part) = line.strip_prefix("//") {
            skipping = part == name;
            continue;
        }
        if let Some((part, value)) = (line.strip_prefix("    //")).and_then(|l| l.split_once(' ')) {
            if part != name {
                program += &format!("    print({value})\n");
                want += match part {
                    "Number" => "3\n",
                    "Add" => "5\n",
                    "Comparable" => "true\n",
                    "Display" => "<5>\n",
                    _ => "6\nclosed 6\n",
                };
            }
            continue;
        }
        if !skipping {
            program += &line.replace("NAME", name);
            program.push('\n');
        }
    }
    (program, want)
}

#[test]
fn own_types_beside_the_builtin_ones() {
    let names = free_types();
    assert!(names.len() > 40, "{names:?}");
    for name in names {
        let (program, want) = own_type(name);
        for got in run(&format!("own-{name}"), &program) {
            // The door closes when its value is last used, or at the end.
            let sorted = |s: &str| {
                let mut lines: Vec<&str> = s.lines().collect();
                lines.sort_unstable();
                lines.join("\n")
            };
            assert_eq!(sorted(&got), sorted(&want), "{name}\n{got}");
        }
    }
}

#[test]
fn own_interfaces_named_like_builtin_ones() {
    let names = free_types();
    for (part, names) in names.chunks(20).enumerate() {
        let (mut program, mut main, mut want) = (String::new(), String::new(), String::new());
        for (i, w) in names.iter().enumerate() {
            program += &format!(
                "interface {w} {{\n    fn size(self) -> Int\n}}\n\ntype Has{i}: {w} {{\n    n: Int\n\n    fn size(self) -> Int {{\n        self.n + {i}\n    }}\n}}\n\nfn size{i}(x: {w}) -> Int {{\n    x.size()\n}}\n\nfn same{i}<T: {w}>(x: T) -> Int {{\n    x.size()\n}}\n\n"
            );
            main += &format!("    print(size{i}(Has{i}(n: 1)), same{i}(Has{i}(n: 2)))\n");
            want += &format!("{} {}\n", i + 1, i + 2);
        }
        program += &format!("fn main() {{\n{main}}}\n");
        for got in run(&format!("interfaces-{part}"), &program) {
            assert_eq!(got, want);
        }
    }
}
