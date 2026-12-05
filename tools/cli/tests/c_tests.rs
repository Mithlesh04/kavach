// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` on code that calls C (spec 11.2): the examples and
//! `test` blocks that reach C run in native code, each in a process of
//! its own, and their results join the report; one that needs a fake
//! native code lacks, or a machine that can't build native code, lists
//! them as not run.

use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = "use std.fs

extern c \"c\" {
    fn llabs(n: Int) -> Int
}

type Problem = TooBig

fn magnitude(n: Int) -> Int
    example magnitude(-42) == 42
    example magnitude(-1) == 2
{
    unsafe { llabs(n) }
}

fn small(n: Int) -> Int ! Problem
    example small(-500) fails Problem.TooBig
{
    const m = unsafe { llabs(n) }
    if m > 100 {
        fail Problem.TooBig
    }
    m
}

fn twice(n: Int) -> Int
    require n < 1000
    require n > -1000
    example twice(2) == 4
{
    n * 2
}

test \"C agrees with Kavach\" {
    print(\"measuring\")
    assert magnitude(-7) == 7
}

test \"a panic stops only its own test\" {
    const one = magnitude(-1)
    assert 10 / (one - 1) == 1
}

test \"the disk is faked\" uses Fs with Fs = fake {
    try fs.write_text(\"n.txt\", `{magnitude(-1)}`)
}
";

fn kavach() -> Command {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
}

/// A project in a folder of its own, with `files` in `src/`.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-ctests-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = format!("[package]\nname = \"{name}\"\nunsafe = true\n");
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join("src").join(file), text).unwrap();
    }
    dir
}

/// `kavach test` on the project in `dir`: its report and exit code.
fn test(dir: &Path, env: &[(&str, &str)]) -> (String, Option<i32>) {
    let mut cmd = kavach();
    cmd.arg("test").arg(dir.join("src/main.kav"));
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let report = String::from_utf8_lossy(&out.stdout).into_owned();
    let said = String::from_utf8_lossy(&out.stderr);
    (format!("{report}{said}"), out.status.code())
}

#[test]
fn tests_that_reach_c_run_in_native_code() {
    let dir = project("native", &[("main.kav", PROGRAM)]);
    let (out, code) = test(&dir, &[]);
    let lines = [
        "✓ magnitude: example magnitude(-42) == 42",
        "✗ magnitude: example magnitude(-1) == 2",
        "✓ small: example small(-500) fails Problem.TooBig",
        "✓ twice: example twice(2) == 4",
        "measuring",
        "✓ test \"C agrees with Kavach\"",
        "✗ test \"a panic stops only its own test\"",
        "  not run: test \"the disk is faked\": needs the Fs fake, which native code doesn't have yet",
        "4 passed, 2 failed, 1 not run",
    ];
    let got: Vec<&str> = out.lines().collect();
    let mut at = 0;
    for line in lines {
        let found = got[at..].iter().position(|l| *l == line);
        assert!(found.is_some(), "no line {line:?} in order in:\n{out}");
        at += found.unwrap_or(0) + 1;
    }
    assert!(out.contains("    panic: division by zero"), "{out}");
    assert_eq!(code, Some(1), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A C wrapper in a module of its own: its examples run in native code
/// in that module, seeing its private names.
#[test]
fn a_modules_c_examples_run_in_native_code() {
    let wrapper = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn private_abs(n: Int) -> Int {
    unsafe { llabs(n) }
}

pub fn distance(a: Int, b: Int) -> Int
    require a > -1000 and a < 1000
    require b > -1000 and b < 1000
    example distance(3, 10) == private_abs(-7)
{
    private_abs(a - b)
}
";
    let main = "use geometry\n\nfn main() {\n    print(geometry.distance(1, 4))\n}\n";
    let dir = project("modules", &[("main.kav", main), ("geometry.kav", wrapper)]);
    let (out, code) = test(&dir, &[]);
    assert!(
        out.lines()
            .any(|l| l == "✓ distance: example distance(3, 10) == private_abs(-7)"),
        "{out}"
    );
    assert!(out.contains("1 passed, 0 failed\n"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// With no linker (no C compiler on Linux and macOS, `CC`), the tests
/// that reach C are listed as not run, with why, and fail nothing.
#[test]
fn without_a_linker_tests_that_reach_c_are_not_run() {
    let program = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int
    example magnitude(-42) == 42
{
    unsafe { llabs(n) }
}

test \"C agrees\" {
    assert magnitude(-7) == 7
}
";
    let dir = project("nolinker", &[("main.kav", program)]);
    // Windows finds its linker in the registry, not through `CC`: there
    // a missing runtime library stops the build the same way.
    let missing = dir.join("no-such-runtime.lib");
    let missing = missing.to_string_lossy();
    let env: &[(&str, &str)] = if cfg!(windows) {
        &[("KAVACH_RUNTIME_LIB", &missing)]
    } else {
        &[("CC", "kavach-no-such-compiler")]
    };
    let (out, code) = test(&dir, env);
    let why = "reaches C or raw memory, and native code can't be built here: ";
    let example = format!("  not run: magnitude: example magnitude(-42) == 42: {why}");
    assert!(out.lines().any(|l| l.starts_with(&example)), "{out}");
    let block = format!("  not run: test \"C agrees\": {why}");
    assert!(out.lines().any(|l| l.starts_with(&block)), "{out}");
    if !cfg!(windows) {
        assert!(out.contains("kavach-no-such-compiler"), "{out}");
    }
    assert!(out.contains("0 passed, 0 failed, 2 not run"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
