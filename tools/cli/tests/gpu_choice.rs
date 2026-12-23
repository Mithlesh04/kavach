// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Choosing a GPU (spec 15.6), in the interpreter and native code: with
//! AMD, NVIDIA and Intel GPUs that `KAVACH_FAKE_GPUS` lists on any
//! machine, and with Windows' software GPU (WARP) as a real second
//! device. A map gives the CPU's values wherever it runs; what shows
//! where it ran is `KAVACH_PAR_LOG`'s note of each device opened.
//! Drawing on a software GPU (spec 14.24.3): chosen with `software`, or
//! by itself when no other GPU opens.

use std::process::Command;

const AMD_INTEL: &str =
    "AMD Radeon RX 7900:0x1002:discrete:vulkan;Intel UHD 770:0x8086:integrated:dx12";

const LIST: &str = "use std.gpu

fn main() {
    for d in gpu.devices() {
        print(`{d.index} {d.name} {d.vendor} {d.backend}`)
    }
}
";

/// Runs `src` (as `main.kav`, with `toml` as its `kavach.toml` when
/// given), natively or not, with `env`: its output and errors.
fn run(src: &str, toml: Option<&str>, native: bool, env: &[(&str, &str)]) -> (String, String, i32) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-choice-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    if let Some(toml) = toml {
        std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    }
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    cmd.arg(dir.join("main.kav")).current_dir(&dir);
    cmd.env_remove("KAVACH_GPU").env_remove("KAVACH_FAKE_GPUS");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let code = out.status.code().unwrap_or(-1);
    (text(&out.stdout), text(&out.stderr), code)
}

#[test]
fn gpu_devices_numbers_them_as_system_gpus_lists_them() {
    let fake = format!("{AMD_INTEL};NVIDIA RTX 4090:0x10de:discrete:vulkan");
    let want = "0 AMD Radeon RX 7900 AMD vulkan\n1 NVIDIA RTX 4090 NVIDIA vulkan\n2 Intel UHD 770 Intel dx12\n";
    for native in [false, true] {
        let (out, err, _) = run(LIST, None, native, &[("KAVACH_FAKE_GPUS", &fake)]);
        assert_eq!(out, want, "native: {native}: {err}");
    }
}

const SHADE: &str = "gpu(2) fn shade(x: Float32) -> Float32 {
    x * 2.0
}

fn main() {
    print(\"ran\")
    const xs: [Float32] = [1.0, 2.0]
    print(xs.map(shade))
}
";

#[test]
fn a_missing_gpu_stops_the_program_at_its_start() {
    let has = "this machine has 2: 0 AMD Radeon RX 7900 (AMD, discrete), 1 Intel UHD 770 (Intel, integrated)";
    // The code, the launch and the project's file, each naming a GPU the
    // two fake ones aren't.
    // The program, its `kavach.toml`, its settings, and what it says.
    type Case<'a> = (&'a str, Option<&'a str>, &'a [(&'a str, &'a str)], String);
    let table: [Case; 6] = [
        (SHADE, None, &[], format!("error: this program asks for GPU 2 (`gpu(2) fn shade`), and {has}\n")),
        (
            &SHADE.replace("gpu(2) fn", "gpu fn"),
            None,
            &[("KAVACH_GPU", "nvidia")],
            format!("error: KAVACH_GPU=nvidia asks for a GPU made by NVIDIA, and {has}\n"),
        ),
        (
            &SHADE.replace("gpu(2) fn", "gpu fn"),
            Some("[run]\ngpu = \"5\"\n"),
            &[],
            format!("error: [run] gpu = \"5\" asks for GPU 5, and {has}\n"),
        ),
        (
            &SHADE.replace("gpu(2) fn", "gpu fn"),
            None,
            &[("KAVACH_GPU", "fastest")],
            "error: KAVACH_GPU=fastest: write cpu, auto, software, low-power, a device's number from 0, or a vendor: nvidia, amd, intel, apple, qualcomm, arm, microsoft (spec 15.6)\n".into(),
        ),
        (
            &SHADE.replace("gpu(2) fn", "gpu fn"),
            Some("[run]\ngpu = \"software\"\n"),
            &[],
            format!("error: [run] gpu = \"software\" asks for a software GPU, and {has}\n"),
        ),
        (
            &SHADE.replace("gpu(2) fn", "gpu fn"),
            None,
            &[("KAVACH_GPU", "software")],
            format!("error: KAVACH_GPU=software asks for a software GPU, and {has}\n"),
        ),
    ];
    for (src, toml, env, want) in table {
        let mut env = env.to_vec();
        env.push(("KAVACH_FAKE_GPUS", AMD_INTEL));
        for native in [false, true] {
            let (out, err, code) = run(src, toml, native, &env);
            assert_eq!((out.as_str(), code), ("", 1), "native: {native}: {err}");
            assert!(err.ends_with(&want), "native: {native}: {err}");
        }
    }
}

const CHOOSE: &str = "use std.gpu

gpu fn step(x: Float32) -> Float32 {
    x * 2.0 + 1.0
}

gpu(1) fn shade(x: Float32) -> Float32 {
    x * 3.0
}

fn main() {
    let xs: [Float32] = []
    for i in 0..4096 {
        xs.push(Float32(i % 100))
    }
    const devices = gpu.devices()
    const a = gpu.on(devices[1]) {
        xs.map(step)
    }
    const b = xs.map(step, on: devices[0])
    const c = on gpu(1) xs.map(step)
    const d = xs.map(shade)
    print(`{a[4095]} {b[4095]} {c[4095]} {d[4095]} {a.len()}`)
}
";

/// Windows' software GPU, which every Windows machine with DirectX 12
/// has: a real second device to choose.
const WARP: &str = "Microsoft Basic Render Driver";

#[test]
fn chosen_gpus_give_the_cpus_values_and_one_missing_is_skipped() {
    // A fake AMD GPU first: it can't be opened, so it is skipped.
    let fake = format!("AMD Radeon RX 7900:0x1002:discrete:vulkan;{WARP}:0x1414:software:dx12");
    let env = [
        ("KAVACH_FAKE_GPUS", fake.as_str()),
        ("KAVACH_GPU", "on"),
        ("KAVACH_PAR_LOG", "1"),
    ];
    let (cpu, err, _) = run(CHOOSE, None, false, &env);
    assert!(
        cpu.starts_with("191") && cpu.ends_with(" 4096\n"),
        "{cpu}{err}"
    );
    let (out, err, _) = run(CHOOSE, None, true, &env);
    assert_eq!(out, cpu, "{err}");
    assert!(err.contains("GPU 0 (AMD Radeon RX 7900) skipped"), "{err}");
    // On Windows, the chosen work ran on WARP, opened as device 1.
    if cfg!(windows) && real_gpus().iter().any(|g| g.starts_with(WARP)) {
        assert!(
            err.contains(&format!("GPU 1 ({WARP}, dx12) opened")),
            "{err}"
        );
    }
}

/// The machine's own GPUs, as `system.gpus()` lists them.
fn real_gpus() -> Vec<String> {
    let src = "use std.system\n\nfn main() {\n    for g in system.gpus() {\n        print(g.name)\n    }\n}\n";
    let (out, _, _) = run(src, None, false, &[]);
    out.lines().map(String::from).collect()
}

/// Maps with no choice in the code: `[run] gpu` chooses.
const PLAIN: &str = "gpu fn step(x: Float32) -> Float32 {
    x * 2.0 + 1.0
}

fn main() {
    let xs: [Float32] = []
    for i in 0..4096 {
        xs.push(Float32(i % 100))
    }
    const ys = xs.map(step)
    print(`{ys[4095]} {ys.map(step).sum(x => x)}`)
}
";

#[test]
fn each_real_gpu_chosen_by_number_gives_the_cpus_values() {
    let n = real_gpus().len();
    let (cpu, err, _) = run(PLAIN, None, false, &[]);
    assert!(cpu.starts_with("191"), "{cpu}{err}");
    for i in 0..n {
        let toml = format!("[run]\ngpu = \"{i}\"\n");
        let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
        let (out, err, _) = run(PLAIN, Some(&toml), true, &env);
        assert_eq!(out, cpu, "GPU {i}: {err}");
    }
}

/// `KAVACH_GPU=on` and `check` ask for a GPU (spec 15.2): GPU work no
/// GPU takes runs on the CPU and says so once, and a machine whose only
/// GPU is a software one uses that.
#[test]
fn on_and_check_use_a_lone_software_gpu_or_say_none_took_the_work() {
    let (cpu, _, _) = run(PLAIN, None, false, &[]);
    // A fake AMD GPU can't be opened.
    let amd = [(
        "KAVACH_FAKE_GPUS",
        "AMD Radeon RX 7900:0x1002:discrete:vulkan",
    )];
    for mode in ["on", "check"] {
        let env = [amd[0], ("KAVACH_GPU", mode)];
        let note = format!(
            "kavach: KAVACH_GPU={mode}, and no GPU could take the GPU work: it runs on the CPU\n"
        );
        assert_eq!(run(PLAIN, None, true, &env), (cpu.clone(), note, 0));
    }
    assert_eq!(
        run(PLAIN, None, true, &amd),
        (cpu.clone(), String::new(), 0)
    );
    // The machine's software GPU, listed alone.
    let src = "use std.system\n\nfn main() {\n    for g in system.gpus() {\n        if g.kind == GpuKind.Software {\n            print(`{g.name}:0x10005:software:{g.backend}`)\n        }\n    }\n}\n";
    let (soft, _, _) = run(src, None, false, &[]);
    let Some(fake) = soft.lines().next() else {
        eprintln!("skipped: this machine has no software GPU (WARP, llvmpipe or lavapipe)");
        return;
    };
    let name = fake.rsplitn(4, ':').nth(3).unwrap_or_default();
    for mode in ["on", "check"] {
        let env = [
            ("KAVACH_FAKE_GPUS", fake),
            ("KAVACH_GPU", mode),
            ("KAVACH_PAR_LOG", "1"),
        ];
        let (out, err, code) = run(PLAIN, None, true, &env);
        assert_eq!((out.as_str(), code), (cpu.as_str(), 0), "{mode}: {err}");
        assert!(err.contains(&format!("GPU 0 ({name}, ")), "{mode}: {err}");
        assert!(!err.contains("no GPU could take"), "{mode}: {err}");
    }
}

/// A 4 × 4 canvas, blue, its left half drawn yellow through a pipeline:
/// its top-left and top-right pixels, or why it can't be drawn.
const CANVAS: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
}

gpu vertex fn place(c: Corner) -> Spot {
    Spot(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn yellow(s: Spot) -> (Float32, Float32, Float32, Float32) {
    (1.0, 1.0, 0.0, 1.0)
}

fn drawn() -> [UInt8] ! GpuError uses Window {
    const canvas = try gpu.canvas(4, 4)
    const frame = try canvas.frame()
    frame.clear(0.0, 0.0, 1.0)
    const left = [Corner(x: -1.0, y: -1.0), Corner(x: 0.0, y: -1.0), Corner(x: 0.0, y: 1.0), Corner(x: -1.0, y: -1.0), Corner(x: 0.0, y: 1.0), Corner(x: -1.0, y: 1.0)]
    frame.draw(gpu.pipeline(place, yellow), left)
    frame.show()
    canvas.pixels()
}

fn main() uses Window {
    match drawn() {
        ok(px) => print(`{px[0:4]} {px[12:16]}`),
        err(GpuError.Unavailable(why)) => print(`unavailable: {why}`),
        err(_) => print(\"bad texture\"),
    }
}
";

/// What `CANVAS` prints when it is drawn.
const DRAWN: &str = "[255, 255, 0, 255] [0, 0, 255, 255]\n";

/// The name of the machine's first software GPU, if it has one.
fn software_gpu() -> Option<String> {
    let src = "use std.system\n\nfn main() {\n    for g in system.gpus() {\n        if g.kind == GpuKind.Software {\n            print(g.name)\n        }\n    }\n}\n";
    let (out, _, _) = run(src, None, false, &[]);
    out.lines().next().map(String::from)
}

#[test]
fn a_canvas_drawn_on_the_software_gpu_reads_back_its_pixels() {
    let Some(name) = software_gpu() else {
        eprintln!("skipped: this machine has no software GPU (WARP, llvmpipe or lavapipe)");
        return;
    };
    let env = [("KAVACH_GPU", "software"), ("KAVACH_PAR_LOG", "1")];
    for native in [false, true] {
        let (out, err, code) = run(CANVAS, None, native, &env);
        assert_eq!((out.as_str(), code), (DRAWN, 0), "native: {native}: {err}");
        assert!(
            err.contains(&format!("({name}, ")),
            "native: {native}: {err}"
        );
    }
}

/// `KAVACH_PAR_LOG` notes each piece of work a GPU runs (spec 15.5), as
/// the results alone are the same on the CPU; on the CPU it notes none.
#[test]
fn work_on_a_gpu_is_noted() {
    if software_gpu().is_none() {
        eprintln!("skipped: this machine has no software GPU (WARP, llvmpipe or lavapipe)");
        return;
    }
    for (place, noted) in [("on", true), ("off", false)] {
        let env = [("KAVACH_GPU", place), ("KAVACH_PAR_LOG", "1")];
        let (_, err, code) = run(PLAIN, None, true, &env);
        assert_eq!(code, 0, "{place}: {err}");
        let found = (err.lines()).any(|l| l.starts_with("kavach: GPU ") && l.contains(" runs "));
        assert_eq!(found, noted, "{place}: {err}");
    }
}

/// Drawing opens the first GPU Vulkan lists before the other interfaces
/// are listed (spec 15.6): the table listed later still numbers every
/// GPU as a program that only lists them does, and doesn't open device
/// 0 a second time.
#[test]
fn drawing_first_keeps_every_gpus_number() {
    let listed = real_gpus();
    // `CANVAS`, then the GPUs listed after the drawing.
    let drawn_end = "        err(_) => print(\"bad texture\"),\n    }\n";
    let list = "    for g in system.gpus() {\n        print(g.name)\n    }\n";
    let src = (CANVAS.replace("use std.gpu", "use std.gpu\nuse std.system"))
        .replace(drawn_end, &format!("{drawn_end}{list}"));
    assert!(src.contains("system.gpus()"));
    for native in [false, true] {
        let (out, err, code) = run(&src, None, native, &[("KAVACH_PAR_LOG", "1")]);
        let mut lines = out.lines();
        let drawn = lines.next().unwrap_or("");
        assert!(
            drawn == DRAWN.trim_end() || drawn.starts_with("unavailable:"),
            "native: {native}: {out}{err}"
        );
        assert_eq!(lines.collect::<Vec<_>>(), listed, "native: {native}: {err}");
        assert_eq!(code, 0, "native: {native}: {err}");
        let zero = err.matches("kavach: GPU 0 (").count();
        assert!(zero <= 1, "native: {native}: device 0 opened twice: {err}");
    }
}

#[test]
fn drawing_falls_back_to_a_software_gpu_or_says_there_is_none() {
    // A fake AMD GPU can't be opened: with nothing else, nothing draws,
    // and the message names it, as a GPU that is there but busy (14.24.3).
    let amd = "AMD Radeon RX 7900:0x1002:discrete:vulkan";
    let none = "unavailable: no GPU could be opened now (AMD Radeon RX 7900: this machine has no GPU of that name)\n";
    for native in [false, true] {
        let (out, err, _) = run(CANVAS, None, native, &[("KAVACH_FAKE_GPUS", amd)]);
        assert_eq!(out, none, "native: {native}: {err}");
    }
    // With Windows' WARP beside it, drawing goes there by itself.
    if !(cfg!(windows) && real_gpus().iter().any(|g| g.starts_with(WARP))) {
        eprintln!("skipped: the fall back to WARP is checked on Windows with WARP");
        return;
    }
    let fake = format!("{amd};{WARP}:0x1414:software:dx12");
    let env = [("KAVACH_FAKE_GPUS", fake.as_str()), ("KAVACH_PAR_LOG", "1")];
    for native in [false, true] {
        let (out, err, _) = run(CANVAS, None, native, &env);
        assert_eq!(out, DRAWN, "native: {native}: {err}");
        let note =
            format!("kavach: drawing on GPU 1 ({WARP}), a software GPU: no other GPU opened");
        assert!(err.contains(&note), "native: {native}: {err}");
    }
}

/// Which GPU draws, and whether it is software, from `gpu.limits()`.
const LIMITS: &str = "use std.gpu

fn main() uses Window {
    match gpu.limits() {
        ok(l) => print(`{l.device} {l.software} {l.texture_size >= 2048}`),
        err(GpuError.Unavailable(why)) => print(`unavailable: {why}`),
        err(_) => print(\"bad texture\"),
    }
}
";

#[test]
fn gpu_limits_say_when_drawing_fell_back_to_a_software_gpu() {
    // A fake AMD GPU can't be opened: with nothing else, there are none.
    let amd = "AMD Radeon RX 7900:0x1002:discrete:vulkan";
    let none = "unavailable: no GPU could be opened now (AMD Radeon RX 7900: this machine has no GPU of that name)\n";
    for native in [false, true] {
        let (out, err, _) = run(LIMITS, None, native, &[("KAVACH_FAKE_GPUS", amd)]);
        assert_eq!(out, none, "native: {native}: {err}");
    }
    let Some(name) = software_gpu() else {
        eprintln!("skipped: this machine has no software GPU (WARP, llvmpipe or lavapipe)");
        return;
    };
    // With the machine's software GPU beside it, drawing falls back there.
    let fake = format!("{amd};{name}:0x1414:software:vulkan");
    for native in [false, true] {
        let (out, err, _) = run(LIMITS, None, native, &[("KAVACH_FAKE_GPUS", &fake)]);
        assert_eq!(out, "1 true true\n", "native: {native}: {err}");
    }
}
