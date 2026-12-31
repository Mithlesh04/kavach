// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `--fn` and `--test` (spec 10.9): `kavach run file --fn name` runs one function
//! instead of `main`; `kavach test file --fn name` runs only that
//! function's examples and generated tests.

use std::process::{Command, Output};

const ORDERS: &str = "fn total_paid() -> Int\n    example total_paid() == 30\n{\n    [10, 20].sum(n => n)\n}\n\n\
fn greet() {\n    print(\"hi\")\n}\n\n\
fn twice(n: Int) -> Int\n    example twice(2) == 5\n{\n    n * 2\n}\n\n\
type Order {\n    cents: Int\n\n    fn euros(self) -> Int\n        example Order(cents: 250).euros() == 2\n    {\n        self.cents / 100\n    }\n}\n\n\
test \"a block\" {\n    assert total_paid() == 0\n}\n\n\
fn main() {\n    greet()\n}\n";

/// Runs `kavach` with `args` on the orders file, in a folder of its own.
fn kavach(name: &str, args: &[&str]) -> Output {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-one-fn-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("orders.kav"), ORDERS).unwrap();
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(args)
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

#[test]
fn run_fn_runs_one_function_and_prints_its_result() {
    let cases: [(&[&str], i32, &str, &str); 4] = [
        (&["--fn", "total_paid"], 0, "30\n", ""),
        // `()` prints nothing of its own.
        (&["--fn", "greet"], 0, "hi\n", ""),
        (
            &["--fn", "twice"],
            1,
            "",
            "error: kavach run --fn: twice takes arguments; it runs a function that takes none\n",
        ),
        (
            &["--fn", "nothing"],
            1,
            "",
            "error: kavach run --fn: the program declares no function `nothing`\n",
        ),
    ];
    for (n, (flags, code, out, err)) in cases.into_iter().enumerate() {
        let mut args = vec!["run", "orders.kav"];
        args.extend(flags);
        let got = kavach(&format!("run{n}"), &args);
        assert_eq!(
            got.status.code(),
            Some(code),
            "{flags:?}: {}",
            text(&got.stderr)
        );
        assert_eq!(text(&got.stdout), out, "{flags:?}");
        assert_eq!(text(&got.stderr), err, "{flags:?}");
    }
}

#[test]
fn test_fn_runs_only_that_functions_tests() {
    let got = kavach(
        "test",
        &["test", "orders.kav", "--fn", "total_paid", "--seed", "1"],
    );
    let out = text(&got.stdout);
    assert_eq!(got.status.code(), Some(0), "{out}{}", text(&got.stderr));
    assert!(
        out.contains("✓ total_paid: example total_paid() == 30\n1 passed, 0 failed\n"),
        "{out}"
    );
    // Not the failing example of `twice`, nor the `test` block.
    assert!(!out.contains("twice") && !out.contains("a block"), "{out}");

    // A method, named with its type.
    let got = kavach("method", &["test", "orders.kav", "--fn", "Order.euros"]);
    let out = text(&got.stdout);
    assert_eq!(got.status.code(), Some(0), "{out}");
    assert!(out.contains("✓ Order.euros: example"), "{out}");
    assert!(!out.contains("total_paid"), "{out}");

    // A failing example still fails the run.
    let got = kavach("fails", &["test", "orders.kav", "--fn", "twice"]);
    assert_eq!(got.status.code(), Some(1), "{}", text(&got.stdout));

    let got = kavach("missing", &["test", "orders.kav", "--fn", "nothing"]);
    assert_eq!(got.status.code(), Some(1));
    assert_eq!(
        text(&got.stderr),
        "error: kavach test --fn: the program declares no function `nothing`\n"
    );
}

#[test]
fn test_test_runs_one_block() {
    let got = kavach("block", &["test", "orders.kav", "--test", "a block"]);
    let out = text(&got.stdout);
    // The block's `assert` fails; nothing else runs.
    assert_eq!(got.status.code(), Some(1), "{out}");
    assert!(out.contains("✗ test \"a block\""), "{out}");
    assert!(out.contains("0 passed, 1 failed\n"), "{out}");
    assert!(!out.contains("example") && !out.contains("seed"), "{out}");

    let got = kavach("no-block", &["test", "orders.kav", "--test", "nothing"]);
    assert_eq!(got.status.code(), Some(1));
    assert_eq!(
        text(&got.stderr),
        "error: kavach test --test: the program has no `test` block \"nothing\"\n"
    );
}

/// A project whose function is in a module and isn't `pub`: what a
/// function gives, how it fails and where it panics.
const SHOP: &str = "type Item {\n    name: String\n}\n\ntype Bad = Empty | Full(n: Int)\n\n\
pub fn count() -> Int { 1 }\n\n\
fn first() -> Item {\n    print(\"in\")\n    Item(name: \"soda\")\n}\n\n\
fn full() -> Int ! Bad {\n    fail Bad.Full(n: count())\n}\n\n\
fn past() -> Int {\n    [1][count()]\n}\n\n\
fn hide(text: String) -> secret String {\n    text\n}\n\n\
fn key() -> secret String {\n    hide(\"abc\")\n}\n";

#[test]
fn run_native_fn_does_what_the_interpreter_does() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-one-fn-native-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"shop-app\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let main =
        "use shop\n\nfn here() -> Int? {\n    none\n}\n\nfn main() {\n    print(shop.count())\n}\n";
    std::fs::write(dir.join("src/main.kav"), main).unwrap();
    std::fs::write(dir.join("src/shop.kav"), SHOP).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .current_dir(&dir)
            .arg("run")
            .args(args)
            .output()
            .unwrap();
        (out.status.code(), text(&out.stdout), text(&out.stderr))
    };
    let cases = [
        ("src/shop.kav", "first", 0, "in\nItem(name: \"soda\")\n"),
        ("src/shop.kav", "full", 1, ""),
        ("src/shop.kav", "past", 101, ""),
        ("src/shop.kav", "key", 0, "<secret>\n"),
        ("src/shop.kav", "hide", 1, ""),
        ("src/shop.kav", "nothing", 1, ""),
        ("src/main.kav", "here", 0, "none\n"),
        ("src/main.kav", "main", 0, "1\n"),
    ];
    for (file, name, code, out) in cases {
        let interpreted = run(&[file, "--fn", name]);
        assert_eq!(interpreted.0, Some(code), "{name}: {}", interpreted.2);
        assert_eq!(interpreted.1, out, "{name}");
        assert_eq!(
            run(&["--native", file, "--fn", name]),
            interpreted,
            "{name}"
        );
    }
}
