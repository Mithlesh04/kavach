// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fmt` (spec 10.5, 12.7): files, folders and a whole project
//! formatted; `--check` writes nothing; what it doesn't know is refused
//! before anything is written.

use std::path::{Path, PathBuf};
use std::process::Command;

const MESSY: &str = "fn main() {\nprint(1)\n}\n";
const TIDY: &str = "fn main() {\n    print(1)\n}\n";

/// A fresh folder of its own for each test.
fn folder(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fmt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `kavach fmt args` in `dir`: the exit code and what it wrote to stderr.
fn fmt(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("fmt")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let code = out.status.code().unwrap();
    (code, String::from_utf8_lossy(&out.stderr).into_owned())
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_file_is_checked_then_formatted() {
    let dir = folder("file");
    std::fs::write(dir.join("app.kav"), MESSY).unwrap();
    let (code, err) = fmt(&dir, &["--check", "app.kav"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("not formatted: app.kav"), "{err}");
    assert_eq!(read(dir.join("app.kav")), MESSY, "--check writes nothing");
    let (code, err) = fmt(&dir, &["app.kav"]);
    assert_eq!(
        (code, read(dir.join("app.kav"))),
        (0, TIDY.to_string()),
        "{err}"
    );
    assert_eq!(fmt(&dir, &["app.kav", "--check"]).0, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_it_does_not_know_is_refused() {
    let dir = folder("refused");
    std::fs::write(dir.join("app.kav"), MESSY).unwrap();
    std::fs::write(dir.join("notes.txt"), "notes").unwrap();
    let (code, err) = fmt(&dir, &["--chek", "app.kav"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("no option `--chek`"), "{err}");
    let (code, err) = fmt(&dir, &["app.kav", "notes.txt"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("notes.txt is neither"), "{err}");
    assert_eq!(read(dir.join("app.kav")), MESSY, "nothing written");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A folder given is formatted, and only that folder.
#[test]
fn a_folder_formats_that_folder() {
    let dir = folder("folder");
    std::fs::create_dir_all(dir.join("src/shop")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    std::fs::write(dir.join("src/main.kav"), MESSY).unwrap();
    std::fs::write(dir.join("src/shop/cart.kav"), MESSY).unwrap();
    let (code, err) = fmt(&dir, &["src/shop"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(dir.join("src/shop/cart.kav")), TIDY);
    assert_eq!(read(dir.join("src/main.kav")), MESSY);
    // With no path, the whole project: `src/` and `tests/`.
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(dir.join("tests/cart.kav"), MESSY).unwrap();
    let (code, err) = fmt(&dir, &[]);
    assert_eq!(code, 0, "{err}");
    assert!(err.contains("3 files, 2 changed"), "{err}");
    assert_eq!(read(dir.join("src/main.kav")), TIDY);
    assert_eq!(read(dir.join("tests/cart.kav")), TIDY);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `kavach fmt` sets only the layout: a name in the wrong style stays,
/// so a naming conformance test keeps its mistake. `kavach fix` renames
/// it with every use (spec 1.5).
#[test]
fn names_are_for_fix_not_fmt() {
    let dir = folder("names");
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/01-basics/variables-use-snake-case.kav");
    let test = read(conformance);
    std::fs::write(dir.join("naming.kav"), &test).unwrap();
    let messy = "fn main() {\nconst orderCount = 3\nprint(orderCount)\n}\n";
    std::fs::write(dir.join("app.kav"), messy).unwrap();
    let (code, err) = fmt(&dir, &["naming.kav", "app.kav"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(dir.join("naming.kav")), test);
    let layout = "fn main() {\n    const orderCount = 3\n    print(orderCount)\n}\n";
    assert_eq!(read(dir.join("app.kav")), layout);
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["fix", "app.kav"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("app.kav: Rename `orderCount` to `order_count`"),
        "{said}"
    );
    assert_eq!(
        read(dir.join("app.kav")),
        layout.replace("orderCount", "order_count")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file with a syntax error is left unchanged, its error reported, with
/// exit code 1; an empty file stays empty (spec 12.7).
#[test]
fn syntax_errors_are_left_and_empty_files_stay_empty() {
    let dir = folder("broken");
    let broken = "pub fn discount(amount: Int -> Int {\namount / 10\n}\n";
    std::fs::write(dir.join("draft.kav"), broken).unwrap();
    std::fs::write(dir.join("notes.kav"), "").unwrap();
    let (code, err) = fmt(&dir, &["draft.kav", "notes.kav"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("draft.kav: line 1: "), "{err}");
    assert_eq!(read(dir.join("draft.kav")), broken);
    assert_eq!(read(dir.join("notes.kav")), "");
    let _ = std::fs::remove_dir_all(&dir);
}
