// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native code must behave exactly like the interpreter (decision 0014).
//! For every conformance test and example the native compiler supports,
//! `kavach run --native` and the executable from `kavach build` must print
//! the same output, exit with the same code, and panic with the same
//! message at the same line.

mod common;
#[path = "common/programs.rs"]
mod programs;

use programs::{kav_files, runnable, stops_alike, test_args};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Programs whose panics depend on timing, so only their output and exit
/// code are compared: crossed `update`s panic natively only when two
/// tasks' `update`s overlap, which the interpreter's turns never do
/// (spec 6.2, decision 0153).
const TIMED: &[&str] = &[
    "06-memory/crossed-updates-never-wait-for-ever.kav",
    "06-memory/a-shared-shown-inside-a-crossed-update-never-waits-for-ever.kav",
];

/// Programs whose spawned task panics and frees what it held, running its
/// `drop`s (decision 0160): LLVM builds and the interpreter do, Cranelift's
/// code doesn't yet, so their `run --native` isn't compared.
const FREES_ON_PANIC: &[&str] = &[
    "06-memory/drop-runs-as-a-panic-unwinds.kav",
    "06-memory/a-drop-that-panics-while-unwinding-ends-the-program.kav",
    "09-concurrency/a-panicking-task-frees-what-it-held.kav",
];

/// What checking one program found: `None` when the native compiler
/// doesn't support it, else its name and how its native runs differ
/// from the interpreter.
type Checked = Option<(String, Vec<String>)>;

/// Runs program `n` at `path` in the interpreter, with `run --native` and
/// as an executable from `kavach build`, and compares them.
fn check(n: usize, path: &Path, root: &Path, out_dir: &Path) -> Checked {
    let src = fs::read_to_string(path).unwrap();
    let compiled = runnable(path, &src)?;
    let name = path
        .strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string();
    // Every program the interpreter runs must build natively too: a gap
    // fails here instead of being skipped unnoticed.
    if let Err(gap) = kavach_pipeline::lower(&compiled, &[]) {
        return Some((
            name.clone(),
            vec![format!(
                "{name}: native code doesn't support {} yet (line {})",
                gap.feature, gap.line
            )],
        ));
    }
    let mut mismatches = Vec::new();
    let args = test_args(&src);
    let expected = common::interpret(&compiled, path, &src, &args);
    let jit = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(["run", "--native"])
        .arg(path)
        .args(&args)
        .output()
        .unwrap();
    let exe = out_dir.join(format!("p{n}{}", std::env::consts::EXE_SUFFIX));
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .arg(path)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    if !built.status.success() {
        mismatches.push(format!(
            "{name}: kavach build failed: {}",
            String::from_utf8_lossy(&built.stderr)
        ));
        return Some((name, mismatches));
    }
    let executable = Command::new(&exe)
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(&args)
        .output()
        .unwrap();
    let frees = FREES_ON_PANIC
        .iter()
        .any(|t| name.replace('\\', "/").ends_with(t));
    for (how, native) in [("run --native", jit), ("build", executable)] {
        if frees && how == "run --native" {
            continue;
        }
        let stdout = String::from_utf8_lossy(&native.stdout);
        let stderr = String::from_utf8_lossy(&native.stderr);
        let code = native.status.code().unwrap_or(-1);
        if stderr.contains("were not freed") {
            mismatches.push(format!(
                "{name} ({how}): reference counting leaked memory: {stderr}"
            ));
        }
        // A `Shared` value left alive is reported as a cycle's (spec
        // 6.2); only a test of that report expects one.
        if stderr.contains("leak: ") && !expected.stderr.contains("leak: ") {
            mismatches.push(format!("{name} ({how}): a `Shared` value leaked: {stderr}"));
        }
        let timed = TIMED.iter().any(|t| name.replace('\\', "/").ends_with(t));
        if stdout != expected.stdout
            || code != expected.exit_code
            || (!timed && !stops_alike(&stderr, &expected.stderr, how == "build"))
        {
            mismatches.push(format!(
                "{name} ({how})\n  interpreter: exit {} stdout {:?} stderr {:?}\n  native:      exit {code} stdout {stdout:?} stderr {stderr:?}",
                expected.exit_code, expected.stdout, expected.stderr
            ));
        }
    }
    Some((name, mismatches))
}

#[test]
fn native_code_matches_the_interpreter() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);

    let out_dir = scratch().join(format!("kavach-native-test-{}", std::process::id()));
    // A working folder of its own: the conformance suite runs the same
    // programs at the same time, and two runs of a program that writes
    // `kavach-test-bytes.bin` would remove each other's file.
    let work = out_dir.join("work");
    fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let results = programs::each(&files, |n, path| check(n, path, &root, &out_dir));
    let (mut supported, mut mismatches) = (Vec::new(), Vec::new());
    for (name, found) in results.into_iter().flatten() {
        supported.push(name);
        mismatches.extend(found);
    }
    std::env::set_current_dir(home).unwrap();
    let _ = fs::remove_dir_all(&out_dir);
    let list = supported.join("\n  ");
    println!("{} programs compile natively:\n  {list}", supported.len());
    assert!(
        mismatches.is_empty(),
        "native code differs from the interpreter:\n{}",
        mismatches.join("\n")
    );
    // Guard against the native subset silently shrinking.
    assert!(
        supported.len() >= 1380,
        "only {} programs compile natively: {supported:?}",
        supported.len()
    );
}

/// The programs with inline unions and arms on interface values (spec
/// 2.6, 2.15), which `kavach build` must build with LLVM itself: it uses
/// Cranelift when LLVM can't, so the test above passes either way.
const INLINE_UNIONS: &[&str] = &[
    "02-types/an-inline-union-holds-any-of-its-members.kav",
    "02-types/an-inline-union-fits-a-wider-one.kav",
    "02-types/a-type-name-for-an-inline-union.kav",
    "02-types/none-in-an-inline-union-makes-it-optional.kav",
    "02-types/inline-union-values-compare-by-member-and-value.kav",
    "02-types/inline-unions-write-and-read-json.kav",
    "02-types/json-that-fits-no-member-is-a-problem.kav",
    "02-types/an-inline-union-can-be-a-key.kav",
    "02-types/an-arm-takes-several-members.kav",
    "02-types/is-narrows-an-inline-union.kav",
    "02-types/is-takes-several-members.kav",
    "02-types/is-checks-an-interface-value.kav",
    "02-types/a-match-checks-the-type-an-interface-value-holds.kav",
    "14-standard-library/type-of-an-inline-union-gives-its-member.kav",
];

/// Each of `INLINE_UNIONS` built by LLVM (`KAVACH_LLVM_IR=1` prints the
/// IR it builds, or why it doesn't), then checked as above. Not run when
/// LLVM's tools aren't installed.
#[test]
fn inline_unions_build_with_llvm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files: Vec<PathBuf> = (INLINE_UNIONS.iter())
        .map(|f| root.join("tests/conformance").join(f))
        .collect();
    let out_dir = scratch().join(format!("kavach-llvm-unions-{}", std::process::id()));
    fs::create_dir_all(&out_dir).unwrap();
    let found = programs::each(&files, |n, path| {
        let exe = out_dir.join(format!("llvm{n}{}", std::env::consts::EXE_SUFFIX));
        let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .env("KAVACH_LLVM_IR", "1")
            .arg("build")
            .arg(path)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&built.stderr);
        let not_for = said
            .lines()
            .find(|l| l.starts_with("LLVM backend: not for"));
        if !built.status.success() || not_for.is_some() {
            let why = not_for.map_or_else(|| said.to_string(), String::from);
            return Some(vec![format!("{}: {why}", path.display())]);
        }
        if !said.contains("define ") {
            return None;
        }
        let checked = check(n, path, &root, &out_dir);
        Some(checked.map_or_else(|| vec![format!("{}: doesn't run", path.display())], |c| c.1))
    });
    let _ = fs::remove_dir_all(&out_dir);
    if found.iter().any(Option::is_none) {
        println!("not run: LLVM's tools aren't installed");
        return;
    }
    let mismatches: Vec<String> = found.into_iter().flatten().flatten().collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// Every program the interpreter runs lowers to KIR: the gaps alone,
/// found in a minute without building anything. A type the checker left
/// out is one (compiler review, cheap fix 4): lowering never reads it as
/// `()`.
#[test]
fn every_program_lowers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);
    let gaps: Vec<String> = programs::each(&files, |_, path| {
        let src = fs::read_to_string(path).unwrap();
        let gap = kavach_pipeline::lower(&runnable(path, &src)?, &[]).err()?;
        let name = path.strip_prefix(&root).unwrap_or(path).display();
        Some(format!("{name}:{}: {}", gap.line, gap.feature))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(
        gaps.is_empty(),
        "native code doesn't lower:\n{}",
        gaps.join("\n")
    );
}

/// Big lists and maps stay fast in native code: reading an item or a key
/// used to copy the whole list or map, so this took half a minute. The
/// time counts compiling too, which a busy machine slows: 20 s.
#[test]
fn big_collections_are_not_copied() {
    let dir = scratch().join(format!("kavach-big-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("big.kav");
    let src = "let m: {Int: Int} = {:}\nlet items = []\nfor i in 0..200000 {\n    m[i] = i\n    items.push(i)\n}\nlet total = 0\nfor i in 0..200000 {\n    total += (m[i] ?? 0) + items[i]\n}\nprint(total)\n";
    fs::write(&path, src).unwrap();
    let start = std::time::Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["run", "--native"])
        .arg(&path)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "39999800000\n");
    assert!(start.elapsed() < std::time::Duration::from_secs(20));
}

/// A list passed on at its last use is moved, not shared, so changing it
/// doesn't copy it (`compiler/passes/src/moves.rs`). Without moves this
/// copied the whole list every round and took over a minute; 20 s leaves
/// room for compiling on a busy machine. A list that is still used
/// afterwards keeps its value (spec 6.1).
#[test]
fn last_use_moves_instead_of_copying() {
    let dir = scratch().join(format!("kavach-moves-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("moves.kav");
    let src = "fn add_one(items: [Int]) -> [Int] {\n    let copy = items\n    copy.push(1)\n    copy\n}\n\nlet xs = []\nfor _ in 0..100000 {\n    xs = add_one(xs)\n}\nprint(xs.len())\nconst original = [7]\nconst bigger = add_one(original)\nprint(`{original.len()} {bigger.len()}`)\n";
    fs::write(&path, src).unwrap();
    let start = std::time::Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(["run", "--native"])
        .arg(&path)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "100000\n1 2\n");
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(start.elapsed() < std::time::Duration::from_secs(20));
}

/// Ctrl+C and `SIGTERM` end a program as `cli.exit` does (spec 5.8,
/// decision 0062): what it printed comes out, and the exit code says
/// which signal it was. The program says it is running by writing a file.
#[cfg(unix)]
#[test]
fn a_stop_signal_ends_the_program_cleanly() {
    let dir = scratch().join(format!("kavach-stop-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let ready = dir.join("ready");
    let src = format!(
        "use std.fs\nuse std.time\n\nfn main() ! Error {{\n    print(\"started\")\n    try fs.write_text(\"{}\", \"yes\")\n    time.sleep(30.seconds)\n    print(\"never\")\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    let exe = dir.join("stop");
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let kavach = || Command::new(env!("CARGO_BIN_EXE_kavach"));
    let ways: [(&str, Command, &str, i32); 3] = [
        (
            "interpreted",
            {
                let mut c = kavach();
                c.arg("run").arg(&file);
                c
            },
            "TERM",
            143,
        ),
        (
            "native",
            {
                let mut c = kavach();
                c.args(["run", "--native"]).arg(&file);
                c
            },
            "INT",
            130,
        ),
        ("built", Command::new(&exe), "TERM", 143),
    ];
    for (name, mut cmd, signal, code) in ways {
        let _ = fs::remove_file(&ready);
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        while !ready.exists() && start.elapsed() < std::time::Duration::from_secs(60) {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let sent = Command::new("kill")
            .args(["-s", signal, &child.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success(), "{name}");
        let out = child.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(code), "{name}: {said}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "started\n",
            "{name}: {said}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Running out of memory is a panic (spec 5.6): exit code 101 and a
/// message, not an abort. The memory is capped with `ulimit -v` (above
/// the main task's 512 MB stack), so the list's growth meets the limit.
#[cfg(target_os = "linux")]
#[test]
fn running_out_of_memory_is_a_panic() {
    let dir = scratch().join(format!("kavach-oom-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    fs::write(
        &file,
        "fn main() {
    let xs: [Int] = []
    for i in 0..10_000_000_000 {
        xs.push(i)
    }
    print(xs.len())
}
",
    )
    .unwrap();
    let exe = dir.join("oom");
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let out = Command::new("sh")
        .arg("-c")
        .arg(format!("ulimit -v 1500000; exec {}", exe.display()))
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(101), "{said}");
    assert!(said.contains("panic: out of memory"), "{said}");
}

/// Serial ports (spec 14.18), on Linux, where a pseudo-terminal stands in
/// for a device: a Python helper holds the other end, answers `pong` to
/// `ping`, and the program prints what came back.
#[cfg(target_os = "linux")]
#[test]
fn a_serial_port_sends_and_receives() {
    let helper = r#"
import os, pty, select, time
master, slave = pty.openpty()
print(os.ttyname(slave), flush=True)
got = b''
end = time.time() + 30
while b'ping' not in got and time.time() < end:
    ready, _, _ = select.select([master], [], [], 0.1)
    if ready:
        got += os.read(master, 64)
os.write(master, b'pong')
time.sleep(2)
"#;
    let program = r#"use std.devices

fn main() ! Error uses Serial, Console {
    const port = try devices.open_serial("PATH", 9_600)
    try port.write("ping".bytes())
    let got = ""
    for _ in 0..5 {
        const part = try port.read(16)
        got = got + (part.text() ?? "?")
        if got.len() >= 4 {
            break
        }
    }
    port.close()
    print(got)
}
"#;
    for native in [false, true] {
        let mut side = Command::new("python3")
            .arg("-c")
            .arg(helper)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut path = String::new();
        let stdout = side.stdout.take().unwrap();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(stdout), &mut path).unwrap();
        let dir = scratch().join(format!("kavach-serial-{native}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("main.kav");
        fs::write(&file, program.replace("PATH", path.trim())).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native");
        }
        let out = cmd.arg(&file).output().unwrap();
        let _ = side.kill();
        let _ = side.wait();
        let _ = fs::remove_dir_all(&dir);
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "pong\n",
            "native {native}: {said}"
        );
    }
}

/// Where these tests build: Cargo's folder for a test's own files, on the
/// build drive, not the system's temp folder, where a run that was stopped
/// left gigabytes of programs behind on C: (2026-11-22).
fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}
