// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Linux path end to end (spec 10.17, "Building for Linux"): one
//! program opens a real window, draws 60 frames into it on the GPU
//! while a sound plays, and starts watching gamepads; interpreted, with
//! `run --native`, and as an executable `kavach build` wrote, which
//! links only the C library's parts and loads the rest when first used.
//! `kavach` itself links only the C and C++ libraries.
//!
//! Linux only. The test machines run it in a container, under Xvfb,
//! with Mesa's software Vulkan (lavapipe, `KAVACH_GPU=software`) and
//! ALSA's null device, so nothing is seen or heard. A container has no
//! gamepad, so only "none connected" is checked. A machine with no
//! display (`DISPLAY` and `WAYLAND_DISPLAY` unset) says the test was
//! skipped; one with a display must show, draw and play.

#![cfg(target_os = "linux")]

use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "use std.window
use std.gpu
use std.audio
use std.input
use std.time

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

gpu fragment fn white(s: Spot) -> (Float32, Float32, Float32, Float32) {
    (1.0, 1.0, 1.0, 1.0)
}

/// Draws 60 frames, each cleared and with a triangle, reading the
/// window's events between them, as a game's loop does.
fn draw(win: AppWindow) -> Int ! GpuError uses Window {
    const screen = try gpu.screen(win)
    const p = gpu.pipeline(place, white)
    const triangle = [Corner(x: -0.5, y: -0.5), Corner(x: 0.5, y: -0.5), Corner(x: 0.0, y: 0.5)]
    let shown = 0
    for i in 0..60 {
        const _events = win.poll()
        const frame = try screen.frame()
        frame.clear(Float32(i) / 60.0, 0.2, 0.4)
        frame.draw(p, triangle)
        frame.show()
        shown += 1
    }
    shown
}

fn main() uses Window, Input, Audio, Clock {
    const win = window.open(\"Kavach on Linux\", 320, 200) catch e => {
        print(`no window: {e}`)
        return
    }
    win.listen_input()
    const silence = audio.sound((0..48_000).map(_ => Float32(0.0)), 48_000, 1)
    const voice = audio.play(silence, volume: 0.0, looped: true) catch e => {
        print(`no sound: {e}`)
        return
    }
    const started = audio.now()
    const shown = draw(win) catch e => {
        print(`no drawing: {e}`)
        return
    }
    time.sleep(100.ms)
    print(`frames: {shown}`)
    print(`sound went on: {audio.now() > started and voice.is_playing()}`)
    print(`pads: {input.pads().len()}`)
    voice.stop()
    win.close()
}
";

const EXPECTED: &str = "frames: 60\nsound went on: true\npads: 0\n";

fn has_display() -> bool {
    ["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|v| std::env::var_os(v).is_some_and(|d| !d.is_empty()))
}

/// What `cmd` printed, checked against `EXPECTED`, naming `how` it ran.
fn check(how: &str, cmd: &mut Command) {
    let out = cmd.output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        EXPECTED,
        "{how}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{how}: {:?}", out.status);
}

/// The libraries an executable asks the system's loader for, from
/// `readelf -d`: lines such as `(NEEDED) Shared library: [libc.so.6]`.
fn needed(exe: &Path) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(exe)
        .output()
        .expect("readelf, from binutils");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn a_window_draws_60_frames_while_a_sound_plays() {
    if !has_display() {
        eprintln!("skipped: no display (DISPLAY and WAYLAND_DISPLAY are unset)");
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-linux-screen-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
    let kavach = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.env("KAVACH_GPU", "software").current_dir(&dir);
        cmd
    };
    check("interpreted", kavach().args(["run", "main.kav"]));
    check(
        "run --native",
        kavach().args(["run", "--native", "main.kav"]),
    );
    let built = kavach()
        .args(["build", "main.kav", "-o", "screen"])
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let exe = dir.join("screen");
    let mut run = Command::new(&exe);
    check("built", run.env("KAVACH_GPU", "software").current_dir(&dir));
    // Windows, the GPU, sound and gamepads are loaded when first used,
    // so the program starts on a machine with none of their libraries.
    let libs = needed(&exe);
    let _ = std::fs::remove_dir_all(&dir);
    links_only(&libs, &C_LIBRARY);
}

/// The parts of the C library every Linux program may link.
const C_LIBRARY: [&str; 7] = [
    "libc.so.6",
    "libm.so.6",
    "libpthread.so.0",
    "libdl.so.2",
    "libgcc_s.so.1",
    "ld-linux-x86-64.so.2",
    "ld-linux-aarch64.so.1",
];

fn links_only(libs: &[String], allowed: &[&str]) {
    assert!(!libs.is_empty(), "readelf found no libraries");
    for lib in libs {
        assert!(allowed.contains(&lib.as_str()), "it links {lib}: {libs:?}");
    }
}

/// `kavach` itself loads ALSA, X11, Wayland, Vulkan and the rest when a
/// program first uses them (decision 0151), so it starts on a machine
/// with none of them. It links C++'s library too, for LLVM.
#[test]
fn kavach_links_only_the_c_and_cxx_libraries() {
    let libs = needed(Path::new(env!("CARGO_BIN_EXE_kavach")));
    let mut allowed = C_LIBRARY.to_vec();
    allowed.push("libstdc++.so.6");
    links_only(&libs, &allowed);
}
