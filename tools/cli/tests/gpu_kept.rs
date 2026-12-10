// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists kept in GPU memory while the program holds them, and kernels
//! run on them (spec 15.7), in native code: forced on with
//! `KAVACH_GPU=on`, compared with the CPU by `KAVACH_GPU=check`,
//! against the interpreter. They need a GPU, a software one will do:
//! GPU work that goes to the CPU fails them (`common/gpu.rs`).

#[path = "common/gpu.rs"]
mod reached;

use std::process::Command;

/// The chapter's tests of lists kept on the GPU: a `map`'s results stay
/// there too.
const KEPT: [(&str, &str); 12] = [
    (
        "sets",
        include_str!("../../../tests/conformance/15-gpu/gpu-kept-list-sets-items-in-place.kav"),
    ),
    (
        "length",
        include_str!(
            "../../../tests/conformance/15-gpu/gpu-kept-list-changes-length-after-sets.kav"
        ),
    ),
    (
        "drawn",
        include_str!(
            "../../../tests/conformance/15-gpu/gpu-a-drawn-list-is-drawn-with-items-set.kav"
        ),
    ),
    (
        "as-it-was",
        include_str!("../../../tests/conformance/15-gpu/gpu-a-draw-sees-the-list-as-it-was.kav"),
    ),
    (
        "kernel",
        include_str!("../../../tests/conformance/15-gpu/gpu-kernel-moves-dots.kav"),
    ),
    (
        "in-order",
        include_str!("../../../tests/conformance/15-gpu/gpu-calls-run-in-program-order.kav"),
    ),
    (
        "run-then-draw",
        include_str!("../../../tests/conformance/15-gpu/gpu-a-draw-sees-what-a-run-wrote.kav"),
    ),
    (
        "histogram",
        include_str!("../../../tests/conformance/15-gpu/gpu-atomics-count-into-cells.kav"),
    ),
    (
        "atomics",
        include_str!(
            "../../../tests/conformance/15-gpu/gpu-atomics-min-max-and-compare-exchange.kav"
        ),
    ),
    (
        "one-field",
        include_str!("../../../tests/conformance/15-gpu/gpu-fn-maps-records-of-one-field.kav"),
    ),
    (
        "commands",
        include_str!(
            "../../../tests/conformance/15-gpu/gpu-draws-are-what-a-kernels-commands-say.kav"
        ),
    ),
    (
        "store",
        include_str!("../../../tests/conformance/15-gpu/gpu-kernel-stores-into-a-texture.kav"),
    ),
];

/// A mesh drawn four times, with one item set before the last draw.
const DRAWN: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Lit {
    position: (Float32, Float32, Float32, Float32)
}

gpu vertex fn place(c: Corner) -> Lit {
    Lit(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn paint(l: Lit) -> (Float32, Float32, Float32, Float32) {
    (1.0, 0.0, 0.0, 1.0)
}

fn drawn() -> [UInt8] ! GpuError uses Window {
    const canvas = try gpu.canvas(2, 2)
    const p = gpu.pipeline(place, paint)
    let mesh = [Corner(x: -1.0, y: -1.0), Corner(x: 3.0, y: -1.0), Corner(x: -1.0, y: 3.0)]
    const corners: [UInt32] = [0, 1, 2]
    for round in 0..4 {
        if round == 3 {
            mesh[0] = Corner(x: -1.0, y: -1.0)
        }
        const frame = try canvas.frame()
        frame.draw(p, mesh, indices: corners)
        frame.show()
    }
    canvas.pixels()[0:4]
}

fn main() uses Window, Console {
    print(drawn() catch _ => [])
}
";

/// Runs `src`, natively or in the interpreter, with `env`: its output
/// and errors.
fn run(src: &str, native: bool, env: &[(&str, &str)]) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-kept-{}-{n}", std::process::id()));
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
        .env("KAVACH_CHECK_LEAKS", "1")
        .envs(env.iter().copied());
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (
        text(&out.stdout),
        reached::checked(&format!("{env:?}"), text(&out.stderr)),
    )
}

/// The lines `// expect output: ` gives, each ended.
fn expected(src: &str) -> String {
    (src.lines())
        .filter_map(|l| l.strip_prefix("// expect output: "))
        .map(|l| format!("{l}\n"))
        .collect()
}

#[test]
fn kept_lists_give_the_cpus_items() {
    for (name, src) in KEPT {
        let want = expected(src);
        let (got, err) = run(src, false, &[("KAVACH_GPU", "cpu")]);
        assert_eq!(got, want, "{name}, interpreted: {err}");
        for mode in ["on", "check", "cpu"] {
            let (got, err) = run(src, true, &[("KAVACH_GPU", mode)]);
            assert_eq!(got, want, "{name}, KAVACH_GPU={mode}: {err}");
            assert!(
                !err.contains("not freed"),
                "{name}, KAVACH_GPU={mode}: {err}"
            );
        }
    }
}

/// A mesh is sent at its first draw only: drawing it again unchanged, or
/// after setting one item, sends nothing more (spec 15.7).
#[test]
fn an_unchanged_list_is_drawn_without_sending_it() {
    let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
    let (got, err) = run(DRAWN, true, &env);
    if got == "[]\n" {
        eprintln!("no GPU to draw on: nothing to check");
        return;
    }
    assert_eq!(got, "[255, 0, 0, 255]\n", "{err}");
    let sent = err
        .lines()
        .filter(|l| l.contains("a draw sent a list"))
        .count();
    // The mesh and its indices, once each.
    assert_eq!(sent, 2, "{err}");
    assert!(err.contains("a draw sent a list of 3 items"), "{err}");
}

/// A million dots moved by a kernel for 120 frames stay in GPU memory:
/// nothing comes back until the program reads an item (spec 15.7).
#[test]
fn a_kernels_lists_stay_on_the_gpu() {
    let src = "use std.gpu

type Dot {
    x: Float32
    vx: Float32
}

gpu kernel fn move(i: Int32, inout dots: [Dot], dt: Float32) {
    const d = dots[i]
    dots[i] = Dot(x: d.x + d.vx * dt, vx: d.vx)
}

fn main() {
    let dots: [Dot] = []
    for i in 0..1_000_000 {
        dots.push(Dot(x: 0.0, vx: Float32(i % 4)))
    }
    for _ in 0..120 {
        gpu.run(move, dots.len(), dots, 0.5)
    }
    print(dots.len())
    print(dots[3].x)
}
";
    let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
    let (got, err) = run(src, true, &env);
    assert_eq!(
        got,
        "1000000
180.0
",
        "{err}"
    );
    if !err.contains("a gpu.run sent a list") {
        eprintln!("no GPU: nothing to check");
        return;
    }
    // Sent once, and back once, for `dots[3]`.
    let sent = err.lines().filter(|l| l.contains("a gpu.run sent")).count();
    let back = err
        .lines()
        .filter(|l| l.contains("came back from the GPU"))
        .count();
    assert_eq!((sent, back), (1, 1), "{err}");
}

/// An item out of range in a kernel on the GPU panics with the CPU's
/// message and the kernel's line (spec 15.7).
#[test]
fn a_kernel_on_the_gpu_panics_as_the_cpu() {
    let src =
        include_str!("../../../tests/conformance/15-gpu/gpu-kernel-index-out-of-range-panics.kav");
    for mode in ["on", "cpu"] {
        let (_, err) = run(src, true, &[("KAVACH_GPU", mode)]);
        assert!(
            err.contains("index 3 is out of range: the list has 3 items")
                && err.contains("main.kav:10"),
            "KAVACH_GPU={mode}: {err}"
        );
    }
}

/// A pixel outside the texture a kernel stores into panics with the
/// CPU's contract and the kernel's line, on the GPU and the CPU alike
/// (spec 15.7).
#[test]
fn a_store_outside_the_texture_panics_as_the_cpu() {
    let src = include_str!("../../../tests/conformance/15-gpu/gpu-kernel-store-outside-panics.kav");
    for mode in ["on", "cpu"] {
        let (_, err) = run(src, true, &[("KAVACH_GPU", mode)]);
        assert!(
            err.contains("require x >= 0 and y >= 0 and Int(x) < self.width")
                && (mode == "cpu" || err.contains("main.kav:12") || err.contains("main.kav:23")),
            "KAVACH_GPU={mode}: {err}"
        );
    }
}
