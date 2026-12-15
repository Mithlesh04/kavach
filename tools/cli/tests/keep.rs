// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Found cases (spec 11.4): where they are saved, and `kavach test
//! --keep`: a found case that now passes becomes an `example` on its
//! function and leaves the found file; one that still fails stays, and
//! the command ends with 1, as for a failing test (10.5).

use std::process::Command;

#[test]
fn passing_found_cases_become_examples() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-keep-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tests/found")).unwrap();
    // Found cases belong to a project (spec 11.4).
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"bank\"\n").unwrap();
    let file = dir.join("bank.kav");
    std::fs::write(
        &file,
        "type BankError = Insufficient(needed: Int)\n\n\
         fn half(n: Int) -> Int {\n    n / 2\n}\n\n\
         fn withdraw(balance: Int, amount: Int) -> Int ! BankError\n    ensure result >= 0\n{\n    \
         if amount > balance + 1 {\n        fail BankError.Insufficient(needed: amount - balance)\n    }\n    \
         balance - amount\n}\n",
    )
    .unwrap();
    let found = dir.join("tests/found/bank.kavf");
    std::fs::write(
        &found,
        "// Found by `kavach test`.\nhalf(4)\nwithdraw(0, 1)\nwithdraw(1, 5)\n",
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(["test", "bank.kav", "--keep"])
        .output()
        .unwrap();
    // `withdraw(0, 1)` still fails (below).
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let src = std::fs::read_to_string(&file).unwrap();
    assert!(
        src.contains("fn half(n: Int) -> Int\n    example half(4) == 2\n{"),
        "{src}"
    );
    assert!(
        src.contains("    example withdraw(1, 5) fails BankError.Insufficient(needed: 4)\n{"),
        "{src}"
    );
    // `withdraw(0, 1)` still breaks the `ensure`, so it stays found.
    let left = std::fs::read_to_string(&found).unwrap();
    assert!(
        left.contains("withdraw(0, 1)") && !left.contains("half(4)"),
        "{left}"
    );

    // Alone, with nothing to keep, it fails the command too; with no
    // case that fails, the command succeeds.
    let keep = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kavach"));
        command.args(["test", "bank.kav", "--keep"]);
        command.current_dir(&dir).output().unwrap().status.code()
    };
    assert_eq!(keep(), Some(1));
    std::fs::write(&found, "half(6)\n").unwrap();
    assert_eq!(keep(), Some(0));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Each module's found cases become examples in its own file (spec 11.4).
#[test]
fn a_modules_found_cases_become_examples_there() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-keep-module-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("tests/found")).unwrap();
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write("kavach.toml", "[package]\nname = \"shop\"\n");
    let main = "use cart\n\nfn main() {\n    print(cart.label(3), cart.twice(1))\n}\n";
    write("src/main.kav", main);
    write(
        "src/cart.kav",
        "pub fn label(count: Int) -> String {\n    if count == 0 { \"empty\" } else { `{count} items` }\n}\n\npub fn twice(n: Int) -> Int\n    ensure result > n\n{\n    n + n\n}\n",
    );
    write("tests/found/cart.kavf", "label(0)\ntwice(0)\n");
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(["test", "--keep"])
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    let cart = std::fs::read_to_string(dir.join("src/cart.kav")).unwrap();
    assert!(
        cart.starts_with(
            "pub fn label(count: Int) -> String\n    example label(0) == \"empty\"\n{\n"
        ),
        "{said}\n{cart}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("src/main.kav")).unwrap(),
        main
    );
    let left = std::fs::read_to_string(dir.join("tests/found/cart.kavf")).unwrap();
    assert!(left.ends_with("\ntwice(0)\n"), "{left}");
    assert!(said.contains("twice(0): it still fails"), "{said}");
    assert_eq!(out.status.code(), Some(1), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file in no project saves no found cases: `kavach test` shows each
/// one instead (spec 11.4), so a lone file or a conformance test leaves
/// nothing behind.
#[test]
fn a_lone_files_found_cases_are_shown_not_saved() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-lone-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tools")).unwrap();
    std::fs::write(
        dir.join("tools/fee.kav"),
        "fn fee(amount: Int) -> Int {\n    amount + 1\n}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(["test", "tools/fee.kav", "--seed", "7"])
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    let saved = dir.join("tools/tests").exists() || dir.join("tests").exists();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!out.status.success(), "{text}");
    assert!(!saved, "{text}");
    assert!(
        text.contains("  found case, not saved (no kavach.toml): fee(9223372036854775807)"),
        "{text}"
    );
}
