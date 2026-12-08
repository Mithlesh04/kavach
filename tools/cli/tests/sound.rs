// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A playing voice's place (spec 14.27): `seek` and `position_ms` on a
//! real sound device, interpreted and in native code. Linux only, where
//! the test machines play into ALSA's null device; elsewhere it would be
//! heard. The voice plays silence at volume 0. A machine with no sound
//! device prints so, and the test says it was skipped.

#![cfg(target_os = "linux")]

use std::process::Command;

const PROGRAM: &str = "use std.audio

fn main() uses Audio {
    const s = audio.sound((0..48_000).map(_ => Float32(0.0)), 48_000, 1)
    const v = audio.play(s, volume: 0.0, looped: true) catch _ => {
        print(\"no sound device\")
        return
    }
    v.seek(250)
    const p = v.position_ms()
    print(p >= 0 and p < 1000)
    print(v.is_playing())
    v.stop()
    print(v.position_ms())
}
";

#[test]
fn a_playing_voice_seeks_and_says_where_it_is() {
    for native in [false, true] {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-sound-{native}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native");
        }
        let out = cmd.arg("main.kav").current_dir(&dir).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let text = String::from_utf8_lossy(&out.stdout);
        if text == "no sound device\n" {
            eprintln!("skipped: no sound device");
            return;
        }
        assert_eq!(
            text,
            "true\ntrue\n0\n",
            "native: {native}; {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
