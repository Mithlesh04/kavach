// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! GPU uploads from worker tasks (spec 14.24, 15.7): a task loads 50
//! textures while a screen's frame loop only draws, and a mesh one task
//! drew is drawn by the frames with nothing sent. Without a GPU or a
//! screen the program says so, and there is nothing to check.

use std::process::Command;

/// A mesh drawn once by a task, then by each frame of a screen; 50
/// textures loaded by another task while the frames only draw.
const LOADING: &str = "use std.gpu
use std.window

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

gpu fragment fn paint(s: Spot, skin: Texture) -> (Float32, Float32, Float32, Float32) {
    skin.sample(0.5, 0.5)
}

fn plain(k: Int) -> Texture ! GpuError uses Window {
    const v = UInt8(k * 5)
    try gpu.texture(2, 2, [v, 0, 0, 255, v, 0, 0, 255, v, 0, 0, 255, v, 0, 0, 255])
}

/// The mesh, drawn once into a small canvas, so it is in GPU memory.
fn mesh() -> [Corner] ! GpuError uses Window {
    const corners = [Corner(x: -1.0, y: -1.0), Corner(x: 3.0, y: -1.0), Corner(x: -1.0, y: 3.0)]
    const canvas = try gpu.canvas(1, 1)
    const frame = try canvas.frame()
    frame.draw(gpu.pipeline(place, paint), corners, textures: [try plain(0)])
    frame.show()
    corners
}

fn load(done: Shared<Int>) -> [Texture] ! GpuError uses Window {
    let all: [Texture] = []
    for k in 1..51 {
        all.push(try plain(k))
        done.update(n => n + 1)
    }
    all
}

fn run() -> String ! Error uses Window {
    const corners = try (spawn thread mesh()).wait()
    const done = Shared(0)
    const loading = spawn thread load(done)
    const win = try window.open(\"Loading\", 64, 64)
    const screen = try gpu.screen(win)
    const p = gpu.pipeline(place, paint)
    const skin = try plain(0)
    let frames = 0
    // The loop takes nothing from the task: it only draws. Each frame is
    // a wait (spec 9.7), so the task runs there.
    while done.get() < 50 and frames < 2000 {
        const frame = try screen.frame()
        frame.draw(p, corners, textures: [skin])
        frame.show()
        frames += 1
    }
    const all = try loading.wait()
    `{all.len()} textures, loaded while the frames drew: {frames < 2000}`
}

fn main() uses Window, Console {
    print(run() catch _ => \"no GPU\")
}
";

/// Runs `src`, natively or in the interpreter, with `env`: its output
/// and errors.
fn run(src: &str, native: bool, env: &[(&str, &str)]) -> (String, String) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-gpu-tasks-{}-{n}", std::process::id()));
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
    (text(&out.stdout), text(&out.stderr))
}

/// In both engines the task loads its 50 textures at the frames' waits,
/// with nothing taken from it; natively, the frames send no list and
/// compile no pipeline (spec 14.24, 15.7).
#[test]
fn a_task_loads_textures_while_the_frames_draw() {
    let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
    for native in [false, true] {
        let (got, err) = run(LOADING, native, &env);
        if got == "no GPU\n" {
            eprintln!("no GPU to draw on: nothing to check");
            return;
        }
        let want = "50 textures, loaded while the frames drew: true
";
        assert_eq!(got, want, "native {native}: {err}");
        assert!(!err.contains("not freed"), "native {native}: {err}");
        assert!(!err.contains("during a frame"), "native {native}: {err}");
        if native {
            // The mesh, once, by the task that drew it first.
            let sent = (err.lines())
                .filter(|l| l.contains("a draw sent a list"))
                .count();
            assert_eq!(sent, 1, "{err}");
        }
    }
}
