// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach api check` (spec 12.5): what a library changed since its last
//! git tag that breaks the packages using it.

use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "pub(out) use shapes.{Shape}

pub(out) const version = \"1\"

pub(out) type Price {
    pub cents: Int
    pub(read) seen: Int = 0

    pub fn euros(self) -> Int { self.cents / 100 }
    fn inside(self) -> Int { 1 }
}

pub(out) type Pair {
    pub left: Int
    pub right: Int
}

pub(out) interface Store {
    fn load(self, key: String) -> String
}

pub(out) fn area(width: Int, height: Int = 1) -> Int { width * height }

deprecated \"use area\"
pub(out) fn old_area(width: Int) -> Int { width }

pub(out) fn read(path: String) -> String ! Error uses Fs.read { path }

pub fn own(a: Int) -> Int { a }
";

const SHAPES: &str = "pub(out) type Shape = Circle(r: Int) | Dot

extend Shape {
    pub fn size(self) -> Int { 1 }
}
";

struct Repo(PathBuf);

impl Repo {
    /// A library in a repository of its own, tagged `v1.0.0`.
    fn new(name: &str) -> Repo {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-api-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let repo = Repo(dir);
        repo.version("1.0.0");
        repo.write("src/lib.kav", LIB);
        repo.write("src/shapes.kav", SHAPES);
        repo.git(&["init", "-q"]);
        repo.git(&["add", "."]);
        repo.git(&["commit", "-q", "-m", "First"]);
        repo.git(&["tag", "v1.0.0"]);
        repo
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(["-c", "user.name=Anna", "-c", "user.email=anna@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=none"])
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    fn write(&self, path: &str, text: &str) {
        std::fs::write(self.0.join(path), text).unwrap();
    }

    fn version(&self, version: &str) {
        self.write(
            "kavach.toml",
            &format!(
                "[package]\nname = \"geometry\"\nversion = \"{version}\"\nedition = \"2026\"\n"
            ),
        );
    }

    fn check(&self, more: &[&str]) -> (Option<i32>, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(["api", "check"])
            .args(more)
            .current_dir(&self.0)
            .output()
            .unwrap();
        let text = [&out.stdout[..], &out.stderr[..]].concat();
        (out.status.code(), String::from_utf8_lossy(&text).into())
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn each_change_is_breaking_or_not() {
    let repo = Repo::new("each");
    let same = "geometry 1.0.0 against v1.0.0\nno breaking changes\n";
    assert_eq!(repo.check(&[]), (Some(0), same.into()));
    // What is written, what it becomes, and what the check says of it.
    let cases = [
        ("height: Int = 1", "height: Int = 1, depth: Int = 1", ""),
        ("height: Int = 1", "height: Int = 2", ""),
        (
            "height: Int = 1",
            "height: Int",
            "area: the parameter `height` has no default any more\n",
        ),
        (
            "area(width: Int, height",
            "area(width: Int, unit: String, height",
            "area: the parameter `unit` is new and has no default\n",
        ),
        (
            "area(width: Int, height",
            "area(width: Int, unit: Int = 1, height",
            "area: the parameter `unit` is new and comes before others",
        ),
        (
            "area(width: Int, height: Int = 1) -> Int { width",
            "area(wide: Int, height: Int = 1) -> Int { wide",
            "area: the parameter `width` is now `wide`: a call that names it breaks\n",
        ),
        (
            "area(width: Int, height: Int = 1)",
            "area(height: Int = 1, width: Int)",
            "area: its parameters have another order\n",
        ),
        (
            "area(width: Int, height: Int = 1) -> Int",
            "area(width: Float, height: Int = 1) -> Int",
            "area: the parameter `width` was `Int` and is now `Float`\n",
        ),
        (
            "height: Int = 1) -> Int {",
            "height: Int = 1) -> Int\n    require width > 0\n{",
            "area: `require width > 0` is new: a call that was right may now be refused\n",
        ),
        (
            "height: Int = 1) -> Int {",
            "height: Int = 1) -> Int\n    ensure result > 0\n{",
            "",
        ),
        (
            "height: Int = 1) -> Int {",
            "height: Int = 1) -> Int ! Error {",
            "area: can now fail, with `Error`\n",
        ),
        ("uses Fs.read", "uses Fs", "read: now uses `Fs`"),
        ("uses Fs.read", "uses Fs.read, Net", "read: now uses `Net`"),
        ("uses Fs.read", "uses Fs.read, Console", ""),
        (
            "pub fn euros(self)",
            "pub fn euros(inout self)",
            "Price.euros: took `self` and now takes `inout self`\n",
        ),
        ("fn inside(self) -> Int { 1 }", "", ""),
        (
            "    pub(read) seen: Int = 0\n",
            "",
            "Price: the field `seen` is gone\n",
        ),
        // Only its own module can make a `Price`, so a new field is fine.
        (
            "    pub cents: Int\n",
            "    pub cents: Int\n    pub tax: Int\n",
            "",
        ),
        (
            "    pub right: Int\n",
            "    pub right: Int\n    pub top: Int\n",
            "Pair: the field `top` is new and has no default\n",
        ),
        (
            "    pub right: Int\n",
            "    pub right: Int\n    pub top: Int = 0\n",
            "",
        ),
        (
            "key: String) -> String\n",
            "key: String) -> String\n    fn size(self) -> Int\n",
            "Store: the method `size` is new: what implements the interface doesn't have it\n",
        ),
        (
            "key: String) -> String\n",
            "key: String) -> String\n    fn size(self) -> Int { 0 }\n",
            "",
        ),
        ("pub(out) const version = \"1\"\n", "", "version: is gone\n"),
        ("pub fn own(a: Int) -> Int { a }\n", "", ""),
        ("pub(out) use shapes.{Shape}\n", "", "Shape: is gone\n"),
        // The last release marked it `deprecated`.
        (
            "deprecated \"use area\"\npub(out) fn old_area(width: Int) -> Int { width }\n",
            "",
            "old_area: is gone\n",
        ),
        (
            "pub(out) fn area(width: Int, height: Int = 1) -> Int { width * height }\n",
            "",
            "area: is gone, and the last release didn't mark it `deprecated`",
        ),
    ];
    for (was, now, says) in cases {
        assert_eq!(LIB.matches(was).count(), 1, "{was}");
        repo.write("src/lib.kav", &LIB.replace(was, now));
        let (code, text) = repo.check(&[]);
        if says.is_empty() {
            assert_eq!((code, text.as_str()), (Some(0), same), "{was} → {now}");
        } else {
            assert_eq!(code, Some(1), "{was} → {now}: {text}");
            assert!(text.contains(&format!("✗ {says}")), "{says}: {text}");
            let end = "1 breaking change: they need version 2.0.0, and kavach.toml says 1.0.0\n";
            assert!(text.ends_with(end), "{was} → {now}: {text}");
        }
    }
}

#[test]
fn a_new_major_version_may_break() {
    let repo = Repo::new("major");
    repo.write("src/shapes.kav", &SHAPES.replace("| Dot", "| Dot | Star"));
    let (code, text) = repo.check(&[]);
    assert_eq!(code, Some(1), "{text}");
    let star = "✗ shapes.Shape: the variant `Star` is new, so a `match` may no longer cover every case\n    src/shapes.kav:1\n";
    assert!(text.contains(star), "{text}");
    repo.version("2.0.0");
    let (code, text) = repo.check(&[]);
    assert_eq!(code, Some(0), "{text}");
    let end = "1 breaking change, as version 2.0.0 may have after 1.0.0\n";
    assert!(text.ends_with(end), "{text}");

    // A function goes only after a release that marked it `deprecated`.
    repo.write("src/lib.kav", &LIB.replace("pub(out) fn area", "fn area"));
    let (code, text) = repo.check(&[]);
    assert_eq!(code, Some(1), "{text}");
    let end = "a function goes one release after it is marked `deprecated`\n";
    assert!(text.ends_with(end), "{text}");
}

#[test]
fn it_compares_with_any_version_git_has() {
    let repo = Repo::new("against");
    repo.write(
        "src/lib.kav",
        &LIB.replace("height: Int = 1", "height: Int"),
    );
    repo.git(&["commit", "-q", "-am", "Second"]);
    assert_eq!(repo.check(&["--against", "v1.0.0"]).0, Some(1));
    let (code, text) = repo.check(&["--against", "HEAD"]);
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = repo.check(&["--against", "v9"]);
    assert_eq!(code, Some(1));
    assert_eq!(
        text,
        "error: `v9` is no tag, branch or commit of this repository\n"
    );
    repo.git(&["tag", "-d", "v1.0.0"]);
    let (code, text) = repo.check(&[]);
    assert_eq!(code, Some(1));
    assert!(text.contains("no git tag to compare with"), "{text}");
    std::fs::rename(repo.0.join("src/lib.kav"), repo.0.join("src/main.kav")).unwrap();
    let (code, text) = repo.check(&[]);
    assert_eq!(code, Some(1));
    assert!(text.contains("this package has no src/lib.kav"), "{text}");
}
