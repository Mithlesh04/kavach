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
        "✓ test \"the disk is faked\"",
        "5 passed, 2 failed",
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

/// A native test given `with Env = fake` reads the fake environment, the
/// same values the interpreter gives, and never the real one; a test
/// that would read the real one isn't run.
#[test]
fn native_tests_get_the_env_fake() {
    let program = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int {
    unsafe { llabs(n) }
}

fn shown(name: String) -> String uses Env {
    const value = reveal(env(name) catch _ => return `{name} is not set`)
    `{name} = \"{value}\"`
}

test \"native code fakes the environment\" uses Env with Env = fake {
    assert magnitude(-1) == 1
    for name in [\"APP_NAME\", \"APP_MODE\", \"APP_ZONE\", \"KAVACH_FAKE_PROBE\"] {
        print(shown(name))
    }
}

test \"the interpreter fakes it the same\" uses Env with Env = fake {
    for name in [\"APP_NAME\", \"APP_MODE\", \"APP_ZONE\", \"KAVACH_FAKE_PROBE\"] {
        print(shown(name))
    }
}

test \"the real environment\" uses Env {
    assert magnitude(-1) == 1
    print(shown(\"KAVACH_FAKE_PROBE\"))
}
";
    let dir = project("envfake", &[("main.kav", program)]);
    // A variable of our own, set for real: the fake must not read it.
    let (out, code) = test(&dir, &[("KAVACH_FAKE_PROBE", "kavach-real-probe")]);
    assert!(!out.contains("kavach-real-probe"), "{out}");
    let names = ["APP_NAME", "APP_MODE", "APP_ZONE", "KAVACH_FAKE_PROBE"];
    let printed: Vec<&str> = (out.lines())
        .filter(|l| names.iter().any(|n| l.starts_with(&format!("{n} "))))
        .collect();
    // Each name once in each engine, with the same value.
    assert_eq!(printed.len(), 8, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    // Seed 1 gives both kinds: a set name and one not set.
    assert!(out.contains("APP_NAME = \"shop\""), "{out}");
    assert!(out.contains("APP_ZONE is not set"), "{out}");
    assert!(
        out.lines()
            .any(|l| l == "✓ test \"native code fakes the environment\""),
        "{out}"
    );
    let real = "  not run: test \"the real environment\": uses the real Env, which a native test may not reach: give it `with Env = fake`";
    assert!(out.lines().any(|l| l == real), "{out}");
    assert!(out.contains("2 passed, 0 failed, 1 not run"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A native test given `with Clock = fake`, and an example, read the fake
/// clock: the times the interpreter gives, sleeping waits for nothing,
/// and the real clock is never read; a test that would read it isn't run.
#[test]
fn native_tests_get_the_clock_fake() {
    let story = "    print(`start {time.now_ms()}`)
    time.sleep_ms(3_600_000)
    print(`an hour on {time.now_ms()} {time.monotonic_ms()} {time.monotonic_ns()}`)
    time.sleep_ns(1)
    for tick in time.every_ms(250) {
        if tick == 3 {
            break
        }
    }
    print(`rounds on {time.monotonic_ms()}`)
}
";
    let program = format!(
        "use std.time

extern c \"c\" {{
    fn llabs(n: Int) -> Int
}}

fn magnitude(n: Int) -> Int {{
    unsafe {{ llabs(n) }}
}}

fn stamp() -> Int
    example stamp() == 1767225600000
{{
    magnitude(time.now_ms())
}}

test \"native code fakes the clock\" with Clock = fake {{
    assert magnitude(-1) == 1
{story}
test \"the interpreter fakes it the same\" with Clock = fake {{
{story}
test \"the real clock\" {{
    assert magnitude(-1) == 1
    print(`real {{time.now_ms()}}`)
}}
"
    );
    let dir = project("clockfake", &[("main.kav", &program)]);
    // A real hour's sleep would be stopped at the limit, and fail.
    let (out, code) = test(&dir, &[]);
    let marks = ["start ", "an hour on ", "rounds on ", "real "];
    let printed: Vec<&str> = (out.lines())
        .filter(|l| marks.iter().any(|m| l.starts_with(m)))
        .collect();
    // Each line once in each engine, the same.
    assert_eq!(printed.len(), 6, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    assert!(out.contains("start 1767225600000\n"), "{out}");
    let hour = "an hour on 1767229200000 3600000 3600000000000\n";
    assert!(out.contains(hour), "{out}");
    // A nanosecond's sleep is a whole millisecond, then four rounds.
    assert!(out.contains("rounds on 3601001\n"), "{out}");
    for passed in [
        "✓ stamp: example stamp() == 1767225600000",
        "✓ test \"native code fakes the clock\"",
    ] {
        assert!(out.lines().any(|l| l == passed), "{out}");
    }
    let real = "  not run: test \"the real clock\": uses the real Clock, which a native test may not reach: give it `with Clock = fake`";
    assert!(out.lines().any(|l| l == real), "{out}");
    assert!(out.contains("3 passed, 0 failed, 1 not run"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A native test draws its random numbers from its seed, as the
/// interpreter does, and each task it spawns from a generator of its
/// own: the same test gives the same numbers in both engines, and never
/// the system's.
#[test]
fn native_tests_get_the_random_fake() {
    let program = |reach_c: &str| {
        format!(
            "use std.random

extern c \"c\" {{
    fn llabs(n: Int) -> Int
}}

fn magnitude(n: Int) -> Int {{
    unsafe {{ llabs(n) }}
}}

test \"dice\" {{
{reach_c}    print(`dice {{random.int(1, 7)}} {{random.int(-1_000_000, 1_000_000)}} {{random.float()}} {{random.bool()}}`)
    const a = spawn {{ random.int(0, 1_000_000) }}
    const b = spawn {{ random.int(0, 1_000_000) }}
    const x = try a.wait()
    const y = try b.wait()
    print(`dice tasks {{x}} {{y}} then {{random.int(0, 1_000_000)}}`)
}}
"
        )
    };
    let seeded = |name: &str, reach_c: &str| {
        let dir = project(name, &[("main.kav", &program(reach_c))]);
        let file = dir.join("src/main.kav");
        let out = kavach()
            .args(["test", &file.to_string_lossy(), "--seed", "4211"])
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let out = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let dice: Vec<String> = (out.lines())
            .filter(|l| l.starts_with("dice "))
            .map(String::from)
            .collect();
        (dice, out)
    };
    let (native, out) = seeded("randomnative", "    assert magnitude(-1) == 1\n");
    assert_eq!(native.len(), 2, "{out}");
    assert!(out.lines().any(|l| l == "✓ test \"dice\""), "{out}");
    assert!(out.contains("1 passed, 0 failed\n"), "{out}");
    let (interpreted, out) = seeded("randominterp", "");
    assert_eq!(native, interpreted, "{out}");
}

/// A native test given `with Fs = fake` works on the interpreter's disk in
/// memory: every kind of file call gives what the interpreter gives, and
/// no real file is made; a test that would reach the real disk isn't run.
#[test]
fn native_tests_get_the_fs_fake() {
    let program = "use std.app
use std.fs

extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int {
    unsafe { llabs(n) }
}

fn tour() ! FsError uses Fs {
    print(`files there {fs.exists(\"logs\")}`)
    try fs.create_dir(\"logs/old\")
    try fs.write_text(\"logs/a.txt\", `one\ntwo`)
    try fs.append_text(\"logs/a.txt\", `\nthree`)
    try fs.write_bytes(\"logs/b.bin\", Bytes([1, 2, 3, 4, 5]))
    const text = try fs.read_text(\"logs/a.txt\")
    const part = try fs.map(\"logs/a.txt\", at: 4, len: 3)
    print(`files read {text.len()} {(try fs.read_bytes(\"logs/b.bin\")).len()} {part.text()}`)
    for line in try fs.lines(\"logs/a.txt\") {
        print(`files line {line}`)
    }
    for piece in try fs.chunks(\"logs/b.bin\", 3) {
        print(`files piece {piece.len()}`)
    }
    try fs.copy(\"logs/a.txt\", \"logs/c.txt\")
    try fs.rename(\"logs/c.txt\", \"logs/d.txt\")
    try fs.copy_all(\"logs/old\", \"logs/new\")
    const w = try fs.create_writer(\"logs/e.txt\")
    try w.write_text(\"written\")
    print(`files finished {try w.finish()}`)
    const r = try fs.open(\"logs/e.txt\")
    print(`files read_at {(try r.read_at(2, 3)).text()} of {try r.size()}`)
    print(`files size {(try fs.info(\"logs/d.txt\")).size}`)
    try fs.set_read_only(\"logs/d.txt\", true)
    try fs.remove_all(\"logs/new\")
    try fs.remove(\"logs/b.bin\")
    print(`files list {try fs.list(\"logs\")}`)
    print(`files watched {(try fs.watch(\"logs\")).poll().len()}`)
    const folder = app.data_dir(\"Shop\") catch _ => \"none\"
    print(`files app {folder}`)
    const missing = fs.read_text(\"nowhere.txt\") catch e => `{e}`
    print(`files missing {missing}`)
}

test \"native code fakes the disk\" uses Fs with Fs = fake {
    assert magnitude(-1) == 1
    try tour()
}

test \"the interpreter fakes it the same\" uses Fs with Fs = fake {
    try tour()
}

test \"the real disk\" uses Fs {
    assert magnitude(-1) == 1
    try fs.write_text(\"real.txt\", \"x\")
}
";
    let dir = project("fsfake", &[("main.kav", program)]);
    // Run in the project's folder, so a real write would show there.
    let out = kavach()
        .arg("test")
        .arg(dir.join("src/main.kav"))
        .current_dir(&dir)
        .output()
        .unwrap();
    let code = out.status.code();
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let printed: Vec<&str> = out.lines().filter(|l| l.starts_with("files ")).collect();
    // Each line once in each engine, the same.
    assert_eq!(printed.len(), 28, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    for line in [
        "files there false",
        "files read 13 5 two",
        "files line three",
        "files piece 2",
        "files finished 7",
        "files read_at itt of 7",
        "files size 13",
        "files list [\"a.txt\", \"d.txt\", \"e.txt\", \"old\"]",
        "files watched 0",
        "files app /fake/data/Shop",
        "files missing NotFound(path: \"nowhere.txt\")",
    ] {
        assert!(printed.contains(&line), "no {line:?} in:\n{out}");
    }
    assert!(
        out.lines().any(|l| l == "✓ test \"native code fakes the disk\""),
        "{out}"
    );
    let real = "  not run: test \"the real disk\": uses the real Fs, which a native test may not reach: give it `with Fs = fake`";
    assert!(out.lines().any(|l| l == real), "{out}");
    assert!(out.contains("2 passed, 0 failed, 1 not run"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    assert!(!dir.join("logs").exists() && !dir.join("real.txt").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
