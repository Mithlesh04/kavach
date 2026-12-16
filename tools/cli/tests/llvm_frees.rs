// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is read from a value before it is freed or changed stays what it
//! was, in code LLVM builds. LLVM may move a read past a free when the
//! backend tells it too much: `head(b).len()` gave 0, the length read
//! after the `Bytes` was let go. Random programs make, cut, read, change
//! and let go of `Bytes`, text, lists, dicts and sets, in functions
//! called several times, and print the same as the interpreter.
//!
//! `KAVACH_LLVM_FREES=5000` runs that many programs, `KAVACH_LLVM_SEED`
//! from another start. Not run when LLVM's tools aren't installed.

#[path = "llvm_frees/kinds.rs"]
mod kinds;

use kinds::{KINDS, Kind};
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// A small generator of numbers (splitmix64).
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) % n as u64) as usize
    }

    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}

/// `form` with each `X` as `x` and each `N` a small number, or the
/// function's `k` or the loop's `i`.
fn fill(r: &mut Random, form: &str, x: &str, names: &[&str]) -> String {
    let mut out = String::new();
    let bytes = form.as_bytes();
    for (at, c) in form.char_indices() {
        let alone = |i: usize| bytes.get(i).is_none_or(|b| !b.is_ascii_alphanumeric());
        let word = (at == 0 || alone(at - 1)) && alone(at + 1);
        match c {
            'X' if word => out += x,
            'N' if word => {
                let n = r.below(6).to_string();
                let all: Vec<&str> = names.iter().copied().chain([n.as_str()]).collect();
                out += all[r.below(all.len())];
            }
            c => out.push(c),
        }
    }
    out
}

/// A value of kind `k`: made, then turned up to three times.
fn value(r: &mut Random, k: &Kind, names: &[&str]) -> String {
    let form = r.pick(k.makes);
    let mut x = fill(r, form, "", names);
    for _ in 0..r.below(4) {
        let form = r.pick(k.turns);
        // A form that names its value twice reads it twice: kept short.
        if x.len() < 80 {
            x = fill(r, form, &x, names);
        }
    }
    x
}

/// Number `v`'s statements: a value made, read, changed and let go of.
fn statements(r: &mut Random, k: &Kind, v: usize) -> String {
    let read = |r: &mut Random, x: &str, names: &[&str]| {
        let form = r.pick(k.reads);
        fill(r, form, x, names)
    };
    let change = |r: &mut Random, x: &str, names: &[&str]| {
        let form = r.pick(k.changes);
        fill(r, form, x, names)
    };
    let (outer, inner): (&[&str], &[&str]) = (&["k"], &["k", "i"]);
    let (ty, a) = (k.ty, value(r, k, outer));
    let rounds = 2 + r.below(4);
    match r.below(6) {
        // Read and let go of at once.
        0 => {
            let b = value(r, k, outer);
            let (a, b) = (read(r, &a, outer), read(r, &b, outer));
            format!("    print({a}, {b})\n")
        }
        // Read, changed, and what was read used only after.
        1 => {
            let (n, c) = (
                read(r, &format!("v{v}"), outer),
                change(r, &format!("v{v}"), outer),
            );
            let after = read(r, &format!("v{v}"), outer);
            format!(
                "    let v{v}: {ty} = {a}\n    const n{v} = {n}\n    {c}\n    if k % 2 == 0 {{\n        print(n{v})\n    }}\n    print({after}, n{v})\n"
            )
        }
        // A new value each round.
        2 => {
            let b = value(r, k, inner);
            let n = read(r, &b, inner);
            format!(
                "    let t{v} = 0\n    for i in 0..{rounds} {{\n        t{v} += {n} + i\n    }}\n    print(t{v})\n"
            )
        }
        // Changed in place between two reads.
        3 => {
            let x = format!("v{v}");
            let (n, c, m) = (read(r, &x, inner), change(r, &x, inner), read(r, &x, inner));
            format!(
                "    let {x}: {ty} = {a}\n    let t{v} = 0\n    for i in 0..{rounds} {{\n        const n{v} = {n}\n        {c}\n        t{v} += n{v} * 3 + {m}\n    }}\n    print(t{v})\n"
            )
        }
        // Read, then replaced.
        4 => {
            let x = format!("v{v}");
            let (n, b) = (read(r, &x, inner), value(r, k, inner));
            format!(
                "    let {x}: {ty} = {a}\n    let t{v} = 0\n    for i in 0..{rounds} {{\n        const n{v} = {n}\n        {x} = {b}\n        t{v} += n{v}\n    }}\n    print(t{v})\n"
            )
        }
        // A copy changed: the first stays as it was.
        _ => {
            let (x, y) = (format!("v{v}"), format!("w{v}"));
            let (c, n, m) = (change(r, &y, outer), read(r, &x, outer), read(r, &y, outer));
            format!(
                "    let {x}: {ty} = {a}\n    let {y} = {x}\n    {c}\n    print({n}, {m})\n    {x} = {y}\n    print({})\n",
                read(r, &x, outer)
            )
        }
    }
}

/// Program `seed`: two or three kinds, in functions each called twice.
fn program(seed: u64) -> String {
    let mut r = Random(seed);
    let first = r.below(KINDS.len());
    let used = [first, (first + 1 + r.below(KINDS.len() - 1)) % KINDS.len()];
    let mut text: String = used.iter().map(|k| KINDS[*k].functions).collect();
    let mut main = String::new();
    for f in 0..5 {
        text += &format!("\nfn part{f}(k: Int) {{\n");
        for v in 0..4 {
            let k = &KINDS[used[r.below(2)]];
            text += &statements(&mut r, k, v);
        }
        text += "}\n";
        main += &format!("    part{f}({})\n    part{f}({})\n", r.below(5), r.below(5));
    }
    format!("{text}\nfn main() {{\n{main}}}\n")
}

/// The program of the first report: the length was read after the free.
const REPORTED: &str = "fn head(data: Bytes, n: Int = 3) -> Bytes {
    data[:n]
}

fn main() {
    print(head(\"ab\".bytes()).len(), head(\"abcdef\".bytes(), n: 5).len())
}
";

fn run(command: &mut Command) -> Output {
    command.stdin(Stdio::null()).output().unwrap()
}

/// How `text`, built by LLVM, differs from the interpreter; `Err` when
/// LLVM didn't build it.
fn differs(dir: &Path, name: &str, text: &str) -> Result<Option<String>, String> {
    let file = dir.join(format!("{name}.kav"));
    let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&file, text).unwrap();
    let want = run(Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("run")
        .arg(&file));
    let built = run(Command::new(env!("CARGO_BIN_EXE_kavach"))
        .env("KAVACH_LLVM_IR", "1")
        .arg("build")
        .arg(&file)
        .arg("-o")
        .arg(&exe));
    let said = String::from_utf8_lossy(&built.stderr);
    if !built.status.success() || !said.contains("define ") || said.contains("not for") {
        let why: Vec<&str> = (said.lines())
            .skip_while(|l| !l.contains("error"))
            .take(5)
            .collect();
        return Err(match why.is_empty() {
            true => "LLVM's tools aren't installed".to_string(),
            false => why.join("\n"),
        });
    }
    let got = run(Command::new(&exe).env("KAVACH_CHECK_LEAKS", "1"));
    let (a, b) = (&want.stdout, &got.stdout);
    let same = a == b && want.status.code() == got.status.code();
    let _ = std::fs::remove_file(&exe);
    if same {
        let _ = std::fs::remove_file(&file);
        return Ok(None);
    }
    let shown = |o: &Output| {
        format!(
            "exit {:?}\n{}{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };
    Ok(Some(format!(
        "{name}:\n{text}\ninterpreter: {}\nLLVM: {}",
        shown(&want),
        shown(&got)
    )))
}

fn number(name: &str) -> Option<u64> {
    std::env::var(name).ok()?.parse().ok()
}

#[test]
fn what_was_read_before_a_free_stays() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-llvm-frees-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    match differs(&dir, "reported", REPORTED) {
        Ok(found) => assert!(found.is_none(), "{}", found.unwrap_or_default()),
        Err(why) => {
            println!("not run: {why}");
            return;
        }
    }
    let count = number("KAVACH_LLVM_FREES").unwrap_or(24);
    let from = number("KAVACH_LLVM_SEED").unwrap_or(0);
    let next = std::sync::atomic::AtomicU64::new(0);
    let (found, left_out) = (
        std::sync::Mutex::new(Vec::new()),
        std::sync::Mutex::new(Vec::new()),
    );
    let workers = number("KAVACH_TEST_WORKERS").unwrap_or(4);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if n >= count {
                        return;
                    }
                    let seed = from + n;
                    match differs(&dir, &format!("seed{seed}"), &program(seed)) {
                        Ok(None) => {}
                        Ok(Some(how)) => found.lock().unwrap().push(how),
                        Err(why) => left_out.lock().unwrap().push(format!("seed{seed}: {why}")),
                    }
                }
            });
        }
    });
    let (found, left_out) = (found.into_inner().unwrap(), left_out.into_inner().unwrap());
    println!(
        "{count} programs, {} differ, {} not built",
        found.len(),
        left_out.len()
    );
    assert!(
        left_out.is_empty(),
        "{} of {count} not built by LLVM:\n{}",
        left_out.len(),
        left_out[..left_out.len().min(8)].join("\n")
    );
    assert!(
        found.is_empty(),
        "{} of {count} differ:\n{}",
        found.len(),
        found[..found.len().min(3)].join("\n\n")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
