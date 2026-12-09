// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Programs built for a board (spec 10.19, decision 0222): built for the
//! test board `tests/boards/lm3s6965`, run in QEMU, their output and exit
//! code compared with what each case says; and the `no_heap` profile's
//! errors, which need no emulator. A machine without `qemu-system-arm`
//! or Rust's `thumbv7m-none-eabi` runs only the errors, and says so.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TARGET: &str = "thumbv7m-none-eabi";

/// A project in its own folder that depends on the test board.
fn project(name: &str, main: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-board-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let board = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/boards/lm3s6965");
    let board = board.display().to_string().replace('\\', "/");
    let toml = format!(
        "[package]\nname = \"{name}\"\n\n[dependencies]\nlm3s6965 = {{ path = \"{board}\", unsafe = true }}\n\n[build]\nboard = \"lm3s6965\"\n"
    );
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("main.kav"), main).unwrap();
    dir
}

fn kavach(dir: &Path, args: &[&str], runtime: Option<&Path>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.args(args).current_dir(dir);
    if let Some(runtime) = runtime {
        cmd.env("KAVACH_BARE_RUNTIME", runtime);
    }
    cmd.output().unwrap()
}

/// `runtime/bare` built for the test board's processor, when this
/// machine has QEMU and the Rust target to build it; `None` with why not.
fn board_runtime() -> Result<PathBuf, String> {
    let qemu = Command::new("qemu-system-arm").arg("--version").output();
    if !qemu.is_ok_and(|o| o.status.success()) {
        return Err("no qemu-system-arm".into());
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare");
    let built = Command::new(env!("CARGO"))
        .args([
            "rustc",
            "-q",
            "-p",
            "kavach-runtime-bare",
            "--release",
            "--target",
            TARGET,
        ])
        .args(["--crate-type", "staticlib"])
        .env("CARGO_TARGET_DIR", &target_dir)
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "can't build runtime/bare for {TARGET} (`rustup target add {TARGET}`): {}",
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    Ok(target_dir
        .join(TARGET)
        .join("release/libkavach_runtime_bare.a"))
}

/// Each case: its name, the program, what it prints, and its exit code.
const RUNS: &[(&str, &str, &str, i32)] = &[
    (
        "printing",
        "fn main() {\n    let n: Int32 = 0\n    while n < 3 {\n        print(`tick {n}`)\n        n += 1\n    }\n    print(2.5)\n    print(true)\n    print('k')\n    print(Float32(0.1))\n    print(-7)\n    const big: UInt32 = 4000000000\n    print(big)\n}\n",
        "tick 0\ntick 1\ntick 2\n2.5\ntrue\nk\n0.1\n-7\n4000000000\n",
        0,
    ),
    (
        "panic-template",
        "fn half(x: Int) -> Int {\n    if x > 100 {\n        panic(`too big {x}`)\n    }\n    x / 2\n}\n\nfn main() {\n    print(half(40))\n    print(half(120))\n}\n",
        "20\npanic: too big 120\n  at main.kav:3\n",
        101,
    ),
    (
        "overflow",
        "fn bump(n: Int32) -> Int32 {\n    n + 1\n}\n\nfn main() {\n    let n: Int32 = 2147483646\n    for _ in 0..3 {\n        n = bump(n)\n        print(n)\n    }\n}\n",
        "2147483647\npanic: integer overflow: 2147483647 + 1 doesn't fit in Int32\n  at main.kav:2\n",
        101,
    ),
    (
        "contract",
        "fn root(x: Int) -> Int\n    require x >= 0\n{\n    x / 2\n}\n\nfn both(start: Int) {\n    print(root(start))\n    print(root(start - 9))\n}\n\nfn main() {\n    both(8)\n}\n",
        "4\npanic:",
        101,
    ),
    (
        "deep",
        "fn down(n: Int) -> Int {\n    if n == 0 {\n        return 0\n    }\n    down(n - 1) + 1\n}\n\nfn main() {\n    print(down(10))\n    print(down(100000000))\n}\n",
        "10\npanic: stack overflow: calls are nested too deeply (spec 3.8)\n",
        101,
    ),
];

#[test]
fn programs_run_on_the_board() {
    let runtime = match board_runtime() {
        Ok(path) => path,
        Err(why) => {
            eprintln!("not run here: {why}");
            return;
        }
    };
    let mut wrong = Vec::new();
    for (name, main, printed, code) in RUNS {
        let dir = project(name, main);
        let out = kavach(&dir, &["run", "main.kav"], Some(&runtime));
        let stdout = String::from_utf8_lossy(&out.stdout);
        if !stdout.starts_with(printed) || out.status.code() != Some(*code) {
            wrong.push(format!(
                "{name}: exit {:?}, printed {stdout:?}, want {printed:?} and {code}\n{}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each case: its name, the program, and what the error says.
const REFUSED: &[(&str, &str, &str)] = &[
    (
        "list",
        "fn main() {\n    const xs = [1, 2, 3]\n    print(xs.len())\n}\n",
        "a list without a limit",
    ),
    (
        "text",
        "fn main() {\n    const n = 4\n    const s = `n = {n}`\n    print(s)\n}\n",
        "text made while running",
    ),
    (
        "lambda",
        "fn main() {\n    const f = (x: Int) => x + 1\n    print(f(2))\n}\n",
        "function",
    ),
];

#[test]
fn what_needs_the_heap_is_refused_at_its_line() {
    let mut wrong = Vec::new();
    for (name, main, why) in REFUSED {
        let dir = project(&format!("refused-{name}"), main);
        let out = kavach(&dir, &["build", "main.kav"], None);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let at_line = stderr.contains("main.kav:2") || stderr.contains("main.kav:3");
        if out.status.code() != Some(1) || !stderr.contains(why) || !at_line {
            wrong.push(format!(
                "{name}: exit {:?}, said {stderr:?}, want {why:?}",
                out.status.code()
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_board_that_isnt_a_dependency_is_named() {
    let dir = project("missing", "fn main() {\n    print(1)\n}\n");
    let toml = "[package]\nname = \"missing\"\n\n[build]\nboard = \"nowhere\"\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let out = kavach(&dir, &["build", "main.kav"], None);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("`nowhere`, which isn't a dependency"),
        "{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
