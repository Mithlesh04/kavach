// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach` does with arguments it doesn't take (spec 10.5): an
//! unknown command names the closest one, a known one shows its own
//! usage; and Kavach's own flags are taken only before the file.

use std::path::PathBuf;
use std::process::{Command, Output};

/// A fresh folder of its own for each test, outside any project.
fn folder(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-usage-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn kavach(dir: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn an_unknown_command_names_the_closest() {
    let dir = folder("unknown");
    let out = kavach(&dir, &["chek", "f.kav"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.starts_with("error: unknown command `chek`; did you mean `check`?\n"),
        "{err}"
    );
    assert!(!err.contains("usage:"), "not the whole help: {err}");
    let out = kavach(&dir, &["zzzzzzzz"]);
    assert_eq!(
        stderr(&out),
        "error: unknown command `zzzzzzzz`\n`kavach --help` lists the commands\n"
    );
    let out = kavach(&dir, &["repl"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        stderr(&out),
        "error: `kavach repl` is not built yet (spec 10.5)\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Another tool's command, a missing file or a flag in the wrong place:
/// one line says what to write (spec 10.5).
#[test]
fn a_near_miss_says_what_to_write() {
    let dir = folder("meant");
    std::fs::write(dir.join("a.kav"), "fn main() {\n    print(1)\n}\n").unwrap();
    let cases: &[(&[&str], &str)] = &[
        (&["a.kav"], "to run a program, write `kavach run a.kav`"),
        (
            &["init", "shop"],
            "unknown command `init`: write `kavach new shop`",
        ),
        (
            &["format", "a.kav"],
            "unknown command `format`: write `kavach fmt a.kav`",
        ),
        (
            &["watch", "a.kav"],
            "unknown command `watch`: write `kavach run --watch a.kav`",
        ),
        (
            &["build", "a.kav", "--release"],
            "`--release` goes before the file: write `kavach build --release a.kav` (spec 10.5)",
        ),
        (
            &["run"],
            "give a file, as in `kavach run app.kav`, or run it in a project's folder: `kavach new my-app` makes one (spec 10.5)",
        ),
        (&["run", "a"], "there is no file `a`; did you mean `a.kav`?"),
        (&["check", "b.kav"], "there is no file `b.kav`"),
    ];
    for (args, want) in cases {
        let out = kavach(&dir, args);
        assert_eq!(stderr(&out), format!("error: {want}\n"), "{args:?}");
    }
    for (args, want) in [
        (&["help", "fmt"][..], "  kavach fmt "),
        (&["version"], "kavach "),
    ] {
        let out = kavach(&dir, args);
        assert!(out.status.success(), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stdout).starts_with(want));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_known_command_shows_its_own_usage() {
    let dir = folder("known");
    let out = kavach(&dir, &["check", "a.kav", "b.kav", "c.kav"]);
    assert_eq!(out.status.code(), Some(2));
    let err = stderr(&out);
    assert!(
        err.starts_with("error: `kavach check` doesn't take these arguments; its usage:\n"),
        "{err}"
    );
    assert!(err.contains("kavach check <file.kav>"), "{err}");
    assert!(!err.contains("kavach run"), "only its own lines: {err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An option for the program goes after `--`: before it, `kavach run`
/// doesn't take it, so the program doesn't run (spec 10.5).
#[test]
fn a_programs_option_without_dashes_is_refused() {
    let dir = folder("verbose");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"report\"\n").unwrap();
    std::fs::write(
        dir.join("src/main.kav"),
        "use std.cli\n\nfn main() {\n    print(cli.args())\n}\n",
    )
    .unwrap();
    let out = kavach(&dir, &["run", "--verbose"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    let out = kavach(&dir, &["run", "--", "--verbose"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "[\"--verbose\"]\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// After the file, or after `--`, `--tracy` is the program's argument.
#[test]
fn tracy_after_the_file_is_the_programs() {
    let dir = folder("tracy");
    std::fs::write(
        dir.join("app.kav"),
        "use std.cli\n\nfn main() uses Env, Console {\n    print(cli.args())\n}\n",
    )
    .unwrap();
    for args in [
        &["run", "app.kav", "--", "--tracy"][..],
        &["run", "app.kav", "--tracy"],
    ] {
        let out = kavach(&dir, args);
        let shown = String::from_utf8_lossy(&out.stdout);
        assert_eq!(shown, "[\"--tracy\"]\n", "{args:?}: {}", stderr(&out));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// One rule for every command (spec 10.5): a command line `kavach` can't
/// read ends with 2, and nothing runs; a command that runs and finds
/// problems ends with 1.
#[test]
fn a_wrong_command_line_ends_with_2_and_problems_with_1() {
    let dir = folder("codes");
    std::fs::write(
        dir.join("ok.kav"),
        "fn main() {\n    print(\"Berlin\")\n}\n",
    )
    .unwrap();
    std::fs::write(dir.join("bad.kav"), "fn main() {\n    print(nobody)\n}\n").unwrap();
    let cases: &[(&[&str], i32)] = &[
        (&["chek", "ok.kav"], 2),
        (&["--frobnicate"], 2),
        (&["run"], 2),
        (&["run", "--bogus", "ok.kav"], 2),
        (&["check", "--bogus", "ok.kav"], 2),
        (&["check", "--format", "xml", "ok.kav"], 2),
        (&["build", "ok.kav", "-o"], 2),
        (&["test", "ok.kav", "--bogus"], 2),
        (&["fmt", "--bogus", "ok.kav"], 2),
        (&["fix", "--bogus", "ok.kav"], 2),
        (&["context", "main", "ok.kav", "--budget", "lots"], 2),
        (&["audit", "--bogus"], 2),
        (&["query", "who", "main", "ok.kav"], 2),
        (
            &["add", "a", "--git", "u", "--tag", "v1", "--branch", "b"],
            2,
        ),
        (&["run", "--native", "--bogus", "ok.kav"], 2),
        (&["build", "--bogus", "ok.kav"], 2),
        (&["chek", "--help"], 2),
        (&["audit", "verify", "--help"], 0),
        (&["approve", "7", "--as"], 2),
        (&["approve", "7", "--as", "anna", "--reason", "ok"], 2),
        (&["deny", "7", "--as", "anna", "--reason"], 2),
        (&["approve", "7", "--bogus"], 2),
        (&["approve", "7"], 2),
        (&["query", "callers", "nobody", "ok.kav"], 1),
        (&["query", "callers", "main", "missing.kav"], 1),
        (&["context", "nobody", "ok.kav"], 1),
        (&["outline", "missing.kav"], 1),
        (&["audit", "missing.kav"], 1),
        (&["audit", "verify", "missing.log"], 1),
        (&["svd", "missing.svd"], 1),
        (&["fmt", "missing.kav"], 1),
        (&["run", "--env-file", "missing.env", "ok.kav"], 1),
        (&["check", "missing.kav"], 1),
        (&["run", "missing.kav"], 1),
        (&["test", "missing.kav"], 1),
        (&["build", "missing.kav"], 1),
        (&["check", "bad.kav"], 1),
        (&["run", "bad.kav"], 1),
        (&["check", "ok.kav"], 0),
    ];
    for (args, code) in cases {
        let out = kavach(&dir, args);
        assert_eq!(out.status.code(), Some(*code), "{args:?}: {}", stderr(&out));
    }
    let _ = std::fs::remove_dir_all(&dir);
}
