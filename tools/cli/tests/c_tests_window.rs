// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` on code that calls C and opens windows (spec 11.2): a
//! native `test` block gets the interpreter's `Window` and `Input` fakes,
//! with the frames, pads and tray clicks it scripted (11.8), and may
//! freeze the clock (14.4). Both engines print the same lines, and
//! nothing real is shown or read.

use std::process::Command;

const PROGRAM: &str = r#"use std.app
use std.gpu
use std.image
use std.input
use std.time
use std.window

extern c "c" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int {
    unsafe { llabs(n) }
}

/// Every click on `tray` until the channel closes.
fn heard(tray: Tray) -> [TrayEvent] uses Window {
    const (send, clicks) = Channel<TrayEvent>(capacity: 2)
    spawn tray.events(send)
    let out: [TrayEvent] = []
    for c in clicks {
        out.push(c)
    }
    out
}

fn tour(win: AppWindow) ! Error uses Window, Input {
    print(`win monitors {window.monitors().len()} {window.monitors()[0].name}`)
    win.listen_input()
    win.set_size(800, 600)
    for frame in 0..4 {
        const got = win.poll()
        const pads = input.pads()
        const held = if pads.is_empty() { "no pad" } else { `{pads[0].name} {pads[0].buttons} {pads[0].left.x} {pads[0].right_trigger}` }
        print(`win frame {frame} {got.len()} {held} {got}`)
    }
    print(`win size {win.size()} chosen {app.confirm("Quit?", "Really?")}`)
    const screen = try gpu.screen(win)
    const f = try screen.frame()
    f.clear(1.0, 0.0, 0.0)
    f.show()
    print(`win screen {screen.format}`)
    const tray = try app.tray(Image(width: 1, height: 1, pixels: [255, 0, 0, 255]), "Game")
    print(`win tray {heard(tray)}`)
    win.close()
    print(`win closed {win.poll()}`)
}

test "native code fakes the window" uses Window, Input with Window = fake(frames: [[Event.MouseMoved(x: 1.0, y: 2.0), Event.MouseMoved(x: 3.0, y: 4.0)], [Event.PadConnected(pad: 0, name: "Pad"), Event.PadButton(pad: 0, button: "South", down: true), Event.PadAxis(pad: 0, axis: "LeftX", value: 0.5)], [], [Event.PadAxis(pad: 0, axis: "RightTrigger", value: 2.0), Event.Key(key: "KeyA", down: true)]], tray: [TrayEvent.Clicked]) {
    assert magnitude(-1) == 1
    try tour(try window.open("Game", 640, 480))
}

test "the interpreter fakes it the same" uses Window, Input with Window = fake(frames: [[Event.MouseMoved(x: 1.0, y: 2.0), Event.MouseMoved(x: 3.0, y: 4.0)], [Event.PadConnected(pad: 0, name: "Pad"), Event.PadButton(pad: 0, button: "South", down: true), Event.PadAxis(pad: 0, axis: "LeftX", value: 0.5)], [], [Event.PadAxis(pad: 0, axis: "RightTrigger", value: 2.0), Event.Key(key: "KeyA", down: true)]], tray: [TrayEvent.Clicked]) {
    try tour(try window.open("Game", 640, 480))
}

test "native code freezes the clock" uses Clock {
    assert magnitude(-2) == 2
    time.freeze(1_000)
    time.sleep_ms(250)
    print(`win clock {time.now_ms()} {time.monotonic_ms()}`)
}

test "the interpreter freezes it the same" uses Clock {
    time.freeze(1_000)
    time.sleep_ms(250)
    print(`win clock {time.now_ms()} {time.monotonic_ms()}`)
}
"#;

#[test]
fn native_tests_get_the_window_fakes() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-ctests-winfake-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"winfake\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), PROGRAM).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("test")
        .arg(dir.join("src/main.kav"))
        .output()
        .unwrap();
    let code = out.status.code();
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let printed: Vec<&str> = out.lines().filter(|l| l.starts_with("win ")).collect();
    // Each line once in each engine, the same.
    assert_eq!(printed.len(), 20, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    for line in [
        "win monitors 2 Fake",
        "win frame 0 3 no pad [Resized(width: 800, height: 600), MouseMoved(x: 1.0, y: 2.0",
        "win frame 1 3 Pad [\"South\"] 0.5 0.0 [PadConnected(pad: 0, name: \"Pad\")",
        "win frame 2 0 Pad [\"South\"] 0.5 0.0 []",
        "win frame 3 2 Pad [\"South\"] 0.5 1.0",
        "chosen false",
        "win screen Bgra8UnormSrgb",
        "win tray [Clicked]",
        "win closed []",
        "win clock 1250 250",
    ] {
        assert!(
            printed.iter().any(|l| l.contains(line)),
            "no {line:?} in:\n{out}"
        );
    }
    for name in [
        "native code fakes the window",
        "the interpreter fakes it the same",
        "native code freezes the clock",
        "the interpreter freezes it the same",
    ] {
        let passed = format!("✓ test \"{name}\"");
        assert!(out.lines().any(|l| l.trim() == passed), "{out}");
    }
    assert!(
        out.contains(" 0 failed") && !out.contains("not run"),
        "{out}"
    );
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
