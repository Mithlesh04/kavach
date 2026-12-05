// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists kept in GPU memory while the program holds them (spec 15.7), in
//! native code: forced on with `KAVACH_GPU=on`, compared with the CPU by
//! `KAVACH_GPU=check`, against the interpreter. Without a GPU the runtime
//! uses the CPU, so these pass either way.

use std::process::Command;

/// The chapter's tests of lists kept on the GPU.
const KEPT: [(&str, &str); 4] = [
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
