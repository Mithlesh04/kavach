// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Slices of lists in GPU memory, made there or read in place, and a
//! type's own `index` in a `gpu fn` (spec 15.4), in native code: forced
//! on with `KAVACH_GPU=on`, against the interpreter and `KAVACH_GPU=cpu`.
//! They need a GPU, a software one will do: GPU work that goes to the
//! CPU fails them (`common/gpu.rs`).

#[path = "common/gpu.rs"]
mod reached;

use std::process::Command;

/// Lists a loop of `map`s leaves in GPU memory, of one word an item and
/// of records, sliced: kept, read, mapped, summed, sliced again.
const SLICED: &str = "type Ball {
    y: Float32
    vy: Float32
}

gpu fn step(x: Int32) -> Int32 {
    x + 1
}

gpu fn fall(b: Ball) -> Ball {
    Ball(y: b.y + b.vy, vy: b.vy - 0.5)
}

fn main() {
    let xs: [Int32] = []
    let balls: [Ball] = []
    for i in 0..2000 {
        xs.push(Int32(i))
        balls.push(Ball(y: Float32(i), vy: 2.0))
    }
    for _ in 0..4 {
        xs = xs.map(step)
        balls = balls.map(fall)
    }
    let firsts = xs[0:1000]
    firsts = firsts.map(step)
    print(`{firsts[0]} {firsts[#1]} {firsts.len()}`)
    print(xs[::-500])
    print(xs[#3:])
    print(xs[3000:])
    print(xs[1::2].map(x => step(x) * 2).sum(x => Int(x)))
    print(xs[10:20:3][::-1])
    const back = balls[::-1]
    print(back[0])
    print(balls[#2:].map(fall))
}
";

/// `sum`, `min`, `max` and `filter` of slices of a list in GPU memory,
/// read in place, and a `gpu fn` calling a type's own `index` (spec 15.4).
const IN_PLACE: &str = "type Trio: Index<Int32, Float32> {
    a: Float32
    b: Float32
    c: Float32

    fn index(self, k: Int32) -> Float32
        require k >= 0 and k < 3
    {
        if k == 0 { self.a } else if k == 1 { self.b } else { self.c }
    }
}

gpu fn step(x: Int32) -> Int32 {
    x + 1
}

gpu fn largest(t: Trio) -> Float32 {
    let most = t[0]
    for k in 1..3 {
        most = most.max(t[k])
    }
    most
}

fn main() {
    let xs: [Int32] = []
    let trios: [Trio] = []
    for i in 0..3000 {
        xs.push(Int32(i))
        trios.push(Trio(a: Float32(i % 7), b: Float32(i % 5), c: Float32(i % 3)))
    }
    for _ in 0..2 {
        xs = xs.map(step)
    }
    print(xs[::7].sum(x => x))
    print(xs[3:#5:2].sum(x => x * 2))
    print(`{xs[::-3].min()} {xs[100:200].max()}`)
    const evens = xs[::2]
    print(evens[1::5].filter(x => x % 3 == 0)[0:4])
    print(evens[::-1].filter(x => x > 2990))
    print(trios.map(largest)[0:8])
}
";

/// A step of 0, worked out while running, on a list in GPU memory.
const STEP_ZERO: &str = "gpu fn step(x: Int32) -> Int32 {
    x + 1
}

fn main() {
    let xs: [Int32] = [1, 2, 3]
    xs = xs.map(step)
    const k = xs.len() - 3
    print(xs[::k])
}
";

/// Runs `src`, natively or in the interpreter, with `KAVACH_GPU=mode`:
/// its output and errors.
fn run(src: &str, native: bool, mode: &str) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-slices-{}-{n}", std::process::id()));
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
fn slices_on_the_gpu_give_the_cpus_items() {
    let (want, err) = run(SLICED, false, "cpu");
    assert_eq!(
        want,
        "5 1004 1000
[2003, 1503, 1003, 503]
[2001, 2002, 2003]
[]
2010000
[23, 20, 17, 14]
Ball(y: 2004.0, vy: 0.0)
[Ball(y: 2003.0, vy: -0.5), Ball(y: 2004.0, vy: -0.5)]
",
        "{err}"
    );
    for mode in ["on", "check", "cpu"] {
        let (got, err) = run(SLICED, true, mode);
        assert_eq!(got, want, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "KAVACH_GPU={mode}: {err}");
    }
}

#[test]
fn reductions_and_own_indexes_give_the_cpus_results() {
    let (want, err) = run(IN_PLACE, false, "cpu");
    assert_eq!(
        want,
        "643500
4488000
4 201
[24, 54, 84, 114]
[3000, 2998, 2996, 2994, 2992]
[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 2.0]
",
        "{err}"
    );
    for mode in ["on", "check", "cpu"] {
        let (got, err) = run(IN_PLACE, true, mode);
        assert_eq!(got, want, "KAVACH_GPU={mode}: {err}");
        assert!(!err.contains("not freed"), "KAVACH_GPU={mode}: {err}");
    }
}

#[test]
fn a_step_of_zero_panics_as_on_the_cpu() {
    let (_, cpu) = run(STEP_ZERO, false, "cpu");
    let (_, gpu) = run(STEP_ZERO, true, "on");
    let line = |err: &str| {
        let at = err.lines().find(|l| l.contains("main.kav:"));
        at.map(|l| l.rsplit(['/', '\\']).next().unwrap_or(l).to_string())
    };
    assert!(cpu.contains("the step of a slice can't be 0"), "{cpu}");
    assert!(gpu.contains("the step of a slice can't be 0"), "{gpu}");
    assert_eq!(line(&gpu), line(&cpu), "{cpu}\n{gpu}");
}
