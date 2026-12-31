// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit --panics` (spec 11.10): each place that can panic, with
//! what generated calls and contracts show of it.

use std::fs;
use std::process::Command;

/// What `kavach audit --panics <flags> app.kav` prints for `src`, and its
/// exit code.
fn audit(name: &str, src: &str, flags: &[&str]) -> (Option<i32>, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-panics-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("app.kav"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(["audit", "--panics"])
        .args(flags)
        .arg("app.kav")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    (out.status.code(), text)
}

/// The line about `code`, without its place.
fn about<'a>(report: &'a str, code: &str) -> &'a str {
    let found = report.lines().find_map(|l| {
        let rest = l.split_once("   ")?.1.trim_start();
        rest.strip_prefix(code)?.strip_prefix("  ").map(str::trim)
    });
    found.unwrap_or_else(|| panic!("no line about {code}:\n{report}"))
}

const APP: &str = r#"type Account {
    balance: Int

    fn part(self, n: Int) -> Int
        require n > 0
    {
        self.balance / n
    }

    fn all(self) -> Int {
        self.part(self.balance)
    }
}

fn average(items: [Int]) -> Int {
    const total = 12
    total / items.len()
}

fn first(orders: [Int]) -> Int
    require not orders.is_empty()
{
    orders[0]
}

fn earliest(orders: [Int]) -> Int {
    first(orders)
}

fn guarded(xs: [Int]) -> Int {
    if xs.is_empty() {
        return 0
    }
    xs[0]
}

/// The first crash hides no later one.
fn both(name: String?, by: Int) -> Int {
    if by == 0 {
        return 7 % by
    }
    name.unwrap().len()
}

fn change(rows: [[Int]]) -> [[Int]] {
    let out = rows
    out[1][0] = 5
    out
}

fn share(by: Int) -> Int {
    let t = 100
    t /= by
    t
}

fn down(n: Int) -> Int
    require n >= 0
{
    if n == 1 {
        return down(n - 4)
    }
    n
}

fn grow(n: Int) -> Int {
    n + 1
}

fn safe(d: {String: Int}, x: Float, n: Int) -> Int {
    const names = ["a", "b"][0:1]
    if x / 0.5 > 1.0 {
        return names.len()
    }
    (d["a"] ?? 0) % 7 + n / 2 * 0
}

agent Shop {
    can Console

    on order(items: [Int]) -> Int {
        print(items[0])
        1
    }

    on sum(n: Int) -> Int {
        const xs = [1, 2, 3]
        xs[1] + n % 5
    }
}

test "not listed" {
    assert [1][0] == 1
}

fn main() {
    const xs = [1, 2]
    print(xs[xs.len() - 1])
}
"#;

#[test]
fn each_place_says_what_the_calls_show_of_it() {
    let (code, report) = audit("each", APP, &[]);
    assert_eq!(code, Some(1), "{report}");
    let place = "app.kav:17   ";
    assert!(report.contains(place), "{report}");
    for (at, what) in [
        ("self.balance / n", "✓ safe: require n > 0"),
        (
            "self.part(self.balance)",
            "✗ crashes for Account.all(Account(balance: 0))",
        ),
        ("total / items.len()", "✗ crashes for items = []"),
        ("orders[0]", "✓ safe: require not orders.is_empty()"),
        ("first(orders)", "✗ crashes for orders = []"),
        ("7 % by", "✗ crashes for name = none, by = 0"),
        ("name.unwrap()", "✗ crashes for name = none, by = "),
        ("out[1][0] = 5", "✗ crashes for rows = []"),
        ("t /= by", "✗ crashes for by = 0"),
        ("down(n - 4)", "✗ crashes for n = 1"),
        (
            "n + 1",
            "✗ crashes for n = 9223372036854775807: integer overflow",
        ),
        ("items[0]", "✗ crashes for order([])"),
        ("xs[1]", "✓ no crash in the agents' scenarios"),
        ("xs[xs.len() - 1]", "? never reached by generated tests"),
    ] {
        let found = about(&report, at);
        assert!(found.starts_with(what), "{at}: {found}\n{report}");
    }
    let guarded = about(&report, "xs[0]");
    assert!(guarded.starts_with("✓ no crash in "), "{report}");
    assert!(guarded.ends_with(" generated calls"), "{report}");
    // `test` blocks, slices, dicts, floats and `n / 2` are not places.
    assert!(
        report.ends_with(
            "15 places can panic   10 ✗   4 ✓   1 ?\nhow to fix one: kavach fix app.kav:11\n"
        ),
        "{report}"
    );
}

#[test]
fn a_program_with_no_crash_ends_with_0() {
    let greet = "fn main() {\n    print(\"hi\")\n}\n";
    let (code, report) = audit("none", greet, &[]);
    assert_eq!(code, Some(0));
    assert!(report.starts_with("no place can panic"), "{report}");
    let half = "fn first(xs: [Int]) -> Int\n    require xs.len() > 0\n{\n    xs[0]\n}\n\nfn main() {\n    print(first([1]))\n}\n";
    let (code, report) = audit("json", half, &["--format", "json"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        report,
        "{\"list\":\"safe\",\"file\":\"app.kav\",\"line\":4,\"what\":\"xs[0]: safe: require xs.len() > 0\"}\n{\"list\":\"never reached\",\"file\":\"app.kav\",\"line\":8,\"what\":\"first([1]): never reached by generated tests\"}\n"
    );
}
