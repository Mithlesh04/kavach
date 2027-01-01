// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Running a part of a program and reading what it gives (spec 13.14):
//! `kavach eval` in a project, `kavach test <place>`, `--short` and
//! `kavach output`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const FILES: &[(&str, &str)] = &[
    (
        "kavach.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[test]\ncases = 20\n",
    ),
    (
        "src/main.kav",
        "use shop.cart\n\nfn main() {\n    for i in 1..=100 {\n        print(`line {i}: {cart.total([i])}`)\n    }\n}\n",
    ),
    (
        "src/shop/cart.kav",
        "/// The price of all.\npub fn total(ids: [Int]) -> Int\n    require ids.len() < 5 and ids.all(i => i > -1000 and i < 1000)\n{\n    ids.sum(id => price(id))\n}\n\nfn price(id: Int) -> Int\n    require id > -1000 and id < 1000\n{\n    id * 10\n}\n\npub fn broken(n: Int) -> Int {\n    10 / n\n}\n\npub fn parse(text: String) -> Int ! Error {\n    try Int(text)\n}\n",
    ),
    (
        "src/shop/cart.test.kav",
        "test \"two\" {\n    assert total([1, 2]) == 30\n}\n\ntest \"wrong\" {\n    assert total([1]) == 11\n}\n",
    ),
];

/// A folder with these files, gone when it is dropped.
struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Project {
    fn new(name: &str, files: &[(&str, &str)]) -> Project {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (path, text) in files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Project(dir)
    }
}

/// What `kavach` says with `args`, and its exit code.
fn kavach(dir: &Path, args: &[&str]) -> (String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    let text = String::from_utf8_lossy(&text).replace("\r\n", "\n");
    (text, out.status.code().unwrap_or(-1))
}

#[test]
fn an_expression_sees_the_project() {
    let p = Project::new("eval-project", FILES);
    for (args, says, code) in [
        (&["eval", "cart.total([1, 2])"][..], "30\n", 0),
        (&["eval", "shop.cart.total([3])"], "30\n", 0),
        (&["eval", "`{[1, 2].map(cart => cart + 1)}`"], "[2, 3]\n", 0),
        (&["eval", "json.stringify([1, 2])"], "[1,2]\n", 0),
        // A private function, from inside its module.
        (&["eval", "--in", "shop.cart", "price(4)"], "40\n", 0),
        (&["eval", "--in", "cart", "price(4)"], "40\n", 0),
        (&["eval", "try cart.parse(\"12\")"], "12\n", 0),
        (&["eval", "cart.price(4)"], "private", 1),
        (&["eval", "try cart.parse(\"a\")"], "error: ", 1),
        (&["eval", "--in", "nope", "1"], "no module `nope`", 1),
    ] {
        let (said, ended) = kavach(&p.0, args);
        assert!(ended == code, "{args:?}: {said}");
        match says.ends_with('\n') {
            true => assert_eq!(said, says, "{args:?}"),
            false => assert!(said.contains(says), "{args:?}: {said}"),
        }
    }
    let alone = Project::new("eval-alone", &[]);
    assert_eq!(kavach(&alone.0, &["eval", "1 + 2"]), ("3\n".into(), 0));
}

/// A name without its module: an expression has no `use` to write.
#[test]
fn an_expression_says_the_module_it_lacks() {
    let p = Project::new("eval-bare", FILES);
    let (said, code) = kavach(&p.0, &["eval", "--short", "total([1])"]);
    assert_eq!(code, 1);
    assert!(
        said.contains("`total` is not defined: write `shop.cart.total`\n"),
        "{said}"
    );
}

#[test]
fn a_place_has_its_own_tests() {
    let p = Project::new("test-place", FILES);
    for (place, says, never) in [
        ("cart.total", "✓ total", "✗ broken"),
        ("cart.broken", "✗ broken", "✓ total"),
        ("shop.cart", "✗ broken", "line 1"),
        ("shop.cart.test:2", "1 passed, 0 failed", "✗ broken"),
        (
            "src/shop/cart.test.kav:5-6",
            "0 passed, 1 failed",
            "✗ broken",
        ),
        ("shop.cart:15", "✗ broken", "✓ total"),
    ] {
        let (said, _) = kavach(&p.0, &["test", place]);
        assert!(
            said.contains(says) && !said.contains(never),
            "{place}: {said}"
        );
    }
    let (said, code) = kavach(&p.0, &["test", "nope.nothing"]);
    assert!(code == 1 && said.contains("nothing is named"), "{said}");
}

#[test]
fn a_short_answer_keeps_the_whole_output() {
    let p = Project::new("short", FILES);
    let (said, code) = kavach(&p.0, &["run", "--short"]);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!((code, lines.len()), (0, 31), "{said}");
    assert_eq!(lines[0], "line 1: 10");
    assert_eq!(lines[10], "… 70 lines left out: kavach output 11-80");
    assert_eq!(lines[30], "line 100: 1000");
    assert_eq!(kavach(&p.0, &["output"]), (said, 0));
    let some = kavach(&p.0, &["p", "11-12"]);
    assert_eq!(some, ("line 11: 110\nline 12: 120\n".into(), 0));
    let found = kavach(&p.0, &["output", "--find", ": 420"]);
    assert_eq!(found, ("42: line 42: 420\n".into(), 0));
    assert!(kavach(&p.0, &["output", "500"]).0.contains("100 lines"));
    assert_eq!(kavach(&p.0, &["output", "--find", "nope"]).1, 1);
}

/// The options go last too, but for `run`, where they are the program's.
#[test]
fn a_short_answer_is_asked_for_anywhere() {
    let p = Project::new("short-last", FILES);
    for args in [
        &["test", "--short", "shop.cart.total"][..],
        &["test", "shop.cart.total", "--short"],
        &["test", "shop.cart.total", "--limit", "20", "--short"],
        &["eval", "cart.total([1])", "--short"],
        &["run", "--short", "--limit", "20", "src/main.kav"],
    ] {
        let (said, code) = kavach(&p.0, args);
        assert!(code == 0 && said.lines().count() < 40, "{args:?}: {said}");
        let (kept, _) = kavach(&p.0, &["output"]);
        assert_eq!(kept, said, "{args:?}");
    }
    let (said, _) = kavach(&p.0, &["output", "--find", "^line (7|99):"]);
    assert_eq!(said, "7: line 7: 70\n99: line 99: 990\n");
    let (said, code) = kavach(&p.0, &["run", "src/main.kav", "--short"]);
    assert!(code == 2 && said.contains("come before the file"), "{said}");
}

/// A wrong command line shows its own command's usage, never all of it.
#[test]
fn a_wrong_command_line_has_a_short_answer() {
    let p = Project::new("short-wrong", FILES);
    for args in [
        &["test", "--no-such"][..],
        &["find"],
        &["callers"],
        &["check", "--no-such"],
        &["eval", "--no-such", "1", "2"],
        &["read"],
        &["edit", "swap", "x"],
    ] {
        let (said, code) = kavach(&p.0, args);
        let name = format!("kavach {}", args[0]);
        assert!(code == 2 && said.contains(&name), "{args:?}: {said}");
        assert!(said.len() < 1800, "{args:?}: {said}");
    }
}

#[test]
fn a_short_test_names_only_what_failed() {
    let p = Project::new("short-test", FILES);
    let (said, code) = kavach(&p.0, &["t"]);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains("✗ broken") && said.contains("wrong"),
        "{said}"
    );
    for never in ["✓ total", "weakly tested (", "seed ", "How to fix"] {
        assert!(!said.contains(never), "{never}: {said}");
    }
    assert!(said.ends_with("exit code 1\n"), "{said}");
    assert!(
        kavach(&p.0, &["output", "--find", "✓ total"])
            .0
            .contains("✓ total")
    );
}

#[test]
fn a_short_check_has_a_line_for_each_error() {
    let p = Project::new("short-check", FILES);
    let (said, code) = kavach(&p.0, &["check", "--short"]);
    assert_eq!((code, said.lines().count()), (0, 3), "{said}");
    assert!(said.contains("warning unused: `parse`") && said.ends_with("\nok\n"));
    let bad: String = (0..30)
        .map(|i| format!("pub fn f{i}() -> Int {{ nope{i} }}\n"))
        .collect();
    fs::write(p.0.join("src/bad.kav"), bad).unwrap();
    let (said, code) = kavach(&p.0, &["c"]);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!((code, lines.len()), (1, 22), "{said}");
    assert!(
        lines[0].starts_with("src/bad.kav:1 unknown-name: `nope0` is not defined"),
        "{said}"
    );
    assert!(lines[20].starts_with("… "), "{said}");
}

#[test]
fn a_program_that_goes_on_is_stopped() {
    let code = "fn main() {\n    print(\"on\")\n    let n = 0\n    while true {\n        n = (n + 1) % 1000\n    }\n}\n";
    let p = Project::new("short-limit", &[("on.kav", code)]);
    let (said, code) = kavach(&p.0, &["run", "--short", "--limit", "1", "on.kav"]);
    assert_eq!(code, 124, "{said}");
    assert!(
        said.contains("stopped after 1 second (`--limit`)"),
        "{said}"
    );
}
