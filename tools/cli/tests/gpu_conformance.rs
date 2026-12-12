// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The GPU chapter's conformance programs (tests/conformance/15-gpu/)
//! in native code with the GPU forced on (`KAVACH_GPU=on`) and compared
//! with the CPU (`check`, spec 15.2): the interpreter's output, exit code
//! and panic, with no GPU work left to the CPU (`common/gpu.rs`).
//! `native.rs` runs them with the usual choice, which keeps their short
//! lists on the CPU.

mod common;
#[allow(dead_code)]
#[path = "common/programs.rs"]
mod programs;
#[path = "common/gpu.rs"]
mod reached;

use programs::{kav_files, panic_line, runnable, test_args};
use std::path::Path;
use std::process::Command;

/// Programs using functions whose last bits may differ on the GPU (spec
/// 15.2): their output is the CPU's with `check` only, which compares
/// floats with `near`.
const LAST_BITS: &[&str] = &["gpu-fn-uses-angles-exp-and-ln.kav"];

/// How program `path` runs natively with `KAVACH_GPU=on` and `check`,
/// against the interpreter: what differs.
fn check(path: &Path, root: &Path) -> Vec<String> {
    let src = std::fs::read_to_string(path).unwrap();
    let Some(compiled) = runnable(path, &src) else {
        return Vec::new();
    };
    let name = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    let args = test_args(&src);
    let expected = common::interpret(&compiled, path, &src, &args);
    let mut wrong = Vec::new();
    for mode in ["on", "check"] {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(["run", "--native"])
            .arg(path)
            .args(&args)
            .env_remove("KAVACH_FAKE_GPUS")
            .env("KAVACH_GPU", mode)
            .env("KAVACH_CHECK_LEAKS", "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let what = format!("{name} (KAVACH_GPU={mode})");
        let stderr = reached::checked(&what, String::from_utf8_lossy(&out.stderr).into());
        let code = out.status.code().unwrap_or(-1);
        // A GPU call doesn't wait for the GPU, so code after it may run
        // before its panic shows (spec 15.2, 15.7).
        let panics = expected.stderr.contains("panic:");
        let same = match (panics, mode) {
            (true, _) => stdout.starts_with(&expected.stdout),
            (false, "on") if LAST_BITS.iter().any(|f| name.ends_with(f)) => true,
            _ => stdout == expected.stdout,
        };
        if !same
            || code != expected.exit_code
            || panic_line(&stderr) != panic_line(&expected.stderr)
            || stderr.contains("were not freed")
        {
            wrong.push(format!(
                "{what}\n  interpreter: exit {} stdout {:?} stderr {:?}\n  native:      exit {code} stdout {stdout:?} stderr {stderr:?}",
                expected.exit_code, expected.stdout, expected.stderr
            ));
        }
    }
    wrong
}

#[test]
fn the_gpu_chapter_gives_the_cpus_results_on_the_gpu() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance/15-gpu"), &mut files);
    assert!(files.len() > 50, "found only {} programs", files.len());
    // A working folder of its own, for the files programs write.
    let work = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-conformance-{}", std::process::id()));
    std::fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let wrong: Vec<String> = programs::each(&files, |_, path| check(path, &root))
        .into_iter()
        .flatten()
        .collect();
    std::env::set_current_dir(home).unwrap();
    let _ = std::fs::remove_dir_all(&work);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
