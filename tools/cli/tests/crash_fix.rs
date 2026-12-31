// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix file:line --option N` (spec 11.10): one of the ways to fix
//! a crash, written into the file.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-crash-fix-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

/// `kavach <args>` run in `dir`: its exit code and all it printed.
fn kavach(dir: &std::path::Path, args: &[&str]) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    let text = String::from_utf8_lossy(&text).replace("\r\n", "\n");
    (out.status.code(), text)
}

const MAIN: &str = "\n\nfn main() {\n    print(1)\n}\n";

/// The function on lines 1 and on, the crash's place, the option, and the
/// function after it.
const FIXES: &[(&str, &str, &str, &str)] = &[
    (
        "fn average(items: [Int]) -> Int {\n    const total = 12\n    total / items.len()\n}",
        "3",
        "2",
        "fn average(items: [Int]) -> Int\n    require not items.is_empty()\n{\n    const total = 12\n    total / items.len()\n}",
    ),
    (
        "fn average(items: [Int]) -> Int {\n    const total = 12\n    total / items.len()\n}",
        "3",
        "3",
        "fn average(items: [Int]) -> Int {\n    const total = 12\n    if items.is_empty() {\n        return 0\n    }\n    total / items.len()\n}",
    ),
    (
        "fn half(n: Int) -> Int { 10 / n }",
        "1",
        "3",
        "fn half(n: Int) -> Int {\n    if n == 0 {\n        return 0\n    }\n    10 / n\n}",
    ),
    // After another `require`, and before an `ensure`.
    (
        "fn part(a: Int, n: Int) -> Int\n    require a >= 0\n    ensure result == result\n{\n    a / n\n}",
        "5",
        "2",
        "fn part(a: Int, n: Int) -> Int\n    require a >= 0\n    require n != 0\n    ensure result == result\n{\n    a / n\n}",
    ),
    (
        "fn part(n: Int) -> Int\n    ensure result == result\n{\n    1 / n\n}",
        "4",
        "2",
        "fn part(n: Int) -> Int\n    require n != 0\n    ensure result == result\n{\n    1 / n\n}",
    ),
    // Two crashes on the line: the one at this column.
    (
        "fn at(xs: [Int], i: Int) -> Int {\n    1 + xs[i]\n}",
        "2:9",
        "1",
        "fn at(xs: [Int], i: Int) -> Int {\n    1 + (xs.get(i) ?? 0)\n}",
    ),
    (
        "fn at(xs: [Int], i: Int) -> Int {\n    xs[i]\n}",
        "2",
        "2",
        "fn at(xs: [Int], i: Int) -> Int\n    require 0 <= i < xs.len()\n{\n    xs[i]\n}",
    ),
    (
        "fn size(name: String?) -> Int {\n    name.unwrap().len()\n}",
        "2",
        "1",
        "fn size(name: String?) -> Int {\n    (name ?? \"\").len()\n}",
    ),
    // A called function's `require`, with the call's arguments in it.
    (
        "fn part(a: Int, by: Int) -> Int\n    require by > 0\n{\n    a / by\n}\n\nfn all(xs: [Int]) -> Int {\n    part(1, by: xs.len())\n}",
        "8",
        "1",
        "fn part(a: Int, by: Int) -> Int\n    require by > 0\n{\n    a / by\n}\n\nfn all(xs: [Int]) -> Int\n    require xs.len() > 0\n{\n    part(1, by: xs.len())\n}",
    ),
    // `y` isn't there when the function starts, only before the statement.
    (
        "fn local(x: Int) -> Int? {\n    const y = x * 0\n    100 / y\n}",
        "3",
        "3",
        "fn local(x: Int) -> Int? {\n    const y = x * 0\n    if y == 0 {\n        return none\n    }\n    100 / y\n}",
    ),
];

#[test]
fn an_option_is_written_into_the_file() {
    let dir = folder("written");
    for (before, at, option, after) in FIXES {
        for newline in ["\n", "\r\n"] {
            let text = format!("{before}{MAIN}").replace('\n', newline);
            fs::write(dir.join("app.kav"), &text).unwrap();
            let place = format!("app.kav:{at}");
            let (code, said) = kavach(&dir, &["fix", &place, "--option", option]);
            assert_eq!(code, Some(0), "{before}\n{said}");
            assert!(said.ends_with("app.kav: 1 change\n"), "{said}");
            let now = fs::read_to_string(dir.join("app.kav")).unwrap();
            assert_eq!(now, format!("{after}{MAIN}").replace('\n', newline));
            if newline == "\n" {
                let (code, said) = kavach(&dir, &["fmt", "--check", "app.kav"]);
                assert_eq!(code, Some(0), "{now}\n{said}");
            }
            // That place crashes no more.
            let (_, report) = kavach(&dir, &["fix", &place]);
            assert!(!report.contains("division by zero"), "{report}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `kavach test` names the command, for a module of a project too, and an
/// option Kavach can't write changes nothing.
#[test]
fn a_test_report_says_how_to_apply_one() {
    let dir = folder("project");
    fs::write(dir.join("kavach.toml"), "[package]\nname = \"stats\"\n").unwrap();
    let module = "pub fn average(items: [Int]) -> Int {\n    12 / items.len()\n}\n\npub fn odd(xs: [Int]) -> [Int] {\n    xs.map(x => 100 % x)\n}\n";
    fs::write(dir.join("src/stats.kav"), module).unwrap();
    let main = "use stats.{average, odd}\n\nfn main() {\n    print(average([1]))\n    print(odd([1]))\n}\n";
    fs::write(dir.join("src/main.kav"), main).unwrap();
    let (code, report) = kavach(&dir, &["test"]);
    assert_eq!(code, Some(1), "{report}");
    let line = report.lines().find(|l| l.contains("Apply one:")).unwrap();
    assert!(
        line.ends_with("stats.kav:2 --option 2   (2 or 3; the others are yours to write)"),
        "{line}"
    );
    // The crash in the lambda has no option Kavach can write.
    assert_eq!(report.matches("Apply one:").count(), 1, "{report}");
    let at = "src/stats.kav:2";
    let (code, shown) = kavach(&dir, &["fix", at]);
    assert_eq!(code, Some(0), "{shown}");
    assert!(shown.contains("✗ crashes for items = []"), "{shown}");
    let (code, said) = kavach(&dir, &["fix", at, "--option", "1"]);
    assert_eq!(code, Some(1));
    assert!(said.contains("option 1 is yours to write"), "{said}");
    let (code, said) = kavach(&dir, &["fix", at, "--option", "9"]);
    assert_eq!(code, Some(1));
    assert!(
        said.contains("there is no option 9: they are 1 to 3"),
        "{said}"
    );
    let (code, said) = kavach(&dir, &["fix", "src/stats.kav:1"]);
    assert_eq!(code, Some(1));
    assert!(said.contains("no crash at src/stats.kav:1"), "{said}");
    assert_eq!(
        fs::read_to_string(dir.join("src/stats.kav")).unwrap(),
        module
    );
    let (code, said) = kavach(&dir, &["fix", at, "--option", "2"]);
    assert_eq!(code, Some(0), "{said}");
    let now = fs::read_to_string(dir.join("src/stats.kav")).unwrap();
    assert!(now.contains("    require not items.is_empty()\n"), "{now}");
    let _ = fs::remove_dir_all(&dir);
}
