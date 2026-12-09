// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unsafe kernels, run in groups (spec 15.9), in native code: on the GPU
//! with `KAVACH_GPU=on`, compared with the CPU by `KAVACH_GPU=check`, and
//! on the CPU, each number a coroutine; against the interpreter. Without
//! a GPU the runtime uses the CPU, so these pass either way.

use std::process::Command;

const GROUPS: &str =
    include_str!("../../../tests/conformance/15-gpu/gpu-group-kernels-match-the-cpu/src/main.kav");

/// Runs `src` as a package allowed `unsafe`, natively or in the
/// interpreter, with `env`: its output and errors.
fn run(src: &str, native: bool, env: &[(&str, &str)]) -> (String, String) {
    run_with(src, native, env, "")
}

/// `run`, with `more` at the end of its `kavach.toml`.
fn run_with(src: &str, native: bool, env: &[(&str, &str)], more: &str) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-groups-{}-{n}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = format!("[package]\nname = \"groups\"\nunsafe = true\n{more}");
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src").join("main.kav"), src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    cmd.arg(dir.join("src").join("main.kav"))
        .env_remove("KAVACH_FAKE_GPUS")
        .env_remove("KAVACH_PAR_LOG")
        .env("KAVACH_CHECK_LEAKS", "1")
        .envs(env.iter().copied());
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr))
}

/// The lines `// expect output: ` gives, each ended.
fn expected(src: &str) -> String {
    (src.lines())
        .filter_map(|l| l.strip_prefix("// expect output: "))
        .map(|l| format!("{l}\n"))
        .collect()
}

#[test]
fn group_kernels_give_the_cpus_results() {
    let want = expected(GROUPS);
    let (got, err) = run(GROUPS, false, &[]);
    assert_eq!(got, want, "interpreted: {err}");
    for mode in ["on", "check", "off"] {
        let (got, err) = run(GROUPS, true, &[("KAVACH_GPU", mode)]);
        assert_eq!(got, want, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "KAVACH_GPU={mode}: {err}");
    }
}

/// On a GPU, the kernels run there: each run sends its lists. A software
/// GPU is chosen, as every machine with Mesa or WARP has one; with none,
/// the program can't start and there is nothing to check.
#[test]
fn group_kernels_run_on_the_gpu() {
    let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
    let software = "\n[run]\ngpu = \"software\"\n";
    let (got, err) = run_with(GROUPS, true, &env, software);
    if got.is_empty() && err.contains("software") {
        eprintln!("no software GPU: nothing to check\n{err}");
        return;
    }
    assert_eq!(got, expected(GROUPS), "{err}");
    assert!(err.contains("a gpu.run sent a list"), "{err}");
}

/// A number's panic in a group on the CPU stops the program with the
/// CPU's message and line, as in any kernel (spec 15.7).
#[test]
fn a_group_kernel_panics_as_the_cpu() {
    let src = "use std.gpu

unsafe gpu kernel fn past(i: Int32, g: Group, inout xs: [Int32]) {
    let part = gpu.group_memory<Int32>(4)
    part[g.local] = i
    gpu.barrier()
    xs[i] = part[g.local + 1]
}

fn main() {
    let xs: [Int32] = [0, 0, 0, 0]
    gpu.run(past, 4, xs, group: 4)
    print(xs)
}
";
    for (native, mode) in [(false, "off"), (true, "off"), (true, "on")] {
        let (got, err) = run(src, native, &[("KAVACH_GPU", mode)]);
        assert_eq!(got, "", "native {native}, KAVACH_GPU={mode}: {err}");
        assert!(
            err.contains("index 4 is out of range"),
            "native {native}, KAVACH_GPU={mode}: {err}"
        );
        assert!(
            err.contains("main.kav:7"),
            "native {native}, KAVACH_GPU={mode}: {err}"
        );
    }
}
