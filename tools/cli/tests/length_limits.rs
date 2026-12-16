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
