// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The rules of `[layout]` (spec 10.3, decision 0305): what is refused,
//! what `source = "."` leaves out, and the layouts of dependencies,
//! workspaces' members and board packages, each its own.

#[path = "common/projects.rs"]
mod projects;

use projects::{folder, kavach, write};
use std::path::Path;

const MAIN: &str = "fn main() {\n    print(\"ran\")\n}\n";

/// A `[layout]` that can't be followed stops every command, which says
/// why and where; for `check --format json` it is a `settings` message.
#[test]
fn a_wrong_layout_is_an_error_at_its_line() {
    let dir = folder("wrong");
    write(&dir.join("src/main.kav"), MAIN);
    write(&dir.join("src/lib.kav"), "");
    write(&dir.join("src/all.test.kav"), "");
    write(&dir.join("tests/app/main.kav"), MAIN);
    write(&dir.join("a file"), "");
    let cases = [
        (
            "source = \"app\"",
            "there is no such folder beside kavach.toml",
        ),
        ("source = \"a file\"", "there is no such folder"),
        ("source = \"\"", "the path is empty"),
        ("source = \"../app\"", "leaves the package"),
        ("source = \"/app\"", "is an absolute path"),
        ("source = \"C:/app\"", "is an absolute path"),
        ("source = \"code\\\\app\"", "write paths with `/`"),
        ("source = \"tests\"", "can't be the tests folder"),
        ("source = \"tests/app\"", "or a folder in it"),
        ("main = \"start.kav\"", "there is no such file in `src/`"),
        ("main = \"../a file\"", "a file's path in the source folder"),
        ("main = \"all.test.kav\"", "not a test file"),
        ("main = \"main\"", "name a `.kav` file"),
        ("main = \"lib.kav\"", "are two files"),
        ("lib = \"main.kav\"", "are two files"),
        ("lib = \"api.kav\"", "there is no such file in `src/`"),
        ("tests = \"src\"", "can't be the tests folder"),
        ("tests = \".\"", "can't be the tests folder"),
        ("tests = \"a file\"", "it is a file"),
        ("tests = \"../tests\"", "leaves the package"),
    ];
    for (line, why) in cases {
        let toml = format!("[package]\nname = \"shop\"\n\n[layout]\n{line}\n");
        write(&dir.join("kavach.toml"), &toml);
        for command in ["run", "check", "build", "test", "fmt", "fix", "audit"] {
            let (code, _, err) = kavach(&dir, &[command]);
            assert_eq!(code, 1, "{line}: {command}: {err}");
            assert!(err.contains(why), "{line}: {command}: {err}");
            assert!(
                err.contains("--> kavach.toml:5"),
                "{line}: {command}: {err}"
            );
        }
        let (code, out, _) = kavach(&dir, &["check", "--format", "json"]);
        assert_eq!(code, 1, "{line}: {out}");
        assert!(out.contains("\"code\":\"settings\""), "{line}: {out}");
        assert!(out.contains("\"line\":5"), "{line}: {out}");
        let (code, _, err) = kavach(&dir, &["query", "find", "main"]);
        assert_eq!(code, 1, "{line}: {err}");
        assert!(err.contains(why), "{line}: {err}");
    }
    let toml = "[layout]\nsources = \"src\"\n";
    write(&dir.join("kavach.toml"), toml);
    let (code, _, err) = kavach(&dir, &["run"]);
    assert_eq!(code, 1);
    assert!(err.contains("unknown key `sources` in [layout]"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A name must be written as the disk has it, so that a project made on
/// Windows or macOS works on Linux; a link can't lead out of the project.
#[test]
fn the_names_are_the_disks() {
    let dir = folder("names");
    write(&dir.join("app/app/main.kav"), MAIN);
    write(&dir.join("app/kavach.toml"), "[layout]\nsource = \"App\"\n");
    let (code, _, err) = kavach(&dir.join("app"), &["run"]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("on the disk its name is `app`") || err.contains("there is no such folder"),
        "{err}"
    );
    #[cfg(unix)]
    {
        write(&dir.join("other/main.kav"), MAIN);
        std::os::unix::fs::symlink(dir.join("other"), dir.join("app/away")).unwrap();
        write(
            &dir.join("app/kavach.toml"),
            "[layout]\nsource = \"away\"\n",
        );
        let (code, _, err) = kavach(&dir.join("app"), &["run"]);
        assert_eq!(code, 1, "{err}");
        assert!(err.contains("a link that leaves the project"), "{err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A file given by its path, with the system's own separators.
#[test]
fn a_file_is_found_by_the_systems_path() {
    let dir = folder("path");
    write(&dir.join("kavach.toml"), "[layout]\nsource = \"my app\"\n");
    write(
        &dir.join("my app/main.kav"),
        "use shop.prices\n\nfn main() {\n    print(prices.tea())\n}\n",
    );
    let prices = "pub fn tea() -> Int {\n    3\n}\n";
    write(&dir.join("my app/shop/prices.kav"), prices);
    let main = Path::new("my app").join("main.kav");
    let full = dir.join(&main);
    for file in [&main, &full] {
        let (code, out, err) = kavach(&dir, &["run", &file.to_string_lossy()]);
        assert_eq!((code, out.as_str()), (0, "3\n"), "{file:?}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// With the files beside `kavach.toml`, what isn't the program's stays
/// out: each of these files would be an error in it.
#[test]
fn a_flat_project_leaves_out_what_is_not_its_own() {
    let dir = folder("flat");
    let toml = "[package]\nname = \"tiny\"\n\n[layout]\nsource = \".\"\n\n[dependencies]\npart = { path = \"part\" }\n";
    write(&dir.join("kavach.toml"), toml);
    write(
        &dir.join("main.kav"),
        "use part\nuse helpers.{two}\n\nfn main() {\n    print(part.one() + two())\n}\n",
    );
    write(
        &dir.join("helpers.kav"),
        "pub fn two() -> Int {\n    2\n}\n",
    );
    write(
        &dir.join("part/kavach.toml"),
        "[package]\nname = \"part\"\n",
    );
    write(
        &dir.join("part/src/lib.kav"),
        "pub(out) fn one() -> Int {\n    1\n}\n",
    );
    for out in [
        "tests/story.kav",
        "kavach_modules/far/src/lib.kav",
        ".cache/old.kav",
        "member/broken.kav",
    ] {
        write(&dir.join(out), "fn main( {\n");
    }
    write(
        &dir.join("member/kavach.toml"),
        "[package]\nname = \"member\"\n",
    );
    let (code, out, err) = kavach(&dir, &["run"]);
    assert_eq!((code, out.as_str()), (0, "3\n"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A dependency is read in its own layout, and its main file and tests
/// aren't part of the project that uses it. A library's root is the
/// package's module, whatever its file is called.
#[test]
fn a_dependency_has_its_own_layout() {
    let dir = folder("deps");
    let shapes = dir.join("shapes");
    write(
        &shapes.join("kavach.toml"),
        "[package]\nname = \"shapes\"\n\n[layout]\nsource = \"code\"\nmain = \"demo.kav\"\nlib = \"api.kav\"\n",
    );
    write(
        &shapes.join("code/api.kav"),
        "use sizes\n\npub(out) fn area(w: Int) -> Int\n    require w >= 0 and w < 100\n{\n    w * sizes.height()\n}\n",
    );
    write(
        &shapes.join("code/sizes.kav"),
        "pub(out) fn height() -> Int {\n    4\n}\n",
    );
    write(
        &shapes.join("code/sizes.test.kav"),
        "test \"height\" {\n    assert height() == 4\n}\n",
    );
    write(
        &shapes.join("code/demo.kav"),
        "use shapes\n\nfn main() {\n    print(shapes.area(1))\n}\n",
    );
    let app = dir.join("app");
    write(&app.join("kavach.toml"), "[package]\nname = \"app\"\n");
    write(
        &app.join("src/main.kav"),
        "use shapes\nuse shapes.sizes\n\nfn main() {\n    print(shapes.area(3) + sizes.height())\n}\n",
    );
    let (code, _, err) = kavach(&app, &["add", "shapes", "--path", "../shapes"]);
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = kavach(&app, &["run"]);
    assert_eq!((code, out.as_str()), (0, "16\n"), "{err}");
    // In its own project, its demo runs, and it is checked as a library.
    let (code, out, err) = kavach(&shapes, &["run"]);
    assert_eq!((code, out.as_str()), (0, "4\n"), "{err}");
    let (code, out, err) = kavach(&shapes, &["test"]);
    assert_eq!(code, 0, "{out}{err}");
    std::fs::remove_file(shapes.join("code/demo.kav")).unwrap();
    let toml = std::fs::read_to_string(shapes.join("kavach.toml")).unwrap();
    write(
        &shapes.join("kavach.toml"),
        &toml.replace("main = \"demo.kav\"\n", ""),
    );
    let (code, _, err) = kavach(&shapes, &["build", "--lib"]);
    assert_eq!(code, 0, "{err}");
    // A wrong layout of the dependency's is an error in its file.
    write(
        &shapes.join("kavach.toml"),
        "[package]\nname = \"shapes\"\n\n[layout]\nsource = \"../app/src\"\n",
    );
    let (code, _, err) = kavach(&app, &["run"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("leaves the package"), "{err}");
    assert!(err.contains("shapes/kavach.toml:5"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Each member of a workspace has its own layout; the root's is the
/// root's alone.
#[test]
fn each_member_has_its_own_layout() {
    let dir = folder("members");
    let root = "[workspace]\nmembers = [\"parts/*\"]\n\n[package]\nname = \"all\"\n\n[layout]\nsource = \".\"\nmain = \"start.kav\"\n";
    write(&dir.join("kavach.toml"), root);
    write(&dir.join("start.kav"), MAIN);
    write(
        &dir.join("parts/usual/kavach.toml"),
        "[package]\nname = \"usual\"\n",
    );
    write(&dir.join("parts/usual/src/main.kav"), MAIN);
    let own = "[package]\nname = \"own\"\n\n[layout]\nsource = \"app\"\nlib = \"api.kav\"\ntests = \"checks\"\n";
    write(&dir.join("parts/own/kavach.toml"), own);
    let untidy = "pub(out) fn one() -> Int\n  example one() == 1\n{\n  1\n}\n";
    write(&dir.join("parts/own/app/api.kav"), untidy);
    for command in ["check", "test"] {
        let (code, out, err) = kavach(&dir, &[command]);
        assert_eq!(code, 0, "{command}: {out}{err}");
    }
    let (code, _, err) = kavach(&dir, &["build"]);
    assert_eq!(code, 0, "{err}");
    let library = "== parts/own\na library: the packages that use it build it";
    assert!(err.contains(library), "{err}");
    let (code, out, err) = kavach(&dir, &["run"]);
    assert_eq!((code, out.as_str()), (0, "ran\n"), "{err}");
    let (code, out, err) = kavach(&dir, &["fix"]);
    assert_eq!(code, 0, "{out}{err}");
    // Without a `[package]`, the root's own main file is still refused.
    let only = root.replace("[package]\nname = \"all\"\n\n", "");
    write(&dir.join("kavach.toml"), &only);
    let (code, _, err) = kavach(&dir, &["check"]);
    assert_eq!(code, 1, "{err}");
    assert!(
        err.contains("the workspace's root has a start.kav"),
        "{err}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (from, to) = (e.path(), to.join(e.file_name()));
        match from.is_dir() {
            true => copy(&from, &to),
            false => drop(std::fs::copy(&from, &to).unwrap()),
        }
    }
}

/// A program for a board, and the board's package, each in its own layout.
#[test]
fn a_board_and_its_program_have_their_own_layouts() {
    let dir = folder("board");
    let given = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/boards/lm3s6965");
    let board = dir.join("board");
    copy(&given, &board);
    std::fs::rename(board.join("src"), board.join("the board")).unwrap();
    let toml = std::fs::read_to_string(board.join("kavach.toml")).unwrap();
    let toml = format!("{}\n\n[layout]\nsource = \"the board\"\n", toml.trim_end());
    write(&board.join("kavach.toml"), &toml);
    let app = dir.join("app");
    write(
        &app.join("kavach.toml"),
        "[package]\nname = \"blink\"\n\n[dependencies]\nlm3s6965 = { path = \"../board\", unsafe = true }\n\n[build]\nboard = \"lm3s6965\"\n\n[layout]\nsource = \"app\"\n",
    );
    write(&app.join("app/main.kav"), MAIN);
    let (code, _, err) = kavach(&app, &["check"]);
    assert_eq!(code, 0, "{err}");
    // The board's profile is checked: a list that grows needs the heap.
    let grows = "fn main() {\n    let xs: [Int] = []\n    xs.push(1)\n    print(xs.len())\n}\n";
    write(&app.join("app/main.kav"), grows);
    let (code, _, err) = kavach(&app, &["check"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("app/main.kav:"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
