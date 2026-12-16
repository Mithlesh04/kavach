// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How long a file may be, and how a project changes that (spec 12.1,
//! decision 0305): a lone file, the advice in the message, and which
//! files are counted.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A new folder of this test's own, with a space in its name.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach limits {name} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The exit code, standard output and standard error of `kavach`.
fn kavach(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let code = out.status.code().unwrap_or(-1);
    (code, text(&out.stdout), text(&out.stderr))
}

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
    write(dir.join("long.kav"), &long(MAIN, 612));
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
    // With a `kavach.toml`, the default is an error, as before.
    write(dir.join("kavach.toml"), "[package]\nname = \"long\"\n");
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
    write(toml.clone(), package);
    write(dir.join("src/main.kav"), "use tall.{one}\n\nfn main() {\n    print(one())\n}\n");
    let parts = "pub fn one() -> Int {\n    two()\n}\n\nfn two() -> Int {\n    2\n}\n";
    write(dir.join("src/tall.kav"), &long(parts, 612));
    let (code, _, err) = kavach(&dir, &["run"]);
    assert_eq!(code, 1, "{err}");
    let split = err.find("Suggested split:").expect("how to split");
    let all = "To allow longer files in the whole project, in kavach.toml: `file_lines = 700` under `[limits]`\n";
    let one = "To allow only this one: `\"src/tall.kav\" = 700` under `[limits.files]`\n";
    let (all_at, one_at) = (err.find(all).expect("project"), err.find(one).expect("file"));
    assert!(split < all_at && all_at < one_at, "{err}");
    assert!(err.contains("--> src/tall.kav:501:1"), "{err}");
    for setting in [
        "[limits]\nfile_lines = 700\n",
        "[limits.files]\n\"src/tall.kav\" = 700\n",
    ] {
        write(toml.clone(), &format!("{package}\n{setting}"));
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
    write(dir.join("dep/kavach.toml"), "[package]\nname = \"dep\"\n");
    write(
        dir.join("dep/src/lib.kav"),
        &long("pub(out) fn three() -> Int {\n    3\n}\n", 600),
    );
    let app = dir.join("app");
    write(app.join("kavach.toml"), toml);
    write(
        app.join("src/main.kav"),
        "use dep\nuse orders\n\nfn main() {\n    print(dep.three() + orders.two())\n}\n",
    );
    let orders = "pub fn two() -> Int {\n    2\n}\n";
    write(app.join("src/orders.kav"), orders);
    let (code, out, err) = kavach(&app, &["run"]);
    assert_eq!((code, out.as_str()), (0, "5\n"), "a long dependency: {err}");

    // The entry file's own limit is not the others'.
    write(app.join("src/orders.kav"), &long(orders, 600));
    write(
        app.join("kavach.toml"),
        &format!("{toml}\n[limits.files]\n\"src/main.kav\" = 900\n"),
    );
    let (code, _, err) = kavach(&app, &["run"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("orders.kav has 600 lines (limit 500)"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
