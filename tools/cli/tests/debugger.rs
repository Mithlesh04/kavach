// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A debugger stops a built program at a Kavach line and shows the call
//! stack by Kavach's functions and lines (spec 10.5): gdb, as the VS Code
//! extension's `kavach` debug type starts it on Linux, given a breakpoint
//! by the file's full path, as the editor gives it. A build for a
//! debugger (`--debug`, the one the editor makes) also shows the values of
//! variables, and runs as the optimized build does: numbers as numbers,
//! and text, lists, maps, records, unions and optionals as their text.

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

/// `total` is inlined into `main`; the stack shows both, each at its line.
const PROGRAM: &str = "fn total(prices: [Int]) -> Int {
    let sum = 0
    for p in prices {
        sum = sum + p
    }
    sum
}

fn main() {
    const prices = [3, 4, 5]
    const t = total(prices)
    print(t)
}
";

/// Builds `src` as `shop.kav` in a folder of its own, with `flags`
/// before the file: the source file and the program.
fn built(name: &str, src: &str, flags: &[&str]) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-debugger-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("shop.kav");
    std::fs::write(&source, src).unwrap();
    // The extension makes the folder before it builds.
    let exe = dir.join(".kavach/debug/shop");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .args(flags)
        .args(["shop.kav", "-o"])
        .arg(&exe)
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{said}");
    (source, exe)
}

/// gdb's output, stopped at `line` of `source`, after `then`.
fn gdb(source: &Path, line: u32, exe: &Path, then: &[&str]) -> String {
    let at = format!("break {}:{line}", source.display());
    let mut args = vec!["-batch", "-nx", "-ex", &at, "-ex", "run"];
    for c in then {
        args.extend(["-ex", c]);
    }
    let ran = Command::new("gdb").args(&args).arg(exe).output();
    String::from_utf8_lossy(&ran.expect("gdb").stdout).into_owned()
}

#[test]
fn gdb_stops_at_a_kavach_line_and_shows_the_stack() {
    let (source, exe) = built("stack", PROGRAM, &[]);
    let out = gdb(&source, 4, &exe, &["bt"]);
    // The breakpoint is hit, at the line asked for, in `total`.
    assert!(
        out.contains("Breakpoint 1, total () at shop.kav:4"),
        "{out}"
    );
    assert!(out.contains("4\t        sum = sum + p"), "{out}");
    // The stack: `total` called from `main`'s line 11.
    let frames: Vec<&str> = out.lines().filter(|l| l.starts_with('#')).collect();
    assert!(frames[0].contains("total () at shop.kav:4"), "{out}");
    assert!(frames[1].contains("main () at shop.kav:11"), "{out}");
}

/// Numbers, `Bool` and text, as variables and as parameters.
const VALUES: &str = "fn describe(name: String, price: Float) -> String {
    let count = 0
    for p in [3, 4, 5] {
        count += p
    }
    const paid = count > 10
    const total = price * 2.0
    const label = `{name}: {count}`
    print(label)
    label
}

fn main() {
    print(describe(\"Anna\", 1.25))
}
";

/// `--debug` shows each variable's value, and the program prints what
/// the optimized one prints.
#[test]
fn a_build_for_a_debugger_shows_values() {
    let (source, exe) = built("values", VALUES, &["--debug"]);
    let out = gdb(&source, 9, &exe, &["info locals", "info args"]);
    assert!(out.contains("describe (name=0x"), "{out}");
    for want in [
        "count = 12",
        "paid = true",
        "total = 2.5",
        "label = 0x",
        "\"Anna: 12\"",
        "price = 1.25",
        "\"Anna\"",
    ] {
        assert!(out.contains(want), "no {want} in\n{out}");
    }
    let (_, optimized) = built("optimized", VALUES, &[]);
    let run = |exe: &Path| Command::new(exe).output().unwrap().stdout;
    assert_eq!(run(&exe), run(&optimized));
    assert_eq!(run(&exe), b"Anna: 12\nAnna: 12\n");
}

/// The values that live in objects: each shows as its text.
const OBJECTS: &str = "type Item {
    name: String
    price: Float
}

type Shape = Circle(radius: Float) | Square(side: Float)

fn main() {
    let basket = [3, 4]
    basket.push(5)
    const prices = {\"soda\": 2, \"muffin\": 3}
    const item = Item(name: \"muffin\", price: 2.5)
    const shape = Shape.Circle(radius: 1.5)
    let found: Int? = none
    const near: Int? = 7
    const long = \"bonjour \".repeat(20)
    print(`{basket} {prices} {item.name} {shape} {found} {near} {long.len()}`)
    found = 8
    print(found)
    const points = [Point(x: 1, y: 2), Point(x: 3, y: 4)]
    for point in points {
        print(point.x)
    }
}

type Point {
    x: Int
    y: Int
}
";

/// `--debug` shows a list, a map, a record and a union by its case,
/// optionals as `none` or their value, and text past 127 bytes in full;
/// a variable given another value shows it, and so does a view.
#[test]
fn a_build_for_a_debugger_shows_objects_as_their_text() {
    let (source, exe) = built("objects", OBJECTS, &["--debug"]);
    let at = format!("break {}:19", source.display());
    let out = gdb(
        &source,
        17,
        &exe,
        &["info locals", &at, "continue", "print found"],
    );
    let long = "bonjour ".repeat(20);
    for want in [
        "basket = 0x",
        "\"[3, 4, 5]\"",
        "{\\\"soda\\\": 2, \\\"muffin\\\": 3}",
        "Item(name: \\\"muffin\\\", price: 2.5)",
        "Circle(radius: 1.5)",
        "\"none\"",
        "\"7\"",
        &format!("\"{long}\""),
        "\"8\"",
    ] {
        assert!(out.contains(want), "no {want} in\n{out}");
    }
    // A `for` variable over a list of numbers-only records is a view of
    // each item, not an object of its own.
    let out = gdb(&source, 22, &exe, &["info locals"]);
    assert!(out.contains("point = 0x"), "{out}");
    assert!(out.contains("\"Point(x: 1, y: 2)\""), "{out}");
}

/// A secret (spec 8.7): a `secret` parameter, a variable made from it, a
/// number among them, and a list `map` makes from `secret` fields.
const SECRETS: &str = "type Card {
    holder: String
    secret number: String
}

fn check(secret pin: String, tries: Int) -> Bool {
    const size = pin.len()
    const key = pin + \"-x\"
    print(tries)
    reveal(size > 3 and key.len() > 0)
}

fn main() {
    const cards = [Card(holder: \"Anna\", number: \"4242424242424242\")]
    const numbers = cards.map(c => c.number)
    print(reveal(numbers.len()))
    print(check(\"7391\", 2))
}
";

/// `--debug` shows each variable that holds a secret as `<secret>`,
/// whatever its type, and the secret itself nowhere.
#[test]
fn a_build_for_a_debugger_shows_no_secret() {
    let (source, exe) = built("secrets", SECRETS, &["--debug"]);
    let at = format!("break {}:9", source.display());
    let then = [
        "info locals",
        &at,
        "continue",
        "info locals",
        "info args",
        "bt",
    ];
    let out = gdb(&source, 16, &exe, &then);
    let shown = |name: &str| {
        let line = out.lines().find(|l| l.starts_with(&format!("{name} = ")));
        line.is_some_and(|l| l.ends_with("\"<secret>\""))
    };
    for name in ["numbers", "size", "key", "pin"] {
        assert!(shown(name), "{name} isn't <secret> in\n{out}");
    }
    assert!(out.contains("tries = 2"), "{out}");
    assert!(out.contains("number: <secret>"), "{out}");
    for secret in ["7391", "4242424242424242"] {
        assert!(!out.contains(secret), "{secret} in\n{out}");
    }
}
