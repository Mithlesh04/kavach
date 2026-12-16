// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A playing voice's place (spec 14.27): `seek` and `position_ms` on a
//! real sound device, interpreted and in native code; and the mixer for
//! games: the sound clock, voices started on a frame of it, ramps, and
//! more voices than the mixer's first list holds; and choosing the
//! output, with a fake list naming ALSA's `null` device as 5.1, and a
//! sound of six channels playing on it; and a voice fed a block at a
//! time. Linux only, where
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

/// Runs `program` interpreted, then natively, with the environment
/// values `env`: what each printed, and its errors; or `None` on a
/// machine with no sound device.
fn run_both(program: &str, name: &str, env: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
    let mut printed = Vec::new();
    for native in [false, true] {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-{name}-{native}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), program).unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native");
        }
        cmd.envs(env.iter().copied());
        let out = cmd.arg("main.kav").current_dir(&dir).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        if text == "no sound device\n" {
            eprintln!("skipped: no sound device");
            return None;
        }
        printed.push((text, String::from_utf8_lossy(&out.stderr).to_string()));
    }
    Some(printed)
}

const MANY: &str = "use std.audio
use std.time

fn main() uses Audio, Clock {
    const s = audio.sound((0..4_800).map(_ => Float32(0.0)), 48_000, 1)
    const first = audio.play(s, volume: 0.0, looped: true) catch _ => {
        print(\"no sound device\")
        return
    }
    let voices = [first]
    for _ in 0..299 {
        voices.push(audio.play(s, volume: 0.0, looped: true) catch _ => {
            print(\"refused\")
            return
        })
    }
    print(voices.len())
    const start = audio.now()
    const later = audio.play(s, volume: 0.0, looped: true, at: start + 2_400) catch _ => {
        print(\"refused\")
        return
    }
    later.ramp(0.5, 0.01)
    time.sleep(200.ms)
    print(audio.now() > start)
    print(later.is_playing())
    later.stop()
    for v in voices {
        v.stop()
    }
}
";

#[test]
fn many_voices_play_on_the_sound_clock() {
    let Some(printed) = run_both(MANY, "many-voices", &[]) else {
        return;
    };
    for (text, errors) in printed {
        assert_eq!(text, "300\ntrue\ntrue\n", "{errors}");
    }
}

#[test]
fn a_playing_voice_seeks_and_says_where_it_is() {
    let Some(printed) = run_both(PROGRAM, "sound", &[]) else {
        return;
    };
    for (text, errors) in printed {
        assert_eq!(text, "true\ntrue\n0\n", "{errors}");
    }
}

const CHOOSING: &str = "use std.audio
use std.time

fn main() uses Audio, Microphone, Clock {
    for d in audio.outputs() {
        print(`{d.name} {d.channels}`)
    }
    print(audio.inputs().len())
    const s = audio.sound((0..4_800 * 6).map(_ => Float32(0.0)), 48_000, 6)
    const v = audio.play(s, volume: 0.0, looped: true) catch _ => {
        print(\"no sound device\")
        return
    }
    const before = audio.now()
    audio.use_output(\"null\") catch e => {
        print(e)
        return
    }
    print(v.is_playing())
    time.sleep(100.ms)
    print(audio.now() > before)
    audio.use_output(\"missing\") catch _ => {
        print(\"refused\")
    }
    audio.use_output(\"\") catch e => {
        print(e)
        return
    }
    print(v.is_playing())
    v.stop()
}
";

#[test]
fn a_six_channel_sound_plays_on_the_output_chosen() {
    let fake = [(
        "KAVACH_FAKE_SOUND_DEVICES",
        "output:6:null;output:2:default;input:1:null",
    )];
    let Some(printed) = run_both(CHOOSING, "choosing", &fake) else {
        return;
    };
    for (text, errors) in printed {
        assert_eq!(
            text, "null 6\ndefault 2\n1\ntrue\ntrue\nrefused\ntrue\n",
            "{errors}"
        );
    }
}

const FED: &str = "use std.audio

fn samples(n: Int) -> [Float32] {
    (0..n).map(_ => Float32(0.0))
}

fn block(frames: Int) -> [Float32] {
    samples(frames * 2)
}

fn main() uses Audio {
    const out = audio.voice(volume: 0.0) catch _ => {
        print(\"no sound device\")
        return
    }
    const first = out.room()
    print(first > 0 and first <= 2_400)
    out.feed(block(24_000))
    print(out.room() <= 2_400)
    out.feed(block(4_800))
    print(out.room() <= 2_400)
    const s = audio.sound([0.5, -0.5], 48_000, 2)
    const played = audio.play(s, volume: 0.0, looped: true) catch _ => {
        print(\"refused\")
        return
    }
    print(played.room())
    played.feed(block(480))
    const other = audio.voice(volume: 0.0) catch _ => {
        print(\"refused\")
        return
    }
    other.stop()
    print(other.room())
    played.stop()
    out.stop()
    out.feed(samples(1))
}
";

/// A voice the program feeds a block at a time (spec 14.27): it takes
/// up to 50 ms at first, and never more; any other voice, and one
/// stopped, takes nothing; an odd number of samples breaks `feed`'s
/// contract. How much it takes once fed depends on how much the device
/// has played meanwhile: on a loaded machine the sound thread may wait,
/// then play a burst, so the exact counts (half a second held, what is
/// past it dropped) are checked without a device, in `runtime/audio`.
#[test]
fn a_voice_is_fed_blocks_while_it_has_room() {
    let Some(printed) = run_both(FED, "fed", &[]) else {
        return;
    };
    for (text, errors) in printed {
        assert_eq!(text, "true\ntrue\ntrue\n0\n0\n", "{errors}");
        assert!(errors.contains("contract failed"), "{errors}");
    }
}
