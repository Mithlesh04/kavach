// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach build` and `kavach build --release` (spec 7.4, 10.5, 12.7,
//! decision 0258): `kavach build` checks every contract; `--release`
//! checks the contracts `[build.release] contracts` asks for, `pub`
//! functions' by default, stops on a warning unless `warnings = "allow"`,
//! and writes the same symbol file beside the program.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// `share` breaks its own `require` when `people` is 0, and `pub`
/// `refund` breaks its own when `amount` is negative; which call is made
/// is the program's one argument.
const PROGRAM: &str = "use std.cli

fn share(total: Int, people: Int) -> Int
    require people > 0
{
    if people == 0 {
        return -1
    }
    total / people
}

pub fn refund(amount: Int) -> Int
    require amount >= 0
{
    amount
}

fn main() uses Env, Console {
    // Read while running, so the compiler can't see the broken call (7.7).
    const one = cli.args().len()
    if cli.args()[0] == \"share\" {
        print(share(90, one - 1))
    } else {
        print(refund(one - 6))
    }
}
";

/// A project `name` holding `program`, with `release` as its
/// `[build.release]` lines.
fn project(name: &str, program: &str, release: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-release-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml =
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[build.release]\n{release}");
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), program).unwrap();
    dir
}

/// `kavach build`, with `flags` before the file, in project `dir`.
fn build(dir: &Path, flags: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .args(flags)
        .current_dir(dir)
        .output()
        .unwrap()
}

/// The program `kavach build` wrote in project `dir`.
fn exe(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy();
    let name = name.split('-').nth(2).unwrap().to_string();
    dir.join(".kavach/bin")
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// What the program prints given `arg`, and its exit code.
fn run(dir: &Path, arg: &str) -> (String, i32) {
    let out = Command::new(exe(dir)).arg(arg).output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

fn built(out: &Output) {
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
}

/// Each build kind and `contracts` setting checks the contracts 7.4 says:
/// a broken contract panics (exit 101); one not checked lets the body run.
#[test]
fn each_build_checks_the_contracts_it_says() {
    let panics = (String::new(), 101);
    let share_runs = ("-1\n".to_string(), 0);
    let refund_runs = ("-5\n".to_string(), 0);
    for (setting, flags, share, refund) in [
        ("", &[][..], &panics, &panics),
        ("", &["--release"][..], &share_runs, &panics),
        (
            "contracts = \"public\"\n",
            &["--release"][..],
            &share_runs,
            &panics,
        ),
        (
            "contracts = \"all\"\n",
            &["--release"][..],
            &panics,
            &panics,
        ),
        (
            "contracts = \"none\"\n",
            &["--release"][..],
            &share_runs,
            &refund_runs,
        ),
        // `[build.release]` changes only a release build.
        ("contracts = \"none\"\n", &[][..], &panics, &panics),
    ] {
        let dir = project("bank", PROGRAM, setting);
        built(&build(&dir, flags));
        assert_eq!(&run(&dir, "share"), share, "{setting:?} {flags:?}: share");
        assert_eq!(
            &run(&dir, "refund"),
            refund,
            "{setting:?} {flags:?}: refund"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A warning stops `kavach build --release`, with exit code 1 and no
/// program, unless `warnings = "allow"`; `kavach build` goes on.
#[test]
fn a_warning_stops_a_release_build() {
    let warned = "fn main() {\n    const spare = 1\n    print(\"open\")\n}\n";
    let dir = project("shop", warned, "");
    let out = build(&dir, &["--release"]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{said}");
    assert!(said.contains("warning"), "{said}");
    assert!(
        said.contains("`kavach build --release` stops on warnings"),
        "{said}"
    );
    assert!(!exe(&dir).exists(), "a program was written");
    built(&build(&dir, &[]));
    assert_eq!(run(&dir, ""), ("open\n".to_string(), 0));
    let _ = std::fs::remove_dir_all(&dir);
    let dir = project("shop", warned, "warnings = \"allow\"\n");
    built(&build(&dir, &["--release"]));
    assert_eq!(run(&dir, ""), ("open\n".to_string(), 0));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A release build has its symbol file beside it, as every build does
/// (spec 10.5), and `kavach version` names `--release` among its options.
#[test]
fn a_release_build_has_its_symbols_and_says_so() {
    let dir = project("till", "fn main() {\n    print(\"ok\")\n}\n", "");
    built(&build(&dir, &["--release"]));
    let exe = exe(&dir);
    let symbols = match cfg!(windows) {
        true => exe.with_extension("pdb"),
        false => exe.with_file_name("till.debug"),
    };
    if cfg!(any(windows, target_os = "linux")) {
        assert!(symbols.is_file(), "no {}", symbols.display());
    }
    let version = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("version")
        .arg(&exe)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&version.stdout);
    assert!(said.contains("--release"), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}
