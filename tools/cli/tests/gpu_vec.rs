// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.vec` in a `gpu fn` run on the GPU (spec 14.28, 15.1): a matrix's
//! `inverse() ?? fallback` gives the CPU's answers. Without a GPU the
//! runtime uses the CPU, so this passes either way.

use std::process::Command;

/// Each point is moved and scaled, then put back by the inverse; a scale
/// of 0 has none, so the fallback leaves the point where it was moved.
const INVERSES: &str = "use std.math
use std.vec

gpu fn back(p: Vec4<Float32>) -> Vec4<Float32> {
    const m = Mat4.translation(Vec3(x: 1.0, y: 2.0, z: 3.0)).product(Mat4.scaling(Vec3(x: p.w, y: 2.0, z: 4.0)))
    const n = m.mat3().inverse() ?? Mat3.identity()
    const undo = m.inverse() ?? Mat4.identity()
    const q = undo @ (m @ Vec4(x: p.x, y: p.y, z: p.z, w: 1.0))
    Vec4(x: q.x, y: q.y, z: q.z, w: n.c0.x)
}

fn main() {
    const ps: [Vec4<Float32>] = [
        Vec4(x: 1.0, y: 2.0, z: 3.0, w: 2.0),
        Vec4(x: -4.0, y: 0.5, z: 8.0, w: 0.5),
        Vec4(x: 1.0, y: 2.0, z: 3.0, w: 0.0),
    ]
    for q in ps.map(back) {
        print(near(q.x), near(q.y), near(q.z), near(q.w))
    }
}

fn near(x: Float32) -> Float {
    math.round(Float(x) * 1000.0) / 1000.0
}
";

fn run(native: bool, mode: &str) -> (String, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "kavach-gpu-vec-{mode}-{native}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    std::fs::write(&file, INVERSES).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd.arg(&file).env("KAVACH_GPU", mode).output().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).to_string();
    (text(&out.stdout), text(&out.stderr))
}

#[test]
fn an_inverse_or_a_fallback_gives_the_cpus_answers() {
    let (cpu, err) = run(false, "off");
    assert_eq!(
        cpu, "1.0 2.0 3.0 0.5\n-4.0 0.5 8.0 2.0\n1.0 6.0 15.0 1.0\n",
        "{err}"
    );
    for (native, mode) in [(false, "on"), (true, "on"), (true, "check")] {
        let (got, err) = run(native, mode);
        assert_eq!(got, cpu, "native {native}, KAVACH_GPU={mode}: {err}");
    }
}
