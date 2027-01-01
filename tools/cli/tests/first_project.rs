// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a newcomer meets with a first project (spec 10.5, 10.14): commands
//! without a file in a library, at a workspace's root and below it, and the
//! files and names the messages give.

#[path = "common/projects.rs"]
mod projects;

use projects::{Layout, folder, kavach, project, write};
use std::path::{Path, PathBuf};

const USUAL: Layout = Layout {
    toml: "",
    source: "src/",
    main: "src/main.kav",
    tests: "tests/",
};

fn library(dir: &Path, name: &str) {
    let toml = format!("[package]\nname = \"{name}\"\n");
    write(&dir.join("kavach.toml"), &toml);
    let text = "pub(out) type Size {\n    pub(out) width: Int\n}\n\npub(out) fn one() -> Int {\n    1\n}\n";
    write(
        &dir.join("src/lib.kav"),
        &text.replace("pub(out) width", "pub width"),
    );
}

/// A library is audited, and its types written, without a file; `run` and
/// `build` say what it is.
#[test]
fn a_library_needs_no_file() {
    let dir = folder("a library");
    library(&dir, "sizes");
    let (code, out, err) = kavach(&dir, &["audit"]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("  sizes: Console (unused)"), "{out}");
    let (code, out, err) = kavach(&dir.join("src"), &["proto"]);
    assert_eq!(code, 0, "{err}");
    // No path of this machine in a file made to be kept.
    assert!(
        out.starts_with("// Written by `kavach proto` from lib.kav.\n"),
        "{out}"
    );
    assert!(out.contains("message Size {"), "{out}");
    for command in ["run", "build"] {
        let (code, _, err) = kavach(&dir, &[command]);
        assert_eq!(code, 1, "{err}");
        let why = "error: the project is a library (src/lib.kav), with no src/main.kav to run:";
        assert!(err.starts_with(why), "{command}: {err}");
    }
    // Neither file, and no library where one is asked for.
    std::fs::rename(dir.join("src/lib.kav"), dir.join("src/other.kav")).unwrap();
    for args in [&["run"][..], &["test"], &["query", "fails", "one"]] {
        let (code, _, err) = kavach(&dir, args);
        assert_eq!(code, 1, "{args:?}: {err}");
        let why =
            "error: the project has no src/main.kav, where a program starts, and no src/lib.kav";
        assert!(err.starts_with(why), "{args:?}: {err}");
    }
    write(&dir.join("src/main.kav"), "print(1)\n");
    let (code, _, err) = kavach(&dir, &["build", "--lib"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("so it is no library"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A workspace of the library `sizes` and the program `app`.
fn workspace(name: &str) -> PathBuf {
    let dir = folder(name);
    let toml = "[workspace]\nmembers = [\"sizes\", \"app\"]\n";
    write(&dir.join("kavach.toml"), toml);
    library(&dir.join("sizes"), "sizes");
    write(&dir.join("app/kavach.toml"), "[package]\nname = \"app\"\n");
    let main = "fn main() {\n}\n\ntest \"the port\" uses Env {\n    assert reveal(try env(\"PORT\")) == \"80\"\n}\n";
    write(&dir.join("app/src/main.kav"), main);
    write(&dir.join("app/.env"), "PORT=8080\n");
    write(&dir.join("docs/notes.env"), "PORT=80\n");
    dir
}

#[test]
fn a_workspaces_root_says_where_the_programs_are() {
    let dir = workspace("root");
    let why = "error: the workspace's root has no program of its own (src/main.kav): run this in a member's folder, `sizes` or `app`;";
    for args in [
        &["run"][..],
        &["audit"],
        &["proto"],
        &["query", "fails", "one"],
    ] {
        let (code, _, err) = kavach(&dir, args);
        assert_eq!(code, 1, "{args:?}: {err}");
        assert!(err.starts_with(why), "{args:?}: {err}");
    }
    // Below the root, and in no member.
    for command in ["check", "test", "build"] {
        let (code, _, err) = kavach(&dir.join("docs"), &[command]);
        assert_eq!(code, 1, "{command}: {err}");
        assert!(err.starts_with(why), "{command}: {err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What the command says about `.env` reaches each member, and `--lib`
/// builds the members that are libraries.
#[test]
fn a_workspaces_members_get_the_whole_command() {
    let dir = workspace("members");
    for (args, code) in [
        (&["test"][..], 1),
        (&["test", "--env", "PORT=80"], 0),
        // A test sees `--env`, never a file's values (spec 10.13).
        (&["test", "--env-file", "docs/notes.env"], 1),
        (&["test", "--no-env-file"], 1),
    ] {
        let (got, out, err) = kavach(&dir, args);
        assert_eq!(got, code, "{args:?}: {out}{err}");
    }
    let (code, _, err) = kavach(&dir, &["build", "--lib"]);
    assert_eq!(code, 0, "{err}");
    let want = "== app\na program: it has no library to build\n";
    assert!(err.ends_with(want), "{err}");
    assert!(dir.join("sizes/.kavach/lib/sizes.h").is_file(), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `check --format json` names files as the text does (spec 13.6), and
/// `kavach test` says what it takes.
#[test]
fn messages_name_what_was_asked() {
    let dir = project("messages", &USUAL);
    write(
        &dir.join("src/wrong.kav"),
        "pub fn one() -> Int {\n    \"one\"\n}\n",
    );
    for args in [
        &["check", "--format", "json"][..],
        &["check", "--format", "json", "src/wrong.kav"],
    ] {
        let (code, out, err) = kavach(&dir, args);
        assert_eq!(code, 1, "{err}");
        assert!(
            out.contains("{\"file\":\"src/wrong.kav\",\"line\":2,"),
            "{out}"
        );
    }
    write(
        &dir.join("src/wrong.kav"),
        "test `a name in backticks` {\n    assert true\n}\n",
    );
    let (code, out, err) = kavach(&dir, &["test", "--test", "a name in backticks"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.contains("1 passed, 0 failed"), "{out}");
    let (code, _, err) = kavach(&dir, &["test", "src"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.ends_with("not `src` (spec 11.9)\n"), "{err}");
    assert_eq!(err.lines().count(), 1, "{err}");
    let (code, _, err) = kavach(&dir, &["test", "billing.nothing"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("nothing is named `billing.nothing`"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `query callers` finds the calls of a method (spec 13.2), by its own
/// name or with its type's.
#[test]
fn callers_of_a_method_are_found() {
    let dir = project("methods", &USUAL);
    write(
        &dir.join("src/cart.kav"),
        "pub type Cart {\n    pub cents: Int\n\n    pub fn total(self) -> Int {\n        self.cents\n    }\n}\n\npub type Bag {\n    pub fn total(self) -> Int {\n        0\n    }\n}\n",
    );
    write(
        &dir.join("src/main.kav"),
        "use cart.{Bag, Cart}\n\nfn main() {\n    print(Cart(cents: 3).total())\n    print(Bag().total())\n}\n",
    );
    let (cart, bag) = (
        "main:4 in main: print(Cart(cents: 3).total())\n",
        "main:5 in main: print(Bag().total())\n",
    );
    let has = |name: &str| {
        let (code, out, err) = kavach(&dir, &["query", "callers", name]);
        assert_eq!(code, 0, "{err}");
        (out.contains(cart), out.contains(bag))
    };
    assert_eq!(has("total"), (true, true));
    assert_eq!(has("Cart.total"), (true, false));
    assert_eq!(has("cart.Bag.total"), (false, true));
    std::fs::remove_dir_all(&dir).unwrap();
}
