// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The native runtime under a memory checker
//! (`docs/architecture/memcheck.md`). Conformance programs are built with
//! `kavach build` against the runtime library `KAVACH_RUNTIME_LIB` (one
//! built with a sanitizer, or with the `memcheck` feature for Valgrind)
//! and linked by `CC`, and each runs under `KAVACH_MEMCHECK_RUN` (a
//! checker's command, such as Valgrind's) or alone. A program fails when
//! the checker reports an error, it ends on a signal or runs out of time,
//! or it prints or exits other than the interpreter does.
//!
//! The programs: the chapters and files in `FOCUS` in full, and one in
//! `KAVACH_MEMCHECK_SAMPLE` (default 8) of the others, chosen by a hash
//! of the path so the choice stays put; with `KAVACH_MEMCHECK_ONLY`, only
//! those whose path from `tests/conformance/` starts with it; never those
//! `KAVACH_MEMCHECK_SKIP` names (paths, separated by spaces).
//!
//! Ignored by default, as it needs a checker: `scripts/memcheck.sh` runs
//! it in a Linux container.

mod common;
// Not `panic_line`: output and exit code are compared, as a checker's
// slower timing can move a timed panic (`native.rs`, `TIMED`).
#[allow(dead_code)]
#[path = "common/programs.rs"]
mod programs;

use programs::{kav_files, runnable, test_args};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Checked in full: memory, capabilities (agents and their journals),
/// concurrency, and the standard library's connections and servers,
/// which use the I/O event loop; and the program that once crashed at
/// exit with `malloc_consolidate(): unaligned fastbin chunk detected`.
const FOCUS: [&str; 11] = [
    "06-memory/",
    "08-capabilities/",
    "09-concurrency/",
    "14-standard-library/connections-",
    "14-standard-library/durable-",
    "14-standard-library/grpc-",
    "14-standard-library/http",
    "14-standard-library/net-",
    "14-standard-library/tcp-",
    "14-standard-library/udp-",
    "15-gpu/gpu-fn-uses-math.kav",
];

/// What a checker writes when it finds a memory or thread error:
/// AddressSanitizer, ThreadSanitizer, then Valgrind's kinds of error.
const ERRORS: [&str; 9] = [
    "ERROR: AddressSanitizer",
    "WARNING: ThreadSanitizer",
    "Invalid read",
    "Invalid write",
    "Invalid free",
    "Mismatched free",
    "uninitialised",
    "Syscall param",
    "Source and destination overlap",
];

/// What a checker, or the runtime's own leak check, writes when memory
/// was never freed.
const LEAKS: [&str; 3] = [
    "ERROR: LeakSanitizer",
    "definitely lost in",
    "were not freed",
];

/// The exit codes the checkers are told to use on a finding:
/// AddressSanitizer's, ThreadSanitizer's and Valgrind's.
const CHECKER_EXITS: [i32; 3] = [86, 66, 99];

fn chosen(name: &str) -> bool {
    let skip = std::env::var("KAVACH_MEMCHECK_SKIP").unwrap_or_default();
    if skip.split_whitespace().any(|s| s == name) {
        return false;
    }
    if let Ok(only) = std::env::var("KAVACH_MEMCHECK_ONLY")
        && !only.is_empty()
    {
        return name.starts_with(&only);
    }
    let sample = std::env::var("KAVACH_MEMCHECK_SAMPLE")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(8);
    // FNV-1a, so the sample is the same on every machine and run.
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    FOCUS.iter().any(|f| name.starts_with(f)) || hash % sample == 0
}

/// How long one program may run under the checker.
fn time_limit() -> Duration {
    let secs = std::env::var("KAVACH_MEMCHECK_TIMEOUT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    Duration::from_secs(secs)
}

/// Runs `cmd` with its output in `out.1` and `out.2`, killed after the
/// time limit: its exit code (`None` on a signal) and whether it ran out
/// of time.
fn run_limited(mut cmd: Command, out: &Path) -> (Option<i32>, bool, String, String) {
    let (stdout, stderr) = (out.with_extension("1"), out.with_extension("2"));
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(fs::File::create(&stdout).unwrap())
        .stderr(fs::File::create(&stderr).unwrap())
        .spawn()
        .unwrap();
    let start = Instant::now();
    let (status, late) = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break (status, false);
        }
        if start.elapsed() > time_limit() {
            let _ = child.kill();
            break (child.wait().unwrap(), true);
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let read = |p: &Path| String::from_utf8_lossy(&fs::read(p).unwrap_or_default()).into_owned();
    let said = (read(&stdout), read(&stderr));
    let _ = fs::remove_file(stdout);
    let _ = fs::remove_file(stderr);
    (status.code(), late, said.0, said.1)
}

/// Program `n` at `path` built and run under the checker: `None` when
/// it isn't chosen or doesn't build natively, else its name and what
/// the checker found.
fn check(n: usize, path: &Path, root: &Path, out_dir: &Path) -> Option<(String, Vec<String>)> {
    let name = path.strip_prefix(root).unwrap_or(path);
    let name = name.display().to_string().replace('\\', "/");
    if !chosen(&name) {
        return None;
    }
    let src = fs::read_to_string(path).unwrap();
    let compiled = runnable(path, &src)?;
    kavach_pipeline::lower(&compiled, &[]).ok()?;
    let args = test_args(&src);
    let exe = out_dir.join(format!("p{n}"));
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .arg(path)
        .arg("-o")
        .arg(&exe)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    if !built.status.success() {
        let why = String::from_utf8_lossy(&built.stderr);
        println!("FOUND {name}: kavach build failed");
        return Some((
            name.clone(),
            vec![format!("{name}: kavach build failed: {why}")],
        ));
    }
    let run = std::env::var("KAVACH_MEMCHECK_RUN").unwrap_or_default();
    let mut words = run.split_whitespace();
    let mut cmd = match words.next() {
        Some(checker) => {
            let mut cmd = Command::new(checker);
            cmd.args(words).arg(&exe);
            cmd
        }
        None => Command::new(&exe),
    };
    cmd.env("KAVACH_CHECK_LEAKS", "1").args(&args);
    let start = Instant::now();
    let (code, late, stdout, stderr) = run_limited(cmd, &exe);
    let _ = fs::remove_file(&exe);
    let secs = start.elapsed().as_secs_f32();
    let mut found = Vec::new();
    let error = ERRORS.iter().any(|r| stderr.contains(r));
    let leak = LEAKS.iter().any(|r| stderr.contains(r));
    let expected = common::interpret(&compiled, path, &src, &args);
    // What `main` held when a panic ended the program is never let go of
    // (spec 5.8): listed, not failed. A spawned task's panic frees what it
    // held (decision 0160), so a leak after one is found.
    let leak_after_panic = leak && !error && expected.exit_code == 101 && stderr.contains("panic:");
    if late {
        found.push(format!("{name}: still running after {secs:.0} s"));
    } else if (error || leak || code.is_none_or(|c| CHECKER_EXITS.contains(&c)))
        && !leak_after_panic
    {
        found.push(format!("{name}: exit {code:?}\n{stderr}"));
    } else {
        // A checker that reports a leak ends the program with its own
        // exit code in place of the panic's.
        let same_exit = code == Some(expected.exit_code)
            || (leak_after_panic && code.is_some_and(|c| CHECKER_EXITS.contains(&c)));
        if stdout != expected.stdout || !same_exit {
            found.push(format!(
                "{name}: differs from the interpreter\n  interpreter: exit {} stdout {:?}\n  checked:     exit {code:?} stdout {stdout:?} stderr {stderr:?}",
                expected.exit_code, expected.stdout
            ));
        }
    }
    let how = match (found.is_empty(), leak_after_panic) {
        (false, _) => "FOUND",
        (true, true) => "ok (leak after a panic)",
        (true, false) => "ok",
    };
    println!("{how} {name} ({secs:.1} s)");
    Some((name, found))
}

#[test]
#[ignore = "needs a checker; scripts/memcheck.sh runs it"]
fn programs_pass_the_memory_checker() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let mut files: Vec<PathBuf> = Vec::new();
    kav_files(&root, &mut files);
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-memcheck-{}", std::process::id()));
    // A working folder of its own, as in `native.rs`.
    let work = out_dir.join("work");
    fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let start = Instant::now();
    let results = programs::each(&files, |n, path| check(n, path, &root, &out_dir));
    std::env::set_current_dir(home).unwrap();
    let _ = fs::remove_dir_all(&out_dir);
    let (mut ran, mut found) = (0, Vec::new());
    for (_, f) in results.into_iter().flatten() {
        ran += 1;
        found.extend(f);
    }
    let mins = start.elapsed().as_secs() / 60;
    println!("{ran} programs run under the checker in {mins} min");
    assert!(ran > 0, "no program was chosen");
    assert!(
        found.is_empty(),
        "{} found:\n{}",
        found.len(),
        found.join("\n")
    );
}
