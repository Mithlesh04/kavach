// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code runs `spawn cores` tasks on every core, with either
//! backend (spec 9.8): tasks that compute take more processor time than
//! the clock on the wall shows, and every conformance test with
//! `spawn cores` prints what the interpreter prints when Cranelift builds
//! it, as `native.rs` checks for `run --native` and LLVM.

mod common;
// Not `panic_line`: output and exit code are compared, as timing may
// change which task panics first.
#[allow(dead_code)]
#[path = "common/programs.rs"]
mod programs;

use programs::{kav_files, runnable, test_args};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BUSY: &str = "use std.process
use std.time

fn work(seed: Int) -> Int {
    let total = 0
    for i in 0..ROUNDS {
        total = (total + i * seed) % 1000003
    }
    total
}

fn main() {
    const wall = time.monotonic_ms()
    const cpu = process.cpu_ms()
    let tasks: [Task<Int>] = []
    for seed in 1..5 {
        tasks.push(spawn cores work(seed))
    }
    let sum = 0
    for t in tasks {
        sum += t.wait() catch 0
    }
    print(`sum {sum}`)
    print(`cpu {process.cpu_ms() - cpu} wall {time.monotonic_ms() - wall}`)
}
";

const ROUNDS: i64 = 40_000_000;

/// What `BUSY` sums.
fn busy_sum() -> i64 {
    (1..5)
        .map(|seed| (0..ROUNDS).fold(0, |total, i| (total + i * seed) % 1000003))
        .sum()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-cores-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Builds `file` into `exe`, with `backend` when given.
fn build(file: &Path, exe: &Path, backend: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("build").arg(file).arg("-o").arg(exe);
    if let Some(b) = backend {
        cmd.env("KAVACH_BACKEND", b);
    }
    cmd.output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

#[test]
fn cores_tasks_compute_on_several_cores_in_native_code() {
    let dir = scratch("busy");
    let file = dir.join("busy.kav");
    std::fs::write(&file, BUSY.replace("ROUNDS", &ROUNDS.to_string())).unwrap();
    let mut ways = vec![(
        "run --native",
        Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(["run", "--native"])
            .arg(&file)
            .output()
            .unwrap(),
    )];
    for (name, backend) in [("cranelift", Some("cranelift")), ("best", None)] {
        let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        let built = build(&file, &exe, backend);
        assert!(built.status.success(), "{name}: {}", text(&built.stderr));
        ways.push((name, Command::new(&exe).output().unwrap()));
    }
    let several = std::thread::available_parallelism().map_or(1, |n| n.get()) >= 4;
    let want = format!("sum {}", busy_sum());
    for (name, out) in ways {
        let stdout = text(&out.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines.first(),
            Some(&want.as_str()),
            "{name}: {stdout}{}",
            text(&out.stderr)
        );
        let numbers: Vec<f64> = (lines.get(1).unwrap_or(&""))
            .split(' ')
            .filter_map(|w| w.parse().ok())
            .collect();
        let [cpu, wall] = numbers[..] else {
            panic!("{name}: {stdout}");
        };
        // Four tasks on four cores or more: about four times the wall
        // time; on one core, about the same.
        if several {
            assert!(cpu > 1.5 * wall, "{name}: only one core? {stdout}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Runs conformance test `path` built with Cranelift; a mismatch with
/// the interpreter, if any.
fn check(n: usize, path: &Path, dir: &Path) -> Option<String> {
    let src = std::fs::read_to_string(path).unwrap();
    let compiled = runnable(path, &src)?;
    let args = test_args(&src);
    let expected = common::interpret(&compiled, path, &src, &args);
    let exe = dir.join(format!("p{n}{}", std::env::consts::EXE_SUFFIX));
    let built = build(path, &exe, Some("cranelift"));
    let name = path.display();
    if !built.status.success() {
        return Some(format!("{name}: {}", text(&built.stderr)));
    }
    let ran = Command::new(&exe)
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(&args)
        .output()
        .unwrap();
    let (stdout, stderr) = (text(&ran.stdout), text(&ran.stderr));
    let code = ran.status.code().unwrap_or(-1);
    (stdout != expected.stdout || code != expected.exit_code || stderr.contains("not freed"))
        .then(|| {
            format!(
                "{name}\n  interpreter: exit {} {:?}\n  cranelift:   exit {code} {stdout:?} {stderr:?}",
                expected.exit_code, expected.stdout
            )
        })
}

#[test]
fn spawn_cores_tests_built_with_cranelift_match_the_interpreter() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    files.retain(|f| std::fs::read_to_string(f).is_ok_and(|s| s.contains("spawn cores")));
    assert!(files.len() >= 10, "{files:?}");
    let dir = scratch("conformance");
    // Programs that write files write them here.
    std::env::set_current_dir(&dir).unwrap();
    let found: Vec<String> = programs::each(&files, |n, path| check(n, path, &dir))
        .into_iter()
        .flatten()
        .collect();
    std::env::set_current_dir(&root).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(found.is_empty(), "{}", found.join("\n"));
}
