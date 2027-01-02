// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the test targets that run many programs natively share
//! (`native.rs`, `passes_off.rs`, `backends.rs`): finding the programs, which of them
//! run, their arguments, how a program stopped (a panic, or an error and
//! its trace), and running a check on each
//! program, several at once. A module of its own (`#[path]`), so the
//! targets that don't run programs this way don't see it unused.

use kavach_driver::Options;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};

/// Every program under `dir`. A project folder (with `kavach.toml` and
/// `src/`) is one program: its `src/main.kav`, compiled with the other
/// files of `src/`.
pub fn kav_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.join("kavach.toml").is_file() && dir.join("src").is_dir() {
        out.push(dir.join("src").join("main.kav"));
        return;
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            kav_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}

/// Where these targets build: Cargo's folder for a test's own files, on
/// the build drive, not the system's temp folder, where a run that was
/// stopped left gigabytes of programs behind on C: (2026-11-22).
pub fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

/// Deletes the built program `exe` and its symbol file (spec 10.5), 8 MB
/// each on Windows: kept until the end, thousands of them took 20 GB.
pub fn remove_program(exe: &Path) {
    let _ = fs::remove_file(exe);
    let _ = fs::remove_file(exe.with_extension("pdb"));
    let mut symbols = exe.as_os_str().to_owned();
    symbols.push(".debug");
    let _ = fs::remove_file(symbols);
}

/// The program at `path`, checked, when it is one the interpreter runs
/// (not a compile-error test or a test of `kavach test`).
pub fn runnable(path: &Path, src: &str) -> Option<kavach_driver::Compiled> {
    if src.contains("// expect compile error") || src.contains("// expect test") {
        return None;
    }
    // Tagged literals checked too, as `kavach` checks them (spec 10.15).
    let mut compiled = kavach_pipeline::check(path, src, Options::default());
    if compiled.has_errors() {
        return None;
    }
    // Made ready to run, as `kavach run` does.
    compiled.grow_in_place();
    Some(compiled)
}

/// The first line of a panic or of `main`'s error, and the line number
/// a panic gives, without the path (which differs only in how it is
/// written). An error's trace is printed by `kavach run` only (spec 5.8).
pub fn panic_line(stderr: &str) -> Option<(&str, Option<&str>)> {
    let mut lines = stderr.lines();
    let first = lines.find(|l| l.starts_with("panic:") || l.starts_with("error:"))?;
    let at = lines
        .next()
        .filter(|l| first.starts_with("panic:") && l.trim_start().starts_with("at "))
        .and_then(|l| l.rsplit(':').next());
    // Out of stack, the line is wherever the stack ran out: in a mutual
    // recursion, either function, as each mode's frames differ in size.
    let at = at.filter(|_| !first.contains("stack overflow"));
    Some((first, at))
}

/// Programs whose panics aren't compared, only their output and exit
/// code. Crossed `update`s panic natively only when two tasks' `update`s
/// overlap, which the interpreter's turns never do, and either task's may
/// (spec 6.2, decision 0153). The program writes no call of a `drop`, so
/// what led to one that panics is listed differently (spec 5.6).
const CALLS_VARY: &[&str] = &[
    "06-memory/crossed-updates-never-wait-for-ever.kav",
    "06-memory/a-shared-shown-inside-a-crossed-update-never-waits-for-ever.kav",
    "06-memory/a-drop-that-panics-leaves-the-others-to-run.kav",
];

/// Whether the program named `name` is one of those.
pub fn calls_vary(name: &str) -> bool {
    let name = name.replace('\\', "/");
    CALLS_VARY.iter().any(|n| name.ends_with(n))
}

/// Whether a native run stopped as the interpreter did: the same panic
/// or error line (`panic_line`), the same panics with the same calls
/// (`panics`), and the same error trace, which an executable from
/// `kavach build` never prints (spec 5.8).
pub fn stops_alike(native: &str, interpreter: &str, built: bool) -> bool {
    let want = if built {
        Vec::new()
    } else {
        error_trace(interpreter)
    };
    panic_line(native) == panic_line(interpreter)
        && panics(native) == panics(interpreter)
        && error_trace(native) == want
}

/// What `kavach run` printed, without the values of a failed contract
/// (spec 7.4), which an executable from `kavach build` never prints, nor
/// code a GPU runs: it printed the rest of the line in `native`.
pub fn without_values(interpreter: &str, native: &str) -> String {
    let rules: Vec<&str> = (native.lines())
        .filter(|l| l.starts_with("panic: contract failed: "))
        .collect();
    let plain = |l: &str| {
        let rest = |r: &&&str| (l.strip_prefix(**r)).is_some_and(|v| v.starts_with(" ("));
        let rule = rules.iter().find(rest).copied();
        format!("{}\n", rule.unwrap_or(l))
    };
    interpreter.lines().map(plain).collect()
}

/// Every panic printed, each with its place and the calls that led to it
/// (spec 5.6), their files without the folders: in any order, as tasks
/// may panic at the same time. Out of stack, only its message: how deep
/// it got, and where, depends on the size of each mode's frames. Nor the
/// library's own line (`  inside …`): native code does the work of some
/// library functions itself, as a draw's, and has no line of theirs.
pub fn panics(stderr: &str) -> Vec<Vec<String>> {
    let mut lines = stderr.lines().peekable();
    let mut found = Vec::new();
    while let Some(line) = lines.next() {
        if !line.starts_with("panic:") {
            continue;
        }
        let mut panic = vec![line.to_string()];
        while let Some(at) = lines.next_if(|l| l.starts_with("  ")) {
            let file = at.rfind(['/', '\\']).filter(|_| at.starts_with("  at "));
            let at = file.map_or(at.to_string(), |i| format!("  at {}", &at[i + 1..]));
            if !line.contains("stack overflow") && !at.starts_with("  inside ") {
                panic.push(at);
            }
        }
        found.push(panic);
    }
    found.sort();
    found
}

/// The places of the error trace under `main`'s error, each its file's
/// name and line, without the folders (written differently by each mode).
fn error_trace(stderr: &str) -> Vec<&str> {
    let mut lines = stderr.lines().skip_while(|l| !l.starts_with("error:"));
    lines.next();
    lines
        .map_while(|l| l.strip_prefix("  at "))
        .map(|at| at.rsplit(['/', '\\']).next().unwrap_or(at))
        .collect()
}

/// The arguments a test's `// args:` header gives the program.
pub fn test_args(src: &str) -> Vec<String> {
    src.lines()
        .find_map(|l| l.strip_prefix("// args: "))
        .map_or(Vec::new(), |w| {
            w.split_whitespace().map(String::from).collect()
        })
}

/// Which part environment variable `var` asks for: `1` is every program,
/// `k/n` the `k`th of `n` parts; `None`, the default selection.
pub fn part(var: &str) -> Option<(u64, u64)> {
    let v = std::env::var(var).ok()?;
    let (k, n) = v.split_once('/').unwrap_or((&v, "1"));
    let (k, n) = (k.trim().parse().ok()?, n.trim().parse().ok()?);
    (1..=n).contains(&k).then_some((k, n))
}

/// Whether the program named `name` (its path from the repository's
/// root, with `/`) is checked: those in its part, or by default those
/// in a `focus` folder and one in eight of the others.
pub fn chosen(name: &str, part: Option<(u64, u64)>, focus: &[&str]) -> bool {
    // FNV-1a, so the sample is the same on every machine and run.
    let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    match part {
        Some((k, n)) => hash % n == k - 1,
        None => focus.iter().any(|f| name.starts_with(f)) || hash % 8 == 0,
    }
}

/// How many programs are checked at once: at most 8, or
/// `KAVACH_TEST_WORKERS`. Each build runs its own linker, and 24 at once
/// took a shared 32 GB machine down to 0.5 GB free (2026-11-25).
pub fn workers() -> usize {
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::env::var("KAVACH_TEST_WORKERS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(cores.min(8))
}

/// How many programs that use a GPU are checked at once. Programs listing
/// the GPUs at the same moment wait for each other in the driver: on a
/// Windows laptop 4 take 1.6 s and 14 take 7, close to the 10 s after
/// which a program goes on without a GPU (spec 15.6).
const ON_GPU: usize = 4;

/// The GPU programs being checked now, and who waits to be one.
static GPU_TURNS: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

/// One of the `ON_GPU` places, given back when dropped, also by a check
/// that panics.
struct GpuTurn;

impl GpuTurn {
    /// A place for the program at `path`, waited for, if it may use a GPU:
    /// it names one, or is of the GPU chapter (a table's sums name none).
    fn of(path: &Path) -> Option<GpuTurn> {
        let chapter = path.components().any(|c| c.as_os_str() == "15-gpu");
        let uses = chapter || fs::read_to_string(path).is_ok_and(|src| src.contains("gpu"));
        uses.then(|| {
            let (now, freed) = &GPU_TURNS;
            let now = now.lock().unwrap_or_else(|e| e.into_inner());
            let full = |n: &mut usize| *n >= ON_GPU;
            let mut now = freed
                .wait_while(now, full)
                .unwrap_or_else(|e| e.into_inner());
            *now += 1;
            GpuTurn
        })
    }
}

impl Drop for GpuTurn {
    fn drop(&mut self) {
        *GPU_TURNS.0.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        GPU_TURNS.1.notify_one();
    }
}

/// `check(n, path)` for each of `files`, several at once (most of the
/// time goes to waiting for `kavach` and the linker), in the order of
/// `files`. Each worker has a large stack, as the interpreter runs deep
/// recursion in it; a program still running after a minute is named. At
/// most `ON_GPU` of them use a GPU.
pub fn each<T: Send>(files: &[PathBuf], check: impl Fn(usize, &Path) -> T + Sync) -> Vec<T> {
    let workers = workers();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    let running = crate::common::Running::new(workers);
    // The watch ends once every worker has, or one panicked.
    std::thread::scope(|outer| {
        outer.spawn(|| running.watch());
        let _finishing = running.finishing();
        std::thread::scope(|scope| {
            for w in 0..workers {
                let (next, results, running, check) = (&next, &results, &running, &check);
                std::thread::Builder::new()
                    .stack_size(256 * 1024 * 1024)
                    .spawn_scoped(scope, move || {
                        loop {
                            let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(path) = files.get(n) else {
                                break;
                            };
                            let _turn = GpuTurn::of(path);
                            running.set(w, Some(path.display().to_string()));
                            let checked = check(n, path);
                            running.set(w, None);
                            results.lock().unwrap().push((n, checked));
                        }
                    })
                    .unwrap();
            }
        });
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(n, _)| *n);
    results.into_iter().map(|(_, r)| r).collect()
}
