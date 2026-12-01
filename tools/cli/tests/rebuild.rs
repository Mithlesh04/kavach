// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build` while the program it builds still runs: on Windows the
//! old file can't be overwritten while it runs (LNK1104), so the build
//! sets it aside first (`link.rs`, `set_aside`).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn build(dir: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .current_dir(dir)
        .env_remove("KAVACH_BACKEND")
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), said)
}

#[test]
fn a_program_rebuilds_while_it_runs() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-rebuild-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"app\"\n").unwrap();
    // It waits for a line, so it is still running during the second build.
    let main = "use std.io\n\nfn main() {\n    print(io.read_line() ?? \"\")\n}\n";
    std::fs::write(dir.join("src/main.kav"), main).unwrap();
    let (ok, said) = build(&dir);
    assert!(ok, "first build: {said}");

    let exe = dir
        .join(".kavach/bin")
        .join(format!("app{}", std::env::consts::EXE_SUFFIX));
    let mut running = Command::new(&exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (ok, said) = build(&dir);
    // Let the old program end before checking, so it never outlives the test.
    let _ = running.stdin.take().unwrap().write_all(b"bye\n");
    let _ = running.wait();
    assert!(ok, "a build while the program runs: {said}");
    assert!(exe.is_file(), "the new program is there");

    // A third build removes what the second set aside.
    let (ok, said) = build(&dir);
    assert!(ok, "third build: {said}");
    let left: Vec<String> = std::fs::read_dir(dir.join(".kavach/bin"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| f.contains(".old-"))
        .collect();
    assert!(left.is_empty(), "copies set aside are removed: {left:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
