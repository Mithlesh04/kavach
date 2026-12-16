// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Projects (spec 10.3, 10.5): `kavach new`, then `run`, `build` and
//! `check` with no file, from the project folder or below it.

use std::path::Path;
use std::process::{Command, Output};

fn kavach(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn new_projects_run_build_and_check_without_a_file() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-project-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    // A name `kavach new` refuses is a problem found: exit code 1, and no
    // folder (spec 10.5).
    assert_eq!(kavach(&base, &["new", "MyShop"]).status.code(), Some(1));
    assert!(!base.join("MyShop").exists());
    assert!(kavach(&base, &["new", "demo-app"]).status.success());
    let root = base.join("demo-app");
    for file in ["kavach.toml", "src/main.kav", ".gitignore"] {
        assert!(root.join(file).is_file(), "{file} is missing");
    }
    assert_eq!(
        kavach(&base, &["new", "demo-app"]).status.code(),
        Some(1),
        "it must not overwrite"
    );
    // So is a file that doesn't exist, for each command that reads one.
    for command in ["run", "check", "build", "test"] {
        let out = kavach(&root, &[command, "src/orders.kav"]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{command}: {err}");
        assert!(err.contains("src/orders.kav"), "{command}: {err}");
    }

    let run = kavach(&root.join("src"), &["run"]);
    assert_eq!(String::from_utf8_lossy(&run.stdout), "Hello, world!\n");
    assert!(kavach(&root, &["check"]).status.success());
    // Machine-readable checks find the entry file too (spec 13.6).
    for args in [
        &["check", "--format", "json"][..],
        &["check", "--format", "json", "src/main.kav"],
    ] {
        let check = kavach(&root, args);
        assert!(
            check.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&check.stdout)
        );
    }

    std::fs::write(
        root.join("src/main.kav"),
        "use std.cli\n\nfn main() {\n    print(cli.args())\n}\n",
    )
    .unwrap();
    let run = kavach(&root, &["run", "--", "a", "b"]);
    assert_eq!(String::from_utf8_lossy(&run.stdout), "[\"a\", \"b\"]\n");
    // With a file, the `--` is Kavach's in every way of running it.
    for way in [&["run"][..], &["run", "--native"], &["run", "--dry-run"]] {
        let args = [way, &["src/main.kav", "--", "a", "b"]].concat();
        let run = kavach(&root, &args);
        let out = String::from_utf8_lossy(&run.stdout);
        assert!(out.ends_with("[\"a\", \"b\"]\n"), "{way:?}: {out}");
    }

    assert!(kavach(&root, &["build"]).status.success());
    let exe = root
        .join(".kavach/bin")
        .join(format!("demo-app{}", std::env::consts::EXE_SUFFIX));
    let out = Command::new(&exe).arg("x").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), "[\"x\"]\n");
    let _ = std::fs::remove_dir_all(&base);
}

/// Inside a project, `--dry-run` stays Kavach's flag: no capability call
/// runs and `ask` calls no model (spec 8.5), with or without the file.
#[test]
fn a_dry_run_inside_a_project_executes_nothing() {
    let bot = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/05-refund-bot");
    for args in [
        &["run", "--dry-run"][..],
        &["run", "--dry-run", "src/main.kav"],
    ] {
        let out = kavach(&bot, args);
        // A dry run reports each call it didn't make on the error stream.
        let said = String::from_utf8_lossy(&out.stdout).to_string()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(
            said.contains("[dry run] Payments.refund(") && said.contains("[dry run] ask("),
            "{args:?}: {said}"
        );
    }
}

/// `orders.test.kav` is the tests of `orders` (spec 11.8): it sees the
/// module's private names, `run` leaves its tests out, and one with no
/// module beside it is an error.
#[test]
fn test_files_sit_beside_their_module() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-test-files-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src/billing")).unwrap();
    std::fs::write(root.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).unwrap();
    write(
        "src/main.kav",
        "use orders\n\nfn main() {\n    print(orders.total([3, 4]))\n}\n",
    );
    write(
        "src/orders.kav",
        "pub fn total(xs: [Int]) -> Int\n    require xs.len() < 100\n{\n    xs.sum(x => double(x % 1000))\n}\n\nfn double(x: Int) -> Int\n    require x > -1000 and x < 1000\n{\n    x * 2\n}\n",
    );
    write(
        "src/orders.test.kav",
        "test \"total doubles every item\" {\n    assert total([1, 2]) == 6\n    assert double(5) == 10\n}\n",
    );
    let run = kavach(&root, &["run"]);
    assert_eq!(String::from_utf8_lossy(&run.stdout), "14\n");
    let test = kavach(&root, &["test", "src/main.kav"]);
    let out =
        String::from_utf8_lossy(&test.stdout).to_string() + &String::from_utf8_lossy(&test.stderr);
    assert!(out.contains("✓ test \"total doubles every item\""), "{out}");
    // A build leaves the tests out (spec 11.8), so native code builds it.
    let built = kavach(&root, &["run", "--native"]);
    assert_eq!(
        String::from_utf8_lossy(&built.stdout),
        "14
",
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    write(
        "src/billing/invoice.test.kav",
        "test \"alone\" {\n    assert true\n}\n",
    );
    let check = kavach(&root, &["check"]);
    let err = String::from_utf8_lossy(&check.stderr);
    assert!(!check.status.success());
    assert!(
        err.contains("`invoice.test.kav` holds the tests of `invoice.kav`, but there is no `invoice.kav` beside it"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// `kavach test` in a project (spec 11.4): found cases go to the file of
/// the module they were found in, and the report's paths are relative.
#[test]
fn found_cases_go_to_their_modules_file() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-found-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    std::fs::write(
        root.join("src/main.kav"),
        "use orders\n\nfn main() {\n    print(orders.fee(1))\n}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/orders.kav"),
        "pub fn fee(amount: Int) -> Int {\n    amount + 1\n}\n\npub fn note() -> String {\n    \"ok\"\n}\n",
    )
    .unwrap();
    let test = kavach(&root, &["test", "--seed", "7"]);
    let out =
        String::from_utf8_lossy(&test.stdout).to_string() + &String::from_utf8_lossy(&test.stderr);
    assert!(out.contains("    src/orders.kav:2   amount + 1"), "{out}");
    assert!(out.contains("  src/orders.kav:5   note"), "{out}");
    assert!(out.contains("saved to tests/found/orders.kavf"), "{out}");
    assert!(root.join("tests/found/orders.kavf").is_file());
    assert!(!root.join("tests/found/main.kavf").exists());
    let _ = std::fs::remove_dir_all(&root);
}

/// A found case whose value now breaks an invariant (spec 11.4) is taken
/// out of its file, and the run says so, instead of failing for good.
#[test]
fn found_cases_that_break_an_invariant_are_dropped() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-found-inv-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("tests/found")).unwrap();
    std::fs::write(
        root.join("kavach.toml"),
        "[package]
name = \"runs\"
",
    )
    .unwrap();
    std::fs::write(
        root.join("src/lib.kav"),
        "pub type Run {
    pub events: [Int]
    pub passed: Bool

    invariant passed == events.is_empty()
}

pub fn failed(runs: [Run]) -> Int
    ensure result == runs.count(r => not r.events.is_empty())
{
    runs.count(r => not r.passed)
}
",
    )
    .unwrap();
    let found = root.join("tests/found/lib.kavf");
    let line = "failed([Run(events: [], passed: false)])";
    std::fs::write(
        &found,
        format!(
            "// Found by `kavach test` (spec 11.4). Generated: commit it, never edit it.
{line}
"
        ),
    )
    .unwrap();
    let test = kavach(&root, &["test", "--seed", "7"]);
    let out =
        String::from_utf8_lossy(&test.stdout).to_string() + &String::from_utf8_lossy(&test.stderr);
    assert!(test.status.success(), "{out}");
    assert!(
        out.contains(
            "dropped a saved case that breaks the invariant `Run: passed == events.is_empty()`"
        ),
        "{out}"
    );
    assert!(!std::fs::read_to_string(&found).unwrap().contains(line));
    let _ = std::fs::remove_dir_all(&root);
}

/// `kavach test` names each module nothing written by a person checks
/// (spec 11.9): no example, ensure, invariant or test, in it or beside it.
#[test]
fn the_report_names_modules_nothing_checks() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-missed-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src/billing")).unwrap();
    std::fs::write(root.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    let write = |file: &str, text: &str| std::fs::write(root.join(file), text).unwrap();
    write(
        "src/main.kav",
        "use orders\nuse billing.invoice\n\nfn main() {\n    print(orders.fee(1))\n    print(invoice.label(2))\n}\n",
    );
    write(
        "src/orders.kav",
        "pub fn fee(amount: Int) -> Int\n    require amount < 1000\n    example fee(1) == 2\n{\n    amount + 1\n}\n",
    );
    write(
        "src/billing/invoice.kav",
        "pub fn label(n: Int) -> String {\n    `n{n}`\n}\n",
    );
    let report = || {
        let out = kavach(&root, &["test", "--seed", "7"]);
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
    };
    let first = report();
    write(
        "src/billing/invoice.test.kav",
        "test \"label\" {\n    assert label(2) == \"n2\"\n}\n",
    );
    let second = report();
    let _ = std::fs::remove_dir_all(&root);
    let heading = "nothing checked by hand (no example, ensure, invariant or test) in:\n";
    assert!(
        first.contains(&format!("{heading}  src/billing/invoice.kav\n")),
        "{first}"
    );
    assert!(!first.contains("  src/orders.kav\n"), "{first}");
    assert!(!second.contains(heading), "{second}");
}

/// `kavach test` stops a test that runs past sixty times its time budget,
/// and names it (spec 11.9): one stuck in `accept` would wait forever.
#[test]
fn a_stuck_test_is_named_and_stopped() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-stuck-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    let toml = "[package]\nname = \"stuck\"\n\n[test]\ntime_budget = \"50ms\"\n";
    std::fs::write(root.join("kavach.toml"), toml).unwrap();
    std::fs::write(
        root.join("src/main.kav"),
        "use std.net\n\nfn main() {\n    print(\"hi\")\n}\n\ntest \"waits for a client\" uses Net {\n    const listener = net.listen(\"127.0.0.1:0\") catch e => panic(`{e}`)\n    const _conn = listener.accept() catch e => panic(`{e}`)\n}\n",
    )
    .unwrap();
    let started = std::time::Instant::now();
    let out = kavach(&root, &["test"]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(
        err.contains("test \"waits for a client\" has run for"),
        "{err}"
    );
    assert!(started.elapsed().as_secs() < 30);
    let _ = std::fs::remove_dir_all(&root);
}

/// A build's files on the way go in the project's `.kavach/tmp/` and are
/// removed when it ends; `run --native` writes none (spec 10.3).
#[test]
fn a_build_works_in_the_project_folder() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-build-folder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    assert!(kavach(&base, &["new", "scratch-app"]).status.success());
    let root = base.join("scratch-app");
    let tmp = root.join(".kavach/tmp");
    assert!(kavach(&root, &["run", "--native"]).status.success());
    assert!(!tmp.exists(), "`run --native` wrote files");
    // A file where the folder goes: the build can't work there.
    std::fs::create_dir_all(root.join(".kavach")).unwrap();
    std::fs::write(&tmp, "").unwrap();
    assert!(!kavach(&root, &["build"]).status.success());
    std::fs::remove_file(&tmp).unwrap();
    let build = kavach(&root, &["build"]);
    let stderr = String::from_utf8_lossy(&build.stderr);
    assert!(build.status.success(), "{stderr}");
    let left: Vec<_> = std::fs::read_dir(&tmp).unwrap().collect();
    assert!(left.is_empty(), "left behind: {left:?}");
    let _ = std::fs::remove_dir_all(&base);
}

/// `check` gives the errors `run` stops on, word for word (spec 10.5): a
/// constant named like a variant gets one error, and its reads none (1.13).
#[test]
fn check_and_run_give_the_same_errors() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-same-errors-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    assert!(kavach(&base, &["new", "same-errors"]).status.success());
    let root = base.join("same-errors");
    let program = "tests/conformance/01-basics/constants-named-like-variants-get-one-error.kav";
    let program = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(program);
    std::fs::copy(program, root.join("src/main.kav")).unwrap();
    let errors = |args: &[&str]| {
        let out = kavach(&root, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    for file in [&[][..], &["src/main.kav"]] {
        let check = errors(&[&["check"][..], file].concat());
        assert!(check.contains("`SAVE` is not a variant"), "{check}");
        assert!(!check.contains("not defined"), "{check}");
        assert_eq!(errors(&[&["run"][..], file].concat()), check, "{file:?}");
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// A `time_budget` that isn't a time stops every command that reads
/// `kavach.toml`, with its line and exit code 1 (spec 10.11, 10.5).
#[test]
fn every_command_refuses_a_wrong_time_budget() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-time-budget-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/main.kav"), "fn main() {\n}\n").unwrap();
    for budget in [
        "500",
        "1h",
        "1.5s",
        "99999999999999999999m",
        "999999999999999999m",
    ] {
        let toml = format!("[package]\nname = \"shop\"\n\n[test]\ntime_budget = \"{budget}\"\n");
        std::fs::write(dir.join("kavach.toml"), toml).unwrap();
        for command in ["check", "run", "test", "build"] {
            let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
                .arg(command)
                .current_dir(&dir)
                .output()
                .unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert!(
                err.contains(&format!("`time_budget = \"{budget}\"` in [test]: write")),
                "{command}: {err}"
            );
            assert!(err.contains("--> kavach.toml:5"), "{command}: {err}");
            assert_eq!(out.status.code(), Some(1), "{command}: {err}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `run` and `build` need a place to start (spec 10.5): a file that only
/// declares, as one with only `test` blocks, is an error that says so.
#[test]
fn a_file_with_no_main_has_nothing_to_run() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-no-main-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("tests.kav"),
        "test \"sums\" {\n    assert 1 + 1 == 2\n}\n",
    )
    .unwrap();
    for args in [
        &["run", "tests.kav"][..],
        &["run", "--native", "tests.kav"],
        &["build", "tests.kav"],
    ] {
        let out = kavach(&dir, args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
        let why = "error: tests.kav has no `fn main` and no statements, so there is nothing to run; `kavach test` runs its tests";
        assert!(err.starts_with(why), "{args:?}: {err}");
    }
    assert!(kavach(&dir, &["test", "tests.kav"]).status.success());
    // Statements are the body of `main` (spec 1.3).
    std::fs::write(dir.join("script.kav"), "print(3)\n").unwrap();
    let out = kavach(&dir, &["run", "script.kav"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "3\n");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A file named without a folder, from its own folder, has the project's
/// `kavach.toml` too, found above it (spec 10.4).
#[test]
fn a_bare_file_name_finds_the_projects_settings() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-bare-name-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[limits]\nfile_lines = 2\n").unwrap();
    std::fs::write(dir.join("src/main.kav"), "fn main() {\n    print(1)\n}\n").unwrap();
    for (from, file) in [(dir.clone(), "src/main.kav"), (dir.join("src"), "main.kav")] {
        let out = kavach(&from, &["check", file]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{file}: {err}");
        assert!(err.contains("has 3 lines (limit 2)"), "{file}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What follows the file is the program's (spec 10.5). When the program
/// reads no arguments, one there is refused and nothing runs: a misspelt
/// `--native` isn't ignored without a word.
#[test]
fn an_argument_nobody_reads_is_refused() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-arguments-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("hi.kav"), "fn main() {\n    print(\"ran\")\n}\n").unwrap();
    let reads = "use std.cli\n\nfn main() {\n    print(cli.args())\n}\n";
    std::fs::write(dir.join("reads.kav"), reads).unwrap();
    let run = |args: &[&str]| {
        let out = kavach(&dir, args);
        let said = |b: &[u8]| String::from_utf8_lossy(b).to_string();
        (out.status.code(), said(&out.stdout), said(&out.stderr))
    };
    for args in [
        ["run", "hi.kav", "--natvie"].as_slice(),
        &["run", "hi.kav", "--native"],
        &["run", "--dry-run", "hi.kav", "--native"],
        &["run", "--hot", "hi.kav", "--native"],
    ] {
        let (code, out, err) = run(args);
        assert_eq!((code, out.as_str()), (Some(2), ""), "{args:?}: {err}");
        assert!(err.contains("`kavach run --native …`"), "{args:?}: {err}");
    }
    let (code, _, err) = run(&["run", "hi.kav", "notes.txt"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("the argument `notes.txt`"), "{err}");
    // After `--` they are the program's, whatever it does with them.
    assert_eq!(run(&["run", "hi.kav", "--", "--natvie"]).1, "ran\n");
    assert_eq!(run(&["run", "reads.kav", "--natvie"]).1, "[\"--natvie\"]\n");
    assert_eq!(run(&["run", "reads.kav", "--", "a"]).1, "[\"a\"]\n");
    // Commands spec 10.5 lists and that aren't built say so.
    let (code, _, err) = run(&["audit", "--panics"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(
        err.contains("`kavach audit --panics` is not built yet"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
