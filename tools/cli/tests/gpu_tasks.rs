// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! GPU uploads from worker tasks (spec 14.24, 15.7): a task loads 50
//! textures while the frame loop draws, and a mesh one task drew is
//! drawn by the frames with nothing sent. Without a GPU the program says
//! so, and there is nothing to check.

use std::process::Command;

/// A mesh drawn once by a task, then each frame; 50 textures loaded by
/// another task, each frame drawing the next.
const LOADING: &str = "use std.gpu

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

fn load(send: Sender<Texture>) ! GpuError uses Window {
    for k in 1..51 {
        send.put(try plain(k))
    }
    send.close()
}

fn run() -> String ! Error uses Window {
    const corners = try (spawn thread mesh()).wait()
    const (send, receive) = Channel<Texture>(capacity: 4)
    const loading = spawn thread load(send)
    const canvas = try gpu.canvas(2, 2)
    const p = gpu.pipeline(place, paint)
    let got = 0
    // Each frame draws a texture the task made since the last: taking it
    // is a wait, so the task runs between frames (spec 9.7).
    for t in receive {
        const frame = try canvas.frame()
        frame.draw(p, corners, textures: [t])
        frame.show()
        got += 1
    }
    try loading.wait()
    `{got} textures, red {canvas.pixels()[0]}`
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

/// Both engines draw the 50 textures as they come; natively, the frames
/// send no list and compile no pipeline: no frame waits for the GPU's
/// copies (spec 14.24, 15.7).
#[test]
fn a_task_loads_textures_while_the_frames_draw() {
    let env = [("KAVACH_GPU", "on"), ("KAVACH_PAR_LOG", "1")];
    for native in [false, true] {
        let (got, err) = run(LOADING, native, &env);
        if got == "no GPU\n" {
            eprintln!("no GPU to draw on: nothing to check");
            return;
        }
        let (count, red) = got.split_once(", red ").unwrap_or_default();
        assert_eq!(count, "50 textures", "native {native}: {err}");
        // The last texture's red, 250 in sRGB, through linear and back.
        let red: u8 = red.trim().parse().unwrap_or(0);
        assert!((249..=251).contains(&red), "native {native}: {got}{err}");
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
