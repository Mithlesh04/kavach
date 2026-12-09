// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the program's GPU has (spec 15.8): subgroups and 64-bit atomics
//! run on a GPU that has them, and are a panic naming the feature where
//! there is none (`KAVACH_FAKE_GPUS` with no GPU), in both engines.

use std::process::Command;

/// Runs `src`, natively or in the interpreter, with `env`: its output
/// and errors.
fn run(src: &str, native: bool, env: &[(&str, &str)]) -> (String, String) {
    run_without(src, native, env, &[])
}

/// `run`, with the environment variables `gone` removed.
fn run_without(src: &str, native: bool, env: &[(&str, &str)], gone: &[&str]) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-features-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    cmd.arg(dir.join("main.kav"))
        .env_remove("KAVACH_FAKE_GPUS")
        .env_remove("KAVACH_PAR_LOG")
        .envs(env.iter().copied());
    for name in gone {
        cmd.env_remove(name);
    }
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr))
}

/// A sum of a million numbers, each worked on long enough that the run
/// goes to the GPU: each subgroup adds its sum once.
const TOTAL: &str = "use std.gpu

gpu fn work(x: Int32) -> Int32 {
    let v = x
    for _ in 0..64 {
        v = (v * 7 + 3) % 1000
    }
    v
}

gpu kernel fn total(i: Int32, inout sums: [Int32], xs: [Int32]) {
    const v = work(xs[i])
    const s = gpu.subgroup_add(v)
    if gpu.subgroup_exclusive_add(1) == 0 {
        const _ = gpu.atomic_add(sums[0], s)
    }
    if gpu.subgroup_all(v >= 0) and gpu.subgroup_min(v) <= v and gpu.subgroup_max(v) >= v {
        const _ = gpu.atomic_add(sums[1], 1)
    }
}

fn main() {
    print(gpu.features().subgroups)
    let xs: [Int32] = []
    for i in 0..1048576 {
        xs.push(Int32(i % 1000))
    }
    let sums: [Int32] = [0, 0]
    gpu.run(total, xs.len(), sums, xs)
    let want = 0
    for x in xs {
        want += Int(work(x))
    }
    print(Int(sums[0]) == want)
    print(sums[1])
}
";

/// With no GPU, `gpu.features()` says so, and a subgroup call is a panic
/// that names the feature, in both engines, wherever the kernel runs.
#[test]
fn a_subgroup_call_without_subgroups_panics_naming_them() {
    // No GPU listed, and none asked for by `KAVACH_GPU`.
    let none = [("KAVACH_FAKE_GPUS", "")];
    for native in [false, true] {
        let (out, err) = run_without(TOTAL, native, &none, &["KAVACH_GPU"]);
        assert_eq!(out, "false\n", "native {native}: {err}");
        assert!(
            err.contains(
                "gpu.subgroup_add needs subgroups, which this program's GPU doesn't have: check gpu.features().subgroups first"
            ),
            "native {native}: {err}"
        );
    }
}

/// On a GPU with subgroups, the kernel runs there and gives the CPU's
/// sum (on lavapipe, `KAVACH_GPU=software`); skipped on one without. The
/// conformance tests run subgroups on the CPU, in both engines.
#[test]
fn a_kernel_adds_by_subgroups_on_the_gpu() {
    let env = [("KAVACH_PAR_LOG", "1")];
    let (out, err) = run(TOTAL, true, &env);
    if out.starts_with("false\n") {
        eprintln!("no GPU with subgroups: nothing to check ({err})");
        return;
    }
    assert_eq!(out, "true\ntrue\n1048576\n", "{err}");
    assert!(
        err.contains("a gpu.run sent a list of 1048576 items to the GPU"),
        "{err}"
    );
}

/// 64-bit atomics on a million items: a packed key's maximum and a total
/// past 32 bits, each the CPU's.
const PACK: &str = "use std.gpu

gpu fn work(x: Int32) -> Int32 {
    let v = x
    for _ in 0..64 {
        v = (v * 7 + 3) % 1000
    }
    v
}

gpu kernel fn pack(i: Int32, inout best: [UInt64], inout total: [Int], xs: [Int32]) {
    const v = work(xs[i])
    const _ = gpu.atomic_max(best[0], (UInt64(UInt32(v)) << 32) | UInt64(UInt32(i)))
    const _ = gpu.atomic_add(total[0], Int(v) << 20)
}

fn main() {
    print(gpu.features().atomics64)
    let xs: [Int32] = []
    for i in 0..1048576 {
        xs.push(Int32(i % 1000))
    }
    let best: [UInt64] = [0]
    let total: [Int] = [0]
    gpu.run(pack, xs.len(), best, total, xs)
    let want_best: UInt64 = 0
    let want_total = 0
    for (i, x) in xs.enumerate() {
        const v = work(x)
        want_best = want_best.max((UInt64(v) << 32) | UInt64(i))
        want_total += Int(v) << 20
    }
    print(best[0] == want_best)
    print(total[0] == want_total)
}
";

/// With no GPU, a 64-bit atomic is a panic that names the feature, in
/// both engines.
#[test]
fn a_64_bit_atomic_without_them_panics_naming_them() {
    let none = [("KAVACH_FAKE_GPUS", "")];
    for native in [false, true] {
        let (out, err) = run_without(PACK, native, &none, &["KAVACH_GPU"]);
        assert_eq!(out, "false\n", "native {native}: {err}");
        assert!(
            err.contains(
                "gpu.atomic_max needs atomics64, which this program's GPU doesn't have: check gpu.features().atomics64 first"
            ),
            "native {native}: {err}"
        );
    }
}

/// On a GPU with 64-bit atomics the kernel runs there and gives the CPU's
/// values; skipped on one without.
#[test]
fn a_kernel_changes_64_bit_items_on_the_gpu() {
    let (out, err) = run(PACK, true, &[("KAVACH_PAR_LOG", "1")]);
    if out.starts_with("false\n") {
        eprintln!("no GPU with 64-bit atomics: nothing to check ({err})");
        return;
    }
    assert_eq!(out, "true\ntrue\ntrue\n", "{err}");
    assert!(
        err.contains("a gpu.run sent a list of 1048576 items to the GPU"),
        "{err}"
    );
}
