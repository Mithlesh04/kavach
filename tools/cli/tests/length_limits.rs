// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How long a file may be, and how a project changes that (spec 12.1,
//! decision 0305): a lone file, the advice in the message, and which
//! files are counted.

#[path = "common/projects.rs"]
mod projects;

use projects::{folder, kavach, write};

/// `code`, then comments up to `lines` lines.
fn long(code: &str, lines: usize) -> String {
    let more = lines - code.lines().count();
    format!("{code}{}", "// one more line\n".repeat(more))
}

const MAIN: &str = "fn main() {\n    print(\"ran\")\n}\n";

/// A file in no project has no setting to allow its length, so it is a
/// warning there, and the program runs.
#[test]
fn a_long_file_in_no_project_is_a_warning() {
    let dir = folder("alone");
    write(&dir.join("long.kav"), &long(MAIN, 612));
    for args in [&["run", "long.kav"][..], &["run", "--native", "long.kav"]] {
        let (code, out, err) = kavach(&dir, args);
        assert_eq!((code, out.as_str()), (0, "ran\n"), "{args:?}: {err}");
        assert!(
            err.starts_with("warning: long.kav has 612 lines (limit 500)"),
            "{args:?}: {err}"
        );
    }
    let (code, _, err) = kavach(&dir, &["check", "long.kav"]);
    assert_eq!(code, 0, "{err}");
    // The one warning a release build lets through (spec 12.7).
    let release = ["build", "--release", "long.kav"];
    let (code, _, err) = kavach(&dir, &release);
    assert_eq!(code, 0, "{err}");
    assert!(err.starts_with("warning: long.kav has 612 lines"), "{err}");
    let body = "    print(1)\n".repeat(90);
    for (other, why) in [
        (
            "fn main() {\n    const spare = 1\n}\n".to_string(),
            "`spare` is never used",
        ),
        (
            format!("fn main() {{\n{body}}}\n"),
            "`main` has 92 lines (limit 80)",
        ),
    ] {
        write(&dir.join("long.kav"), &long(&other, 612));
        let (code, _, err) = kavach(&dir, &release);
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains(why) && err.contains("stops on warnings"),
            "{err}"
        );
    }
    write(&dir.join("long.kav"), &long(MAIN, 612));
    // With a `kavach.toml`, the default is an error, as before.
    write(&dir.join("kavach.toml"), "[package]\nname = \"long\"\n");
    let (code, _, err) = kavach(&dir, &["run", "long.kav"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.starts_with("error: long.kav has 612 lines"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The message says how to split, then the two settings that allow the
/// file, and each of them, copied as written, does.
#[test]
fn the_message_names_the_settings_that_allow_the_file() {
    let dir = folder("advice");
    let toml = dir.join("kavach.toml");
    let package = "[package]\nname = \"shop\"\n";
    write(&toml, package);
    write(
        &dir.join("src/main.kav"),
        "use tall.{one}\n\nfn main() {\n    print(one())\n}\n",
    );
    let parts = "pub fn one() -> Int {\n    two()\n}\n\nfn two() -> Int {\n    2\n}\n";
    write(&dir.join("src/tall.kav"), &long(parts, 612));
    let (code, _, err) = kavach(&dir, &["run"]);
    assert_eq!(code, 1, "{err}");
    let split = err.find("Suggested split:").expect("how to split");
    let all = "To allow longer files in the whole project, in kavach.toml: `file_lines = 700` under `[limits]`\n";
    let one = "To allow only this one: `\"src/tall.kav\" = 700` under `[limits.files]`\n";
    let (all_at, one_at) = (
        err.find(all).expect("project"),
        err.find(one).expect("file"),
    );
    assert!(split < all_at && all_at < one_at, "{err}");
    assert!(err.contains("--> src/tall.kav:501:1"), "{err}");
    for setting in [
        "[limits]\nfile_lines = 700\n",
        "[limits.files]\n\"src/tall.kav\" = 700\n",
    ] {
        write(&toml, &format!("{package}\n{setting}"));
        let (code, out, err) = kavach(&dir, &["run"]);
        assert_eq!((code, out.as_str()), (0, "2\n"), "{setting}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A file's own limit is that file's alone, whichever file is checked, and
/// a dependency's files are its own package's to count.
#[test]
fn a_files_own_limit_holds_for_that_file_only() {
    let dir = folder("own");
    let toml = "[package]\nname = \"app\"\n\n[dependencies]\ndep = { path = \"../dep\" }\n";
    write(&dir.join("dep/kavach.toml"), "[package]\nname = \"dep\"\n");
    write(
        &dir.join("dep/src/lib.kav"),
        &long("pub(out) fn three() -> Int {\n    3\n}\n", 600),
    );
    let app = dir.join("app");
    write(&app.join("kavach.toml"), toml);
    write(
        &app.join("src/main.kav"),
        "use dep\nuse orders\n\nfn main() {\n    print(dep.three() + orders.two())\n}\n",
    );
    let orders = "pub fn two() -> Int {\n    2\n}\n";
    write(&app.join("src/orders.kav"), orders);
    let (code, out, err) = kavach(&app, &["run"]);
    assert_eq!((code, out.as_str()), (0, "5\n"), "a long dependency: {err}");

    // The entry file's own limit is not the others'.
    write(&app.join("src/orders.kav"), &long(orders, 600));
    write(
        &app.join("kavach.toml"),
        &format!("{toml}\n[limits.files]\n\"src/main.kav\" = 900\n"),
    );
    let (code, _, err) = kavach(&app, &["run"]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("orders.kav has 600 lines (limit 500)"),
        "{err}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A project whose main file has 12 lines and module 14, with
/// `file_lines = 10` and the lines `limits`.
fn counted(name: &str, limits: &str) -> std::path::PathBuf {
    let dir = folder(name);
    let toml = format!("[package]\nname = \"shop\"\n\n[limits]\nfile_lines = 10\n{limits}\n");
    write(&dir.join("kavach.toml"), &toml);
    write(
        &dir.join("src/main.kav"),
        &long(
            "use tables.tax.{rate}\n\nfn main() {\n    print(rate())\n}\n",
            12,
        ),
    );
    write(
        &dir.join("src/tables/tax.kav"),
        &long("pub fn rate() -> Int {\n    7\n}\n", 14),
    );
    dir
}

/// `include` and `exclude` choose the `.kav` files counted: neither a
/// file's lines nor its functions' are, when it is left out.
#[test]
fn include_and_exclude_choose_the_kav_files() {
    let both = ["src/main.kav", "src/tables/tax.kav"];
    for (i, (limits, over)) in [
        ("", &both[..]),
        ("include = [\"**/*.kav\"]", &both),
        ("include = [\"./src/**\"]", &both),
        ("include = [\"src/*.kav\"]", &both[..1]),
        ("exclude = [\"src/main.kav\"]", &both[1..]),
        ("exclude = [\"src/tables/**\"]", &both[..1]),
        ("exclude = [\"**/tax.kav\", \"src/m*n.kav\"]", &[]),
        ("include = [\"docs/**\"]", &[]),
        ("[limits.files]\n\"src/main.kav\" = 12", &both[1..]),
        ("[limits.files]\n\"./src/tables/tax.kav\" = 14", &both[..1]),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = counted(&format!("kav {i}"), limits);
        let (code, out, err) = kavach(&dir, &["run"]);
        assert_eq!(code, i32::from(!over.is_empty()), "{limits}: {err}");
        assert_eq!(out, if over.is_empty() { "7\n" } else { "" }, "{limits}");
        for file in both {
            let said = err.contains(&format!("--> {file}:11:1"));
            assert_eq!(said, over.contains(&file), "{limits}: {file}: {err}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
    let dir = counted("fns", "fn_lines = 2\nexclude = [\"src/**\"]");
    let (code, _, err) = kavach(&dir, &["check"]);
    assert_eq!(
        (code, err.as_str()),
        (0, "src/main.kav: no errors\n"),
        "no limit on its functions"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Other text files that `include` names have the same limit, in every
/// command that checks the program.
#[test]
fn include_counts_other_text_files() {
    let shown = "docs/a guide.md:11:1";
    let include = "include = [\"docs/**/*.md\", \"*.bin\"]\n";
    let write_docs = |dir: &std::path::Path| {
        let text = "One line.\n";
        write(&dir.join("docs/a guide.md"), &text.repeat(25));
        write(&dir.join("docs/parts/short.md"), &text.repeat(10));
        write(&dir.join("notes.md"), &text.repeat(25));
        // Not text, and another package's.
        std::fs::write(dir.join("data.bin"), [b'\n', 0xff].repeat(40)).unwrap();
        write(&dir.join("docs/other/kavach.toml"), "");
        write(&dir.join("docs/other/long.md"), &text.repeat(25));
    };
    let dir = counted("text", include);
    write_docs(&dir);
    for command in ["run", "check", "build", "test"] {
        let (code, out, err) = kavach(&dir, &[command]);
        assert_eq!((code, out.as_str()), (1, ""), "{command}: {err}");
        assert!(
            err.starts_with("error: a guide.md has 25 lines (limit 10)"),
            "{command}: {err}"
        );
        assert!(err.contains(shown), "{command}: {err}");
        assert!(
            err.contains("`\"docs/a guide.md\" = 100` under `[limits.files]`"),
            "{err}"
        );
        assert_eq!(err.matches("-->").count(), 1, "{command}: {err}");
    }
    let (_, out, _) = kavach(&dir, &["check", "--format", "json"]);
    assert!(
        out.contains("\"file\":\"docs/a guide.md\",\"line\":11"),
        "{out}"
    );
    assert!(out.contains("\"code\":\"too-long\""), "{out}");
    std::fs::remove_dir_all(&dir).unwrap();

    for (i, more) in [
        "level = \"off\"",
        "exclude = [\"docs/**\"]",
        "exclude = [\"**/a *.md\"]",
        "[limits.files]\n\"docs/a guide.md\" = 100",
    ]
    .iter()
    .enumerate()
    {
        let dir = counted(&format!("allowed {i}"), &format!("{include}{more}"));
        write_docs(&dir);
        let (code, out, err) = kavach(&dir, &["run"]);
        assert_eq!((code, out.as_str(), err.as_str()), (0, "7\n", ""), "{more}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // As a warning, the program runs, also natively and under test.
    let dir = counted("text warned", &format!("{include}level = \"warn\""));
    write_docs(&dir);
    for args in [&["run"][..], &["run", "--native"], &["test"]] {
        let (code, _, err) = kavach(&dir, args);
        assert_eq!(code, 0, "{args:?}: {err}");
        assert!(
            err.contains("warning: a guide.md has 25 lines"),
            "{args:?}: {err}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A path or pattern that could name nothing is an error at its line.
#[test]
fn a_wrong_pattern_is_an_error() {
    for (line, name, why) in [
        (
            "include = [\"../**/*.kav\"]",
            "`include` in [limits]",
            "leaves the package",
        ),
        (
            "exclude = [\"src\\\\old\\\\**\"]",
            "`exclude` in [limits]",
            "write paths with `/`",
        ),
        (
            "exclude = [\"/src/**\"]",
            "`exclude` in [limits]",
            "is an absolute path",
        ),
        (
            "include = [\"\"]",
            "`include` in [limits]",
            "the path is empty",
        ),
    ] {
        let dir = counted("wrong", line);
        let (code, _, err) = kavach(&dir, &["check"]);
        assert_eq!(code, 1, "{line}: {err}");
        for part in [name, why, "--> kavach.toml:6"] {
            assert!(err.contains(part), "{line}: {err}");
        }
    }
    let dir = counted("wrong", "[limits.files]\n\"src\\\\main.kav\" = 12");
    let (code, _, err) = kavach(&dir, &["check"]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("in [limits.files]: ") && err.contains("--> kavach.toml:7"),
        "{err}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
