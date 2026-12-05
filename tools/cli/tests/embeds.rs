// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Embedded files (spec 10.16): read when the program is compiled, so an
//! executable built from it runs in another folder, with the files gone,
//! and prints what the interpreter prints; with LLVM when it is there,
//! and with Cranelift.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MAIN: &str = "const logo = embed(\"assets/logo.bin\")

fn main() {
    print(logo)
    print(embed_text(\"assets/help.txt\"))
    const icons = embed_dir(\"assets/icons\")
    print(icons.keys())
    print(icons[\"menu/open.bin\"] ?? Bytes([]))
    print(logo.len() + Int(embed(\"assets/logo.bin\")[1]))
}
";

const WANT: &str =
    "Bytes(00ff7f)\nhelp text\n[\"close.bin\", \"menu/open.bin\"]\nBytes(0102)\n258\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-embeds-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(at: &Path, bytes: &[u8]) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    fs::write(at, bytes).unwrap();
}

fn run(dir: &Path, program: &Path, args: &[&str], vars: &[(&str, &str)]) -> Output {
    Command::new(program)
        .args(args)
        .envs(vars.iter().copied())
        .env("KAVACH_CHECK_LEAKS", "1")
        .current_dir(dir)
        .output()
        .unwrap()
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn a_built_program_holds_its_embedded_files() {
    let app = scratch("app");
    write(
        &app.join("kavach.toml"),
        b"[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
    );
    write(&app.join("src/main.kav"), MAIN.as_bytes());
    write(&app.join("assets/logo.bin"), &[0, 255, 127]);
    write(&app.join("assets/help.txt"), b"help text");
    write(&app.join("assets/icons/close.bin"), &[9]);
    write(&app.join("assets/icons/menu/open.bin"), &[1, 2]);
    write(&app.join("assets/icons/.DS_Store"), b"skipped");
    let kavach = Path::new(env!("CARGO_BIN_EXE_kavach"));
    for how in [&["run"][..], &["run", "--native"]] {
        let out = run(&app, kavach, how, &[]);
        assert_eq!(text(&out), WANT, "kavach {how:?}");
    }
    let elsewhere = scratch("elsewhere");
    let exe_name = format!("shop{}", std::env::consts::EXE_SUFFIX);
    for (name, vars) in [
        ("best", &[][..]),
        ("cranelift", &[("KAVACH_BACKEND", "cranelift")]),
    ] {
        let exe = elsewhere.join(name).join(&exe_name);
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        let out = run(&app, kavach, &["build", "-o", &exe.to_string_lossy()], vars);
        assert!(out.status.success(), "{name}: {}", text(&out));
    }
    // The files are gone, and the executables run from another folder.
    fs::remove_dir_all(app.join("assets")).unwrap();
    for name in ["best", "cranelift"] {
        let folder = elsewhere.join(name);
        let out = run(&folder, &folder.join(&exe_name), &[], &[]);
        assert_eq!(text(&out), WANT, "{name}");
    }
    // Without them, the program no longer compiles, and says which.
    let out = run(&app, kavach, &["build"], &[]);
    assert!(!out.status.success());
    assert!(
        text(&out).contains("there is no `assets/logo.bin`"),
        "{}",
        text(&out)
    );
    let _ = fs::remove_dir_all(&app);
    let _ = fs::remove_dir_all(&elsewhere);
}
