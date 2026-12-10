// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The differential test of the optimization passes: a program built
//! with the passes that only make it faster turned off
//! (`KAVACH_PASSES=none`, spec 10.11) must print the same, exit with the
//! same code and panic with the same message at the same line as built
//! with every pass. A difference is a pass that changed what a program
//! does. Out of stack, the line is ignored: inlining changes how big
//! each frame is, so the stack can run out in another function.
//!
//! The programs: every conformance test and example the interpreter
//! runs, and every benchmark in `benchmarks/<topic>/kavach/`. Each is
//! built twice, so all of them take long; by default the test checks
//! the control-flow and memory chapters (spec 4 and 6, where the passes
//! do the most), the loop benchmarks, and one in eight of the others,
//! chosen by a hash of the path, so the choice stays put as files come
//! and go. `KAVACH_PASSES_OFF_ALL=1` checks every one, and
//! `KAVACH_PASSES_OFF_ALL=2/3` the second of three parts, so a long run
//! can be split. With two workers on Windows (2026-11-29), the default
//! was 288 programs in 17 to 22 minutes, and half of all 745 in 62 minutes.
//! `none` turns off the speedups made during lowering too; the few with
//! no plain lowering stay on (`compiler/passes/README.md`).

// For `Running`, which `programs::each` uses; not its interpreter run.
#[allow(dead_code)]
mod common;
#[allow(dead_code)]
#[path = "common/programs.rs"]
mod programs;

use programs::{kav_files, panic_line, runnable, test_args};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The folders checked in full even by default.
const FOCUS: [&str; 3] = [
    "tests/conformance/04-control-flow/",
    "tests/conformance/06-memory/",
    "benchmarks/loops/kavach/",
];

/// Which part `KAVACH_PASSES_OFF_ALL` asks for: `1` is every program,
/// `k/n` the `k`th of `n` parts; `None`, the default selection.
fn part() -> Option<(u64, u64)> {
    let v = std::env::var("KAVACH_PASSES_OFF_ALL").ok()?;
    let (k, n) = v.split_once('/').unwrap_or((&v, "1"));
    let (k, n) = (k.trim().parse().ok()?, n.trim().parse().ok()?);
    (1..=n).contains(&k).then_some((k, n))
}

/// Whether the program named `name` (its path from the repository's
/// root, with `/`) is checked: those in its part, or by default those
/// in a focus folder and one in eight of the others.
fn chosen(name: &str, part: Option<(u64, u64)>) -> bool {
    // FNV-1a, so the sample is the same on every machine and run.
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    match part {
        Some((k, n)) => hash % n == k - 1,
        None => FOCUS.iter().any(|f| name.starts_with(f)) || hash % 8 == 0,
    }
}

/// What a program printed, with each time a benchmark measured
/// (`12 ms`) read as `_ ms`, as it differs from run to run.
fn without_times(stdout: &[u8]) -> String {
    let text = String::from_utf8_lossy(stdout);
    let words: Vec<&str> = text.split(' ').collect();
    let read = words.iter().enumerate().map(|(i, w)| {
        let timed = !w.is_empty()
            && w.bytes().all(|b| b.is_ascii_digit())
            && words.get(i + 1).is_some_and(|next| next.starts_with("ms"));
        if timed { "_" } else { w }
    });
    read.collect::<Vec<_>>().join(" ")
}

/// What one program printed, for the message when they differ.
fn said(how: &str, out: &Output) -> String {
    format!(
        "{how}: exit {:?} stdout {:?} stderr {:?}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Builds the program at `path` with `passes` (`None`: unset) as `exe`
/// and runs it with `args`, its input closed; or why it didn't build.
fn build_and_run(
    path: &Path,
    passes: Option<&str>,
    exe: &Path,
    args: &[String],
) -> Result<Output, String> {
    let mut build = Command::new(env!("CARGO_BIN_EXE_kavach"));
    build
        .env_remove("KAVACH_PASSES")
        .env_remove("KAVACH_SROA_ONLY");
    if let Some(p) = passes {
        build.env("KAVACH_PASSES", p);
    }
    let built = build
        .arg("build")
        .arg(path)
        .arg("-o")
        .arg(exe)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    if !built.status.success() {
        return Err(String::from_utf8_lossy(&built.stderr).into());
    }
    // Every `map` with a `gpu fn` on the CPU. A GPU may fuse a multiply
    // with an add (spec 15.2), and while it opens the first `map`s run on
    // the CPU, so the last digits `benchmarks/gpu/kavach/frames.kav`
    // printed changed with how many frames each build ran on the CPU.
    Ok(Command::new(exe)
        .env("KAVACH_CHECK_LEAKS", "1")
        .env("KAVACH_GPU", "off")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap())
}

/// Program `n` at `path` built both ways and compared: `None` when it
/// isn't chosen or doesn't build natively, else its name and how the two
/// runs differ.
fn check(
    n: usize,
    path: &Path,
    root: &Path,
    out_dir: &Path,
    part: Option<(u64, u64)>,
) -> Option<(String, Vec<String>)> {
    let name = path.strip_prefix(root).unwrap_or(path);
    let name = name.display().to_string().replace('\\', "/");
    if !chosen(&name, part) {
        return None;
    }
    let src = fs::read_to_string(path).unwrap();
    let compiled = runnable(path, &src)?;
    kavach_pipeline::lower(&compiled, &[]).ok()?;
    let args = test_args(&src);
    let exe = |how: &str| out_dir.join(format!("p{n}-{how}{}", std::env::consts::EXE_SUFFIX));
    let on = build_and_run(path, None, &exe("on"), &args);
    let off = build_and_run(path, Some("none"), &exe("off"), &args);
    let _ = fs::remove_file(exe("on"));
    let _ = fs::remove_file(exe("off"));
    let (on, off) = match (on, off) {
        (Ok(on), Ok(off)) => (on, off),
        (on, off) => {
            let why = [("passes on", on.err()), ("passes off", off.err())];
            let failed = why
                .iter()
                .filter_map(|(how, e)| Some(format!("{how}: {}", e.as_ref()?)));
            let failed: Vec<String> = failed.collect();
            let found = format!("{name}: kavach build failed: {}", failed.join("; "));
            return Some((name, vec![found]));
        }
    };
    let mut found = Vec::new();
    let stderr = |o: &Output| String::from_utf8_lossy(&o.stderr).to_string();
    for (how, out) in [("passes on", &on), ("passes off", &off)] {
        if stderr(out).contains("were not freed") {
            found.push(format!("{name} ({how}): leaked memory: {}", stderr(out)));
        }
    }
    let stdout = |o: &Output| {
        if name.starts_with("benchmarks/") {
            without_times(&o.stdout)
        } else {
            String::from_utf8_lossy(&o.stdout).into()
        }
    };
    if stdout(&on) != stdout(&off)
        || on.status.code() != off.status.code()
        || panic_line(&stderr(&on)) != panic_line(&stderr(&off))
    {
        found.push(format!(
            "{name}\n  {}\n  {}",
            said("passes on ", &on),
            said("passes off", &off)
        ));
    }
    Some((name, found))
}

#[test]
fn programs_do_the_same_with_the_passes_off() {
    let part = part();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files: Vec<PathBuf> = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);
    // Each benchmark's Kavach side; not `ai-writes/` (functions graded
    // by hidden tests, with no `main`) or `mistakes/` (wrong programs,
    // one of which never ends).
    let mut topics: Vec<PathBuf> = fs::read_dir(root.join("benchmarks"))
        .unwrap()
        .map(|e| e.unwrap().path().join("kavach"))
        .filter(|p| p.is_dir())
        .collect();
    topics.sort();
    for topic in &topics {
        kav_files(topic, &mut files);
    }
    // Cargo's folder for a test's own files, on the build drive.
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-passes-off-{}", std::process::id()));
    // A working folder of its own, for the files programs write.
    let work = out_dir.join("work");
    fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let results = programs::each(&files, |n, path| check(n, path, &root, &out_dir, part));
    std::env::set_current_dir(home).unwrap();
    let _ = fs::remove_dir_all(&out_dir);
    let (mut built, mut mismatches) = (Vec::new(), Vec::new());
    for (name, found) in results.into_iter().flatten() {
        built.push(name);
        mismatches.extend(found);
    }
    println!(
        "{} programs built with the passes on and off:\n  {}",
        built.len(),
        built.join("\n  ")
    );
    assert!(
        mismatches.is_empty(),
        "programs differ with the passes off:\n{}",
        mismatches.join("\n")
    );
    // Guard against the selection silently shrinking.
    // A part is a fifth smaller than its share at most.
    let least = match part {
        Some((_, 1)) => 1400,
        Some((_, n)) => 1400 * 4 / 5 / n as usize,
        None => 280,
    };
    assert!(built.len() >= least, "only {} programs built", built.len());
}
