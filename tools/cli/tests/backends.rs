// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The two native backends must do the same (decisions 0005, 0018): a
//! program built with Cranelift, as `kavach build` does without LLVM's
//! tools, prints the same, stops the same and leaks the same nothing as
//! the one LLVM builds, also what its `drop`s print after a panic and
//! the whole report of a panic. `KNOWN` lists every difference left,
//! with its reason; a program in it that no longer differs fails the
//! test too, so the list stays true.
//!
//! The programs: every conformance test and example that compiles
//! natively. By default the test checks the chapters where the backends
//! do the most by hand (errors, memory, tasks) and one in eight of the
//! others; `KAVACH_BACKENDS_ALL=1` checks every one, and
//! `KAVACH_BACKENDS_ALL=2/3` the second of three parts.

#[allow(dead_code)]
mod common;
#[allow(dead_code)]
#[path = "common/programs.rs"]
mod programs;

use programs::{calls_vary, chosen, kav_files, part, remove_program, runnable, scratch, test_args};
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// The folders checked in full even by default.
const FOCUS: [&str; 3] = [
    "tests/conformance/05-errors/",
    "tests/conformance/06-memory/",
    "tests/conformance/09-concurrency/",
];

/// The programs the two backends still run differently, and why.
const KNOWN: &[(&str, &str)] = &[];

/// Builds the program at `path` with one backend as `exe` and runs it
/// with `args`, its input closed; or why it didn't build.
fn build_and_run(
    path: &Path,
    cranelift: bool,
    exe: &Path,
    args: &[String],
) -> Result<Output, String> {
    let mut build = Command::new(env!("CARGO_BIN_EXE_kavach"));
    build.env_remove("KAVACH_BACKEND");
    if cranelift {
        build.env("KAVACH_BACKEND", "cranelift");
    }
    let built = (build.arg("build").arg(path).arg("-o").arg(exe))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    if !built.status.success() {
        return Err(String::from_utf8_lossy(&built.stderr).into());
    }
    let ran = Command::new(exe)
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    remove_program(exe);
    Ok(ran)
}

/// Standard error, its lines sorted when tasks may print at the same
/// time, and without what differs from run to run: a stack overflow's
/// place, as each backend's frames differ in size (`panic_line`), and the
/// time an audit log's line starts with.
fn said(out: &Output) -> Vec<String> {
    let text = String::from_utf8_lossy(&out.stderr).replace("\r\n", "\n");
    let overflow = text.contains("stack overflow");
    let mut lines: Vec<String> = (text.lines())
        .filter(|l| !overflow || !l.starts_with("  "))
        .map(|l| match l.split_once(' ') {
            Some((time, rest)) if is_time(time) => rest.into(),
            _ => l.into(),
        })
        .collect();
    lines.sort();
    lines
}

/// Whether `word` is a moment as a log writes it: `2026-12-16T08:04:23Z`.
fn is_time(word: &str) -> bool {
    word.len() == 20 && word.ends_with('Z') && word.as_bytes()[10] == b'T'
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
) -> Option<(String, Option<String>)> {
    let name = path.strip_prefix(root).unwrap_or(path);
    let name = name.display().to_string().replace('\\', "/");
    if !chosen(&name, part, &FOCUS) {
        return None;
    }
    let src = fs::read_to_string(path).unwrap();
    let compiled = runnable(path, &src)?;
    kavach_pipeline::lower(&compiled, &[]).ok()?;
    let args = test_args(&src);
    let exe = |how: &str| out_dir.join(format!("p{n}-{how}{}", std::env::consts::EXE_SUFFIX));
    let llvm = build_and_run(path, false, &exe("llvm"), &args);
    let cranelift = build_and_run(path, true, &exe("cranelift"), &args);
    let (llvm, cranelift) = match (llvm, cranelift) {
        (Ok(l), Ok(c)) => (l, c),
        (l, c) => {
            let why = [("llvm", l.err()), ("cranelift", c.err())];
            let failed: Vec<String> = (why.iter())
                .filter_map(|(how, e)| Some(format!("{how}: {}", e.as_ref()?)))
                .collect();
            let found = format!("{name}: kavach build failed: {}", failed.join("; "));
            return Some((name, Some(found)));
        }
    };
    let same = llvm.stdout == cranelift.stdout
        && llvm.status.code() == cranelift.status.code()
        && (calls_vary(&name) || said(&llvm) == said(&cranelift));
    let show = |how: &str, o: &Output| {
        format!(
            "  {how}: exit {:?} stdout {:?} stderr {:?}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };
    let found = (!same).then(|| {
        let (l, c) = (show("llvm     ", &llvm), show("cranelift", &cranelift));
        format!("{name}\n{l}\n{c}")
    });
    Some((name, found))
}

#[test]
fn cranelift_and_llvm_builds_do_the_same() {
    let part = part("KAVACH_BACKENDS_ALL");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);
    let out_dir = scratch().join(format!("kavach-backends-{}", std::process::id()));
    // A working folder of its own, for the files programs write.
    let work = out_dir.join("work");
    fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let results = programs::each(&files, |n, path| check(n, path, &root, &out_dir, part));
    std::env::set_current_dir(home).unwrap();
    let _ = fs::remove_dir_all(&out_dir);
    let known = |name: &str| KNOWN.iter().any(|(k, _)| name.ends_with(k));
    let (mut built, mut wrong) = (0, Vec::new());
    for (name, found) in results.into_iter().flatten() {
        built += 1;
        match found {
            Some(_) if known(&name) => {}
            Some(found) => wrong.push(found),
            None if known(&name) => wrong.push(format!(
                "{name}: the backends do the same now: take it out of `KNOWN`"
            )),
            None => {}
        }
    }
    println!("{built} programs built with both backends");
    assert!(
        wrong.is_empty(),
        "{} programs:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // Guard against the selection silently shrinking.
    let least = match part {
        Some((_, 1)) => 1400,
        Some((_, n)) => 1400 * 4 / 5 / n as usize,
        None => 280,
    };
    assert!(built >= least, "only {built} programs built");
}

/// A function of 60 lists, `return`s and calls that may panic keeps its
/// heap locals in memory (`backend/llvm/src/leave.rs`): it still frees
/// each once, wherever it returns, fails or panics, and drops the last
/// made first. LLVM took minutes on such functions.
#[test]
fn a_function_of_many_values_frees_each_once() {
    let mut steps = String::new();
    for i in 0..60 {
        steps += &format!(
            "    let xs{i} = [n, {i}, n / (stop - {i})]
    if xs{i}[n % 3] == stop * 1000 {{ return xs{i} }}
    if n == 1000 + {i} {{ fail `no {{xs{i}.len()}}` }}
    const g{i} = Guard(n: {i})
    if n == {i} {{ return [g{i}.n, xs{i}.len()] }}
"
        );
    }
    let src = format!(
        "type Guard: Drop {{
    n: Int

    fn drop(self) uses Console {{
        if self.n % 20 < 2 {{ print(`freed {{self.n}}`) }}
    }}
}}

fn big(n: Int, stop: Int) -> [Int] ! String uses Console {{
{steps}    [n]
}}

fn main() {{
    for n in [0, 40, 59, 500, 1000, 1043] {{
        print(big(n, 900) catch e => [e.len()])
    }}
    const t = spawn big(400, 35)
    print(t.wait() catch _ => [0])
}}
"
    );
    let dir = scratch().join(format!("kavach-many-values-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("many.kav");
    fs::write(&path, src).unwrap();
    let exe = |how: &str| dir.join(format!("{how}{}", std::env::consts::EXE_SUFFIX));
    let llvm = build_and_run(&path, false, &exe("llvm"), &[]).unwrap();
    let cranelift = build_and_run(&path, true, &exe("cranelift"), &[]).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let out = String::from_utf8_lossy(&llvm.stdout);
    assert!(out.contains("[40, 3]\nfreed"), "{out}");
    assert!(out.ends_with("freed 1\nfreed 0\n[0]\n"), "{out}");
    assert_eq!(out, String::from_utf8_lossy(&cranelift.stdout));
    assert_eq!(said(&llvm), said(&cranelift));
    assert_eq!(llvm.status.code(), Some(0), "{:?}", said(&llvm));
}

/// A function of many returns and heap locals, not so many that they are
/// kept in memory: past the first returns, each jumps to one exit block
/// (`backend/llvm/src/leave.rs`), also from inside `for` loops, whose
/// variable borrows its item or owns it, and so does `main`. Each local is
/// still freed once, and dropped the last made first.
#[test]
fn many_returns_through_one_exit_free_each_once() {
    let mut steps = String::new();
    let mut mains = String::new();
    for i in 0..12 {
        steps += &format!(
            "    let xs{i} = [n, {i}]
    if n == {i} {{ return `{{xs{i}.len() + {i}}}` }}
    const g{i} = Guard(n: {i})
    if n == 100 + {i} {{ return `g{{g{i}.n}}` }}
"
        );
        mains += &format!("    let m{i} = [{i}]\n    if words.len() == 50 + {i} {{ return }}\n");
    }
    let src = format!(
        "type Guard: Drop {{
    n: Int

    fn drop(self) uses Console {{
        if self.n % 5 == 0 {{ print(`freed {{self.n}}`) }}
    }}
}}

fn some(n: Int, words: [String]) -> String uses Console {{
{steps}    for w in words {{
        if w.len() == n - 20 {{ return \"found\" }}
    }}
    for w in words {{
        if w.len() == n - 10 {{ return w }}
    }}
    \"none\"
}}

fn main() {{
    const words = [\"Anna\", \"muffin\", \"soda\", \"日本語\"]
    for n in [0, 11, 104, 4, 6, 24, 14, 16, 50] {{
        print(some(n, words))
    }}
{mains}    print(m0.len() + m11.len())
}}
"
    );
    let dir = scratch().join(format!("kavach-one-exit-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("exits.kav");
    fs::write(&path, src).unwrap();
    let exe = |how: &str| dir.join(format!("{how}{}", std::env::consts::EXE_SUFFIX));
    let llvm = build_and_run(&path, false, &exe("llvm"), &[]).unwrap();
    let cranelift = build_and_run(&path, true, &exe("cranelift"), &[]).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let out = String::from_utf8_lossy(&llvm.stdout);
    let all = "freed 10\nfreed 5\nfreed 0\n";
    let expected = format!(
        "2\n{all}13\nfreed 0\ng4\nfreed 0\n6\nfreed 5\nfreed 0\n8\n{all}found\n{all}Anna\n{all}muffin\n{all}none\n2\n"
    );
    assert_eq!(out, expected);
    assert_eq!(out, String::from_utf8_lossy(&cranelift.stdout));
    assert_eq!(said(&llvm), said(&cranelift));
    assert_eq!(llvm.status.code(), Some(0), "{:?}", said(&llvm));
}

/// A large program is compiled in parts, all at the same time
/// (`backend/llvm/src/parts.rs`): its calls between the parts, a small
/// function copied into each part, and the list of calls a panic prints
/// across the parts, are the same as Cranelift's. The small function is
/// named as a C library function the runtime calls, `write`, which must
/// not take its place.
#[test]
fn a_program_in_parts_does_the_same() {
    let mut src = String::from(
        "fn write(n: Int) -> Int {\n    n % 7\n}\n\nfn last(n: Int) -> Int {\n    const xs = [1, 2]\n    xs[n]\n}\n",
    );
    for j in 0..60 {
        src += &format!("\nfn f{j}(n: Int) -> Int {{\n    let total = 0\n");
        for i in 0..80 {
            src +=
                &format!("    let x{i} = [n, {i}, write(n + {i})]\n    total += x{i}[{i} % 3]\n");
        }
        let next = if j == 59 {
            "last(n)".to_string()
        } else {
            format!("f{}(n)", j + 1)
        };
        src += &format!("    total + {next}\n}}\n");
    }
    src += "\nfn main() {\n    print(f0(1))\n    print(f0(5))\n}\n";
    let dir = scratch().join(format!("kavach-in-parts-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("parts.kav");
    fs::write(&path, src).unwrap();
    let exe = |how: &str| dir.join(format!("{how}{}", std::env::consts::EXE_SUFFIX));
    let llvm = build_and_run(&path, false, &exe("llvm"), &[]).unwrap();
    let cranelift = build_and_run(&path, true, &exe("cranelift"), &[]).unwrap();
    let _ = fs::remove_dir_all(&dir);
    let out = String::from_utf8_lossy(&llvm.stdout);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert_eq!(out, String::from_utf8_lossy(&cranelift.stdout));
    assert_eq!(said(&llvm), said(&cranelift));
    assert_ne!(llvm.status.code(), Some(0));
}
