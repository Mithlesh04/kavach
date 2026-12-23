// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A debugger stops a built program at a Kavach line and shows the call
//! stack by Kavach's functions and lines (spec 10.5): gdb, as the VS Code
//! extension's `kavach` debug type starts it on Linux, given a breakpoint
//! by the file's full path, as the editor gives it. Values aren't shown
//! yet: the symbol file holds line tables only.

#![cfg(target_os = "linux")]

use std::path::Path;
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

#[test]
fn gdb_stops_at_a_kavach_line_and_shows_the_stack() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-debugger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("shop.kav");
    std::fs::write(&source, PROGRAM).unwrap();
    // The extension makes the folder before it builds.
    let exe = dir.join(".kavach/debug/shop");
    std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "shop.kav", "-o"])
        .arg(&exe)
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success(), "{said}");
    let at = format!("break {}:4", source.display());
    let ran = Command::new("gdb")
        .args(["-batch", "-nx", "-ex", &at, "-ex", "run", "-ex", "bt"])
        .arg(&exe)
        .output()
        .expect("gdb");
    let out = String::from_utf8_lossy(&ran.stdout);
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
    let _ = std::fs::remove_dir_all(&dir);
}
