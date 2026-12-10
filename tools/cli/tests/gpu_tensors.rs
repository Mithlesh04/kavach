// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tensors on the GPU (spec 15.10), in native code: with `KAVACH_GPU=on`
//! each operation says it ran there (`KAVACH_PAR_LOG=1`) and gives the
//! interpreter's numbers, as it does with `check` and `cpu`. They need a
//! GPU, a software one will do: GPU work that goes to the CPU fails them
//! (`common/gpu.rs`).

#[path = "common/gpu.rs"]
mod reached;

use std::process::Command;

/// Each operation that runs on the GPU, one after another, each starting
/// where the last left its numbers, made by a `gpu fn`: only a program
/// that uses the GPU sends tensors there (spec 15.10).
const CHAIN: &str = "use std.tensor

gpu fn wave(i: Int32) -> Float32 {
    Float32(i % 17) * 0.5
}

gpu fn step(i: Int32) -> Int32 {
    i % 23 - 11
}

fn main() {
    const is: [Int32] = (0..600).to_list().map(i => Int32(i))
    const a = tensor.of(is.map(i => wave(i))).reshape([20, 30])
    const b = (a * 2.0 + 1.0 - a / 4.0).transpose()
    const c = a @ b
    print(`{c.shape} {c.sum(axis: 0).items[0:3]} {c.max(axis: 1).items[0:3]}`)
    const n = tensor.of(is.map(i => step(i))).reshape([30, 20])
    const m = (-n % (n * n + 1)) @ n.transpose()
    print(`{m.shape} {m.sum(axis: 1).items[0:4]} {m.min(axis: 0).items[0:4]}`)
    const mask = (a > 3.0) & ~a.eq(a.clamp(0.0, 5.0)) | (a <= 1.0)
    const w = tensor.where(mask, a, -a)
    print(`{w.mean(axis: 1).items[0:3]} {w.var(axis: 0).items[0:2]} {w.std(axis: 1).items[0:2]}`)
    print(`{w.argmin(axis: 1).items[0:4]} {w.argmax(axis: 0).items[0:4]} {Tensor<Int32>(w * 4.0).items[0:5]}`)
    print(Tensor<Float32>(n).sum(axis: 0).items[0:3])
}
";

/// The operations `CHAIN` runs on the GPU, as `KAVACH_PAR_LOG` names them.
const RAN: [&str; 23] = [
    "+",
    "-",
    "*",
    "/",
    "%",
    "@",
    "transpose",
    "sum",
    "min",
    "max",
    "mean",
    "var",
    "argmin",
    "argmax",
    ">",
    "<=",
    "eq",
    "&",
    "|",
    "~",
    "where",
    "clamp",
    "conversion",
];

/// Runs `src`, natively or in the interpreter, with `KAVACH_GPU=mode`:
/// its output and errors.
fn run(src: &str, native: bool, mode: &str) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-tensors-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    cmd.arg(dir.join("main.kav"));
    cmd.env_remove("KAVACH_FAKE_GPUS")
        .env("KAVACH_GPU", mode)
        .env("KAVACH_PAR_LOG", "1")
        .env("KAVACH_CHECK_LEAKS", "1");
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (
        text(&out.stdout),
        reached::checked(&format!("KAVACH_GPU={mode}"), text(&out.stderr)),
    )
}

#[test]
fn tensor_operations_run_on_the_gpu_with_the_cpus_numbers() {
    let (want, err) = run(CHAIN, false, "cpu");
    assert_eq!(want.lines().count(), 5, "{want}{err}");
    for mode in ["on", "check", "cpu"] {
        let (got, err) = run(CHAIN, true, mode);
        assert_eq!(got, want, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "KAVACH_GPU={mode}: {err}");
        for op in RAN {
            let note = format!("kavach: a tensor's `{op}` ran on the GPU");
            assert_eq!(
                err.contains(&note),
                mode != "cpu",
                "KAVACH_GPU={mode}: {op}\n{err}"
            );
        }
    }
}

/// A program that runs nothing else on the GPU keeps its tensors on the
/// CPU, with `KAVACH_GPU=on` too: it doesn't link the GPU runtime.
#[test]
fn tensors_of_a_program_with_no_gpu_work_stay_on_the_cpu() {
    let src = "use std.tensor\n\nfn main() {\n    const xs: [Float32] = [1.0, 2.0, 3.0]\n    print((tensor.of(xs) * 2.0 + 1.0).sum(axis: 0).items)\n}\n";
    let (out, err) = run(src, true, "on");
    assert_eq!(out, "[15.0]\n", "{err}");
    assert!(!err.contains("ran on the GPU"), "{err}");
}
