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

use programs::{kav_files, panic_line, runnable, test_args, without_values};
use std::path::Path;
use std::process::Command;

/// Programs using functions whose last bits may differ on the GPU (spec
/// 15.2): their output is the CPU's with `check` only, which compares
/// floats with `near`.
const LAST_BITS: &[&str] = &["gpu-fn-uses-angles-exp-and-ln.kav"];

/// A program with a multiply that a GPU may fuse with the add after it
/// (spec 15.2), as NVIDIA's do in `v * 0.99 + gain`: with `on`, its floats
/// are the CPU's by `near`, and all else it prints is the same.
const FUSED: &str = "gpu-fn-maps-a-list.kav";

/// Whether `got` is `want` but for `Float32`s that are `near` each other
/// (spec 14.2), as `check` compares them.
fn near_floats(got: &str, want: &str) -> bool {
    let in_number = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
    let rest = |s: &str| s.split(in_number).collect::<String>();
    let numbers = |s: &str| -> Vec<String> {
        (s.split(|c| !in_number(c)).filter(|n| !n.is_empty()))
            .map(String::from)
            .collect()
    };
    let near = |(a, b): (&String, &String)| match (a.parse(), b.parse()) {
        (Ok(x), Ok(y)) if a.contains('.') && b.contains('.') => {
            kavach_runtime_core::float32_near(x, y)
        }
        _ => a == b,
    };
    let (g, w) = (numbers(got), numbers(want));
    rest(got) == rest(want) && g.len() == w.len() && g.iter().zip(&w).all(near)
}

#[test]
fn only_the_last_digits_of_floats_may_differ() {
    let want = "[32.064423, 1.5]\n[2, 4]\n";
    for (got, alike) in [
        (want, true),
        ("[32.064426, 1.5]\n[2, 4]\n", true),
        ("[32.065, 1.5]\n[2, 4]\n", false),
        ("[32.064423, 1.5]\n[2, 5]\n", false),
        ("[32.064423]\n[2, 4]\n", false),
        ("[32.064423, 1.5]\n(2, 4)\n", false),
    ] {
        assert_eq!(near_floats(got, want), alike, "{got}");
    }
}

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
            (false, "on") if name.ends_with(FUSED) => near_floats(&stdout, &expected.stdout),
            _ => stdout == expected.stdout,
        };
        if !same
            || code != expected.exit_code
            || panic_line(&stderr) != panic_line(&without_values(&expected.stderr, &stderr))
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

/// Programs that list the GPUs at the same moment wait for each other in
/// the driver, so `each` holds them back.
#[test]
fn at_most_four_programs_use_a_gpu_at_once() {
    let mut files = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    kav_files(&root.join("tests/conformance/15-gpu"), &mut files);
    files.truncate(24);
    // How many are checked now, and the most there were.
    let now = std::sync::Mutex::new((0, 0));
    programs::each(&files, |_, _| {
        let change = |by: i32| {
            let mut n = now.lock().unwrap();
            n.0 += by;
            n.1 = n.1.max(n.0);
        };
        change(1);
        std::thread::sleep(std::time::Duration::from_millis(20));
        change(-1);
    });
    let most = now.lock().unwrap().1;
    assert!((1..=4).contains(&most), "{most} at once");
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
