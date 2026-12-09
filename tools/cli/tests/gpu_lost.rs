// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A lost GPU (spec 14.24.6, 15.6), lost on purpose with
//! `KAVACH_FAKE_GPU_LOSS`, interpreted and in native code: frames give
//! `GpuError.Lost`, a canvas or screen made again draws on the GPU opened
//! again with the pipelines made before, a `map` goes on, and a list only
//! in the lost GPU's memory can't be read. Without a GPU (or a window)
//! the programs say so, and there is nothing to check.

use std::process::Command;

/// A canvas drawn four times through one pipeline, the GPU lost as the
/// second frame is asked for, then a `map`.
const CANVAS: &str = "use std.gpu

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
    (0.0, 1.0, 0.0, 1.0)
}

gpu fn twice(x: Float32) -> Float32 {
    x * 2.0
}

fn frames() -> [String] ! GpuError uses Window {
    let canvas = try gpu.canvas(2, 2)
    const p = gpu.pipeline(place, paint)
    const mesh = [Corner(x: -1.0, y: -1.0), Corner(x: 3.0, y: -1.0), Corner(x: -1.0, y: 3.0)]
    let seen: [String] = []
    for _ in 0..4 {
        match canvas.frame() {
            ok(frame) => {
                frame.clear(1.0, 0.0, 0.0)
                frame.draw(p, mesh)
                frame.show()
                seen.push(`drawn {canvas.pixels()[0:4]}`)
            },
            err(GpuError.Lost(_)) => {
                seen.push(\"lost\")
                canvas = try gpu.canvas(2, 2)
            },
            err(e) => fail e,
        }
    }
    seen
}

fn main() uses Window, Console {
    const lines = frames() catch _ => [\"no GPU\"]
    for line in lines {
        print(line)
    }
    const xs: [Float32] = [1.0, 2.0]
    print(xs.map(twice))
}
";

/// A window's screen, its GPU lost as the second frame is asked for.
const SCREEN: &str = "use std.window
use std.gpu

fn shown(win: AppWindow) -> [String] ! GpuError uses Window {
    let screen = try gpu.screen(win)
    let seen: [String] = []
    for _ in 0..4 {
        match screen.frame() {
            ok(frame) => {
                frame.clear(0.0, 0.5, 1.0)
                frame.show()
                seen.push(\"shown\")
            },
            err(GpuError.Lost(_)) => {
                seen.push(\"lost\")
                screen = try gpu.screen(win)
            },
            err(e) => fail e,
        }
    }
    seen
}

fn main() uses Window, Console {
    match window.open(\"lost\", 64, 64) {
        ok(win) => {
            const lines = shown(win) catch _ => [\"no GPU\"]
            for line in lines {
                print(line)
            }
        },
        err(_) => print(\"no window\"),
    }
}
";

/// A list left only in GPU 0's memory by two `map`s, read after the GPU
/// is lost as the first frame is asked for.
const ONLY_THERE: &str = "use std.gpu

gpu(0) fn twice(x: Float32) -> Float32 {
    x * 2.0
}

fn lost() -> Bool ! GpuError uses Window {
    const canvas = try gpu.canvas(1, 1)
    match canvas.frame() {
        ok(_) => false,
        err(GpuError.Lost(_)) => true,
        err(e) => fail e,
    }
}

fn main() uses Window, Console, Gpu {
    const xs: [Float32] = [1.0, 2.0, 3.0]
    let ys = xs.map(twice)
    ys = ys.map(twice)
    const gone = lost() catch _ => false
    if gone {
        print(ys[0])
    } else {
        print(\"no GPU\")
    }
}
";

/// Runs `src`, natively or in the interpreter, with `env`: its output,
/// errors and whether it ended well.
fn run(src: &str, native: bool, env: &[(&str, &str)]) -> (String, String, bool) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-lost-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    cmd.arg(dir.join("main.kav"))
        .env_remove("KAVACH_FAKE_GPUS")
        .env("KAVACH_PAR_LOG", "1")
        .envs(env.iter().copied());
    let out = cmd.output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr), out.status.success())
}

#[test]
fn a_canvas_on_a_lost_gpu_is_made_again_and_draws() {
    for native in [false, true] {
        let (got, err, ok) = run(CANVAS, native, &[("KAVACH_FAKE_GPU_LOSS", "2")]);
        if got.starts_with("no GPU") {
            eprintln!("no GPU to draw on: nothing to check");
            return;
        }
        let green = "drawn [0, 255, 0, 255]";
        let want = format!("{green}\nlost\n{green}\n{green}\n[2.0, 4.0]\n");
        assert_eq!(got, want, "native: {native}\n{err}");
        assert!(ok, "native: {native}\n{err}");
        assert!(err.contains("was lost, and opened again"), "{err}");
    }
}

#[test]
fn a_screen_on_a_lost_gpu_is_made_again_and_shows() {
    for native in [false, true] {
        let (got, err, ok) = run(SCREEN, native, &[("KAVACH_FAKE_GPU_LOSS", "2")]);
        if got.starts_with("no ") {
            eprintln!("no window or GPU to draw on: nothing to check ({got})");
            return;
        }
        assert_eq!(
            got, "shown\nlost\nshown\nshown\n",
            "native: {native}\n{err}"
        );
        assert!(ok, "native: {native}\n{err}");
    }
}

#[test]
fn a_list_only_on_a_lost_gpu_panics_naming_the_loss_and_line() {
    // The interpreter runs GPU maps on the CPU: nothing is only there.
    let env = [("KAVACH_FAKE_GPU_LOSS", "1"), ("KAVACH_GPU", "on")];
    let (got, err, ok) = run(ONLY_THERE, false, &env);
    if got.starts_with("no GPU") || err.contains("there is no GPU 0") {
        eprintln!("no GPU 0: nothing to check");
        return;
    }
    assert_eq!(got, "4.0\n", "{err}");
    assert!(ok, "{err}");
    let (got, err, ok) = run(ONLY_THERE, true, &env);
    assert_eq!(got, "", "{err}");
    assert!(!ok, "{err}");
    assert!(
        err.contains("the GPU holding this list's items was lost"),
        "{err}"
    );
    // The panic names the line that reads the list, `print(ys[0])`.
    assert!(err.contains("main.kav:22"), "{err}");
}
