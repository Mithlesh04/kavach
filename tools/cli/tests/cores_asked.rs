// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `KAVACH_CORES` that is no whole number of 1 or more stops a program
//! at its start, in the interpreter and in native code; `KAVACH_SERIAL`
//! wins over it (spec 4.9).

use std::process::{Command, Output};

#[test]
fn a_wrong_core_count_stops_the_program_at_its_start() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-cores-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("hello.kav");
    std::fs::write(&file, "print(\"ran\")\n").unwrap();
    for native in [false, true] {
        let run = |cores: &str, serial: bool| -> Output {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
            cmd.arg("run");
            if native {
                cmd.arg("--native");
            }
            cmd.arg(&file).env("KAVACH_CORES", cores);
            cmd.env_remove("KAVACH_SERIAL");
            if serial {
                cmd.env("KAVACH_SERIAL", "1");
            }
            cmd.output().unwrap()
        };
        for bad in ["0", "abc"] {
            let out = run(bad, false);
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "native {native}, {bad}: {err}");
            assert!(out.stdout.is_empty(), "native {native}, {bad}: it ran");
            let want = format!("error: KAVACH_CORES={bad}: ");
            assert!(err.contains(&want), "native {native}: {err}");
        }
        for (cores, serial) in [("abc", true), ("2", false)] {
            let out = run(cores, serial);
            let text = String::from_utf8_lossy(&out.stdout);
            assert_eq!(text, "ran\n", "native {native}, {cores}, serial {serial}");
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `KAVACH_SERIAL` wins over `KAVACH_CORES`, so `system.cores()` says 1,
/// in the interpreter and in native code (spec 4.9, 14.25).
#[test]
fn serial_wins_over_a_core_count() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-serial-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cores.kav");
    let src = "use std.system\n\nfn main() {\n    print(system.cores().logical)\n}\n";
    std::fs::write(&file, src).unwrap();
    for way in [&["run"][..], &["run", "--native"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(way)
            .arg(&file)
            .env("KAVACH_SERIAL", "1")
            .env("KAVACH_CORES", "2")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "1\n",
            "{way:?}: {err}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
