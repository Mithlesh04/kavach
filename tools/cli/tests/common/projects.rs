// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Small projects written to folders of their own, with spaces in their
//! names, for the tests of a project's layout and limits (spec 10.3,
//! 12.1).

// Each target uses its own part of this.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// A new, empty folder for the test `name`.
pub fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach project {name} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Writes a file, and the folders it is in.
pub fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The exit code, standard output and standard error of `kavach <args>`
/// in `dir`.
pub fn kavach(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let code = out.status.code().unwrap_or(-1);
    (code, text(&out.stdout), text(&out.stderr))
}

/// Where a project's files are: its `[layout]`, and what it means.
#[derive(Debug)]
pub struct Layout {
    pub toml: &'static str,
    /// The source folder and the tests folder, each ending in `/`; empty
    /// for the project's own folder.
    pub source: &'static str,
    pub main: &'static str,
    pub tests: &'static str,
}

/// A project named `shop` in the layout `l`, whose program prints 30: its
/// main file, a module in a folder, and that module's tests.
pub fn project(name: &str, l: &Layout) -> PathBuf {
    let dir = folder(name);
    let toml = format!("[package]\nname = \"shop\"\n\n{}", l.toml);
    write(&dir.join("kavach.toml"), &toml);
    write(
        &dir.join(l.main),
        "use billing.invoice.{total}\n\nfn main() {\n    print(total())\n}\n",
    );
    let billing = dir.join(l.source).join("billing");
    write(
        &billing.join("invoice.kav"),
        "fn price() -> Int {\n    15\n}\n\npub fn total() -> Int {\n    price() * 2\n}\n",
    );
    write(
        &billing.join("invoice.test.kav"),
        "test \"twice the price\" {\n    assert total() == price() + price()\n}\n",
    );
    dir
}
