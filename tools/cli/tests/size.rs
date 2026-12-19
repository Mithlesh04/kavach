// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program pays only for what it uses (decision 0024): "hello world"
//! links none of the runtime's features (TLS, regular expressions, JSON,
//! tasks, agents), so it stays small.

use std::ffi::OsStr;
use std::process::Command;

/// The most "hello world" may weigh in this test build. The runtime the
/// tests link is built for development (with debug checks), so this is
/// more than the 300 KB the decision sets for release builds (285 KB on
/// Windows, 2026-11-01); it still fails when a feature creeps back in:
/// TLS alone adds 150 KB, regular expressions 1 MB. Every program now
/// catches Ctrl+C and `SIGTERM` (decision 0063): 16 KB on Linux. A
/// function type's error in the runtime's `Shape` (decision 0085) added
/// 4.5 KB of code, which page alignment made 12 KB: 725 KB on Linux.
/// Each task's scope stack holding spans and seeds as well as folders
/// (spec 4.8, decision 0107) added 1.5 KB of task code on Linux: 737 KB.
/// The spans' and seeds' own code is apart (`kv_rt_scopes`).
/// Collections with a limit (spec 2.2), checked on every push and insert,
/// and the table of functions a crash report names (spec 14.30) took it
/// to 749 KB on Linux (2026-11-16); the stack walker itself is linked only
/// by a program that turns crash reports on. Text inside collections
/// printed as written, escaping only control and invisible characters
/// (spec 1.11), replaced Rust's own quoting: 761 KB on Linux (2026-11-17).
/// Union variants carrying a number or text (spec 2.6), which every
/// program's shape table now holds and the runtime reads at start: 778 KB
/// on Linux (2026-11-21), the numbers read digit by digit, not through
/// Rust's 128-bit parsing. Numbers with bits or a range (spec 2.1),
/// whose shapes the same table holds: 782 KB on Linux (2026-11-22); their
/// checks have an entry of their own (`kv_rt_whole`), so only the
/// shape reading is in every program. Packed lists kept at their exact
/// capacity, with a debug check on every push in this development build
/// (the `unsafe` audit's first finding): 786 KB on Linux (2026-11-26).
/// A panic, `cli.exit` or a stop that flushes C's output too and ends the
/// process without running destructors (`rt_end::end_now`): 790 KB on
/// Linux (2026-11-27). Inline unions (spec 2.6), whose members every
/// program prints, compares and names in its shape table, and the
/// runtime's safety fixes on the paths every program takes at start and
/// exit (unread task errors shown plainly, copies made for other cores):
/// 806 KB on Linux (2026-11-29). A panic in the standard library
/// showing the library's own line under the caller's (spec 5.6), among
/// the round's other changes to the paths every program takes: 814 KB on
/// Linux (2026-11-30). Reading a native test's scripted approvals at the
/// start of every program (spec 11.8) took it to 822 KB; only a test
/// given approvals reads them now, and our crates are built with
/// `opt-level = 1` in development: 730 KB on Linux (2026-12-11). Code
/// that prints values links only with a `main` that can fail, a task or a
/// print of one: 566 KB on Linux (2026-12-16), not measured on Windows.
const BUDGET: u64 = if cfg!(windows) { 816 } else { 600 } * 1024;

/// What a list `push` that may grow its list adds to "hello world": the
/// list's own ops (`kv_rt_lists`), not every op of the runtime's core.
/// Before the core was split by family (lists, maps, text, numbers), one
/// `push` linked all of it: about 800 KB more in a release build. In this
/// test build the list's ops add 179 KB on Windows (2026-12-02). Since
/// "hello world" no longer links the code that prints values, a list
/// brings it: 313 KB on Windows, where the whole program went from 688 KB
/// to 546 KB in a release build (2026-12-16). A list can panic, which
/// brings the code that lists the calls that led there (spec 5.6): 312 KB
/// on Linux (2026-12-18), 343 KB on Windows, where the whole program went
/// from 546 KB to 571 KB in a release build (2026-12-19).
const PUSH_EXTRA: u64 = if cfg!(windows) { 360 } else { 330 } * 1024;

const HELLO: &str = "print(\"hi\")\n";

/// The most "hello world" may weigh as users build it, with a packaged
/// Kavach, in bytes. The decision sets 300 KB; what the rest is made of
/// is in `docs/architecture/optimizer-review.md`, "What hello world is
/// made of". On Linux it is 534,496 (2026-12-16). On Windows this is what
/// it was before that work: to be lowered once the new size is measured.
const RELEASE_BUDGET: u64 = if cfg!(windows) { 555_000 } else { 545_000 };

/// Builds `source` with `kavach build`, runs it, and gives its size, its
/// bytes and what it printed.
fn build_and_run(name: &str, source: &str) -> (u64, Vec<u8>, String) {
    build_and_run_with(env!("CARGO_BIN_EXE_kavach").as_ref(), name, source)
}

/// `build_and_run` with the compiler `kavach`.
fn build_and_run_with(kavach: &OsStr, name: &str, source: &str) -> (u64, Vec<u8>, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-size-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.kav"));
    std::fs::write(&file, source).unwrap();
    let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let built = Command::new(kavach)
        .arg("build")
        .arg(&file)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let size = std::fs::metadata(&exe).unwrap().len();
    let bytes = std::fs::read(&exe).unwrap();
    let ran = Command::new(&exe).output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    (
        size,
        bytes,
        String::from_utf8_lossy(&ran.stdout).into_owned(),
    )
}

#[test]
fn hello_world_stays_small() {
    let (size, bytes, out) = build_and_run("hello", HELLO);
    assert_eq!(out, "hi\n");
    assert!(
        size <= BUDGET,
        "hello world is {} KB, over the budget of {} KB",
        size / 1024,
        BUDGET / 1024
    );
    // It stands alone: no Visual C++ runtime to install first, which a
    // fresh Windows may lack (the Universal CRT comes with Windows 10).
    let named = |dll: &[u8]| {
        bytes
            .windows(dll.len())
            .any(|w| w.eq_ignore_ascii_case(dll))
    };
    assert!(
        !named(b"vcruntime140.dll"),
        "hello world needs VCRUNTIME140.dll"
    );
}

/// The same with the Kavach a user installs: `KAVACH_PACKAGED` names its
/// `kavach`. `scripts/package-kavach.sh` and `.ps1` run this on what they
/// made, as a release build takes minutes.
#[test]
#[ignore = "needs a packaged Kavach: scripts/package-kavach runs it"]
fn a_released_hello_world_stays_small() {
    let kavach = std::env::var_os("KAVACH_PACKAGED").expect("KAVACH_PACKAGED names a kavach");
    let (size, _, out) = build_and_run_with(&kavach, "hello-released", HELLO);
    assert_eq!(out, "hi\n");
    println!("a released hello world is {size} bytes");
    assert!(
        size <= RELEASE_BUDGET,
        "a released hello world is {size} bytes, over the limit of {RELEASE_BUDGET}"
    );
}

#[test]
fn a_list_push_adds_only_the_list_code() {
    let (hello, _, _) = build_and_run("hello-for-push", HELLO);
    let source = "fn main() {
    let xs: [Int] = []
    for i in 0..1000 {
        xs.push(i % 13)
    }
    let s = 0
    for x in xs {
        s += x
    }
    print(s)
}
";
    let (size, _, out) = build_and_run("push", source);
    assert_eq!(out, "5994\n");
    assert!(
        size <= hello + PUSH_EXTRA,
        "a program that pushes is {} KB, more than hello world's {} KB and {} KB of list code",
        size / 1024,
        hello / 1024,
        PUSH_EXTRA / 1024
    );
}
