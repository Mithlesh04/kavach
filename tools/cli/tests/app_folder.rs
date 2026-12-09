// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.folder()` (spec 14.30): the folder the running program comes
//! from. Under `kavach run` and `run --native` it is the package's root,
//! the folder with `kavach.toml`, wherever the program is started from;
//! a built program's is its executable's folder, started from another.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MAIN: &str = "use std.app

fn main() uses Env {
    print(app.folder())
}
";

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-app-folder-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, program: &Path, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr)
}

/// The folder a program printed, checked to be absolute with no
/// separator at its end, as the system names it.
fn printed(out: &Output) -> PathBuf {
    let line = String::from_utf8_lossy(&out.stdout).trim_end().to_string();
    assert!(
        Path::new(&line).is_absolute() && !line.ends_with(['/', '\\']),
        "{}",
        text(out)
    );
    fs::canonicalize(&line).unwrap()
}

#[test]
fn the_folder_is_the_package_root_or_the_executables() {
    let game = scratch("game");
    let src = game.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        game.join("kavach.toml"),
        "[package]\nname = \"game\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
    )
    .unwrap();
    fs::write(src.join("main.kav"), MAIN).unwrap();
    let root = fs::canonicalize(&game).unwrap();
    let kavach = Path::new(env!("CARGO_BIN_EXE_kavach"));
    for (at, args) in [
        (&game, &["run"][..]),
        (&game, &["run", "--native"]),
        (&src, &["run", "main.kav"]),
        (&src, &["run", "--native", "main.kav"]),
    ] {
        let out = run(at, kavach, args);
        assert!(out.status.success(), "{args:?}: {}", text(&out));
        assert_eq!(printed(&out), root, "{args:?} in {}", at.display());
    }
    // Built, then started from another folder: the executable's own.
    let shipped = scratch("shipped").join("bin");
    fs::create_dir_all(&shipped).unwrap();
    let exe = shipped.join(format!("game{}", std::env::consts::EXE_SUFFIX));
    let out = run(&game, kavach, &["build", "-o", &exe.to_string_lossy()]);
    assert!(out.status.success(), "{}", text(&out));
    let out = run(&src, &exe, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(printed(&out), fs::canonicalize(&shipped).unwrap());
    let _ = fs::remove_dir_all(&game);
    let _ = fs::remove_dir_all(shipped.parent().unwrap());
}
