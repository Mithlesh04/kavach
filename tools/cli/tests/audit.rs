// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit` (spec 10.5) lists unsafe code, revealed secrets, calls
//! of `audited fn`s (10.15) and capability use.

use std::fs;
use std::process::Command;

#[test]
fn audit_lists_unsafe_reveal_and_capability_use() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"audit-demo\"\nunsafe = true\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        r#"extern c "m" {
    fn sqrt(x: Float) -> Float
}

fn risky(x: Float) -> Float {
    unsafe {
        sqrt(x)
    }
}

fn charge(secret card: String) {
    const shown = reveal(card)
    print(shown.len())
}

type Query {
    text: String
}

literal sql: Query check check_sql

fn check_sql(text: String) -> [LiteralProblem] {
    []
}

/// SQL known only when the program runs (spec 10.15).
audited fn dynamic(text: String) -> Query {
    Query(text: text)
}

fn main() {
    print(risky(2.0))
    charge("4111")
    print(sql"select 1".text)
    print(dynamic("select 2").text)
}
"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .arg("src/main.kav")
        .current_dir(&dir)
        .output()
        .unwrap();
    // Without a file, inside the project: the same places, relative to
    // where `kavach` runs, so the list is the same on every machine.
    let whole = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let listed = String::from_utf8_lossy(&whole.stdout);
    assert!(listed.contains("  src/main.kav:"), "{listed}");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    for needle in [
        "unsafe code:",
        "extern c \"m\" fn sqrt",
        "unsafe block",
        "revealed secrets:",
        "reveal(…)",
        "capability use:",
        "fn charge: Console",
        "audited calls:",
        "dynamic(…)",
        // `Console` when `kavach.toml` leaves the defaults out.
        "default capabilities:\n  audit-demo: Console (used by charge, main)\n",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
    }
}

/// Only the program's own functions are listed: a program that only
/// reads lists no `fs.write` of the standard library. With
/// `--fail-on-unsafe`, unsafe code fails the audit (exit 1).
#[test]
fn audit_lists_what_the_program_has_and_can_fail_on_unsafe() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-reach-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("reads.kav"),
        "use std.fs\n\nfn main() ! Error {\n    print(try fs.read_text(\"notes.txt\"))\n}\n",
    )
    .unwrap();
    // `unsafe` needs a package that allows it (spec 6.4).
    fs::create_dir_all(dir.join("risky/src")).unwrap();
    fs::write(
        dir.join("risky/kavach.toml"),
        "[package]\nname = \"risky\"\nunsafe = true\n",
    )
    .unwrap();
    fs::write(
        dir.join("risky/src/main.kav"),
        "extern c \"m\" {\n    fn sqrt(x: Float) -> Float\n}\n\nfn main() {\n    print(unsafe { sqrt(2.0) })\n}\n",
    )
    .unwrap();
    let audit = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kavach"))
            .arg("audit")
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let reads = audit(&["reads.kav"]);
    let fails = audit(&["--fail-on-unsafe", "risky/src/main.kav"]);
    let passes = audit(&["--fail-on-unsafe", "reads.kav"]);
    let _ = fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&reads.stdout);
    assert!(reads.status.success(), "{text}");
    let uses = text.split("capability use:\n").nth(1).unwrap_or("");
    let uses = uses.split("default capabilities:").next().unwrap_or("");
    assert!(uses.starts_with("  reads.kav:3  fn main: "), "{text}");
    assert_eq!(
        uses.lines().count(),
        1,
        "no standard library function: {text}"
    );
    assert!(
        uses.contains("Fs.read") && !uses.contains("Fs.write"),
        "{text}"
    );
    assert_eq!(fails.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fails.stdout).contains("unsafe block"));
    assert_eq!(passes.status.code(), Some(0));
}

/// Each package's default capabilities, each with the functions that use
/// it (spec 8.1, rule 7; decision 0148): the program's own from its
/// `kavach.toml`, and a dependency's from its own, here `default = []`.
#[test]
fn audit_lists_each_packages_default_capabilities() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-defaults-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("quiet/src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"shop\"\n\n[capabilities]\ndefault = [\"Console\", \"Fs.read\", \"Random\"]\n\n[dependencies]\nquiet = { path = \"quiet\" }\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        "use std.fs\nuse quiet\n\nfn notes() -> String ! Error {\n    try fs.read_text(\"notes.txt\")\n}\n\nfn main() ! Error {\n    print(quiet.double(2))\n    print(try notes())\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("quiet/kavach.toml"),
        "[package]\nname = \"quiet\"\n\n[capabilities]\ndefault = []\n",
    )
    .unwrap();
    fs::write(
        dir.join("quiet/src/lib.kav"),
        "pub(out) fn double(x: Int) -> Int {\n    x * 2\n}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}{said}");
    let defaults = text.split("default capabilities:\n").nth(1).unwrap_or("");
    assert_eq!(
        defaults,
        "  shop: Console (used by main), Fs.read (used by notes, main), Random (unused)\n  quiet: none\n",
        "{text}"
    );
}
