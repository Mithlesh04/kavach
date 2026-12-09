// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A clip recorded as spec 14.38 shows it, interpreted and in native
//! code: 300 pictures drawn into a canvas, upright for a phone, become
//! 300 H.264 packets in order, key every 2 seconds, the first 2 seconds
//! of them decode back into textures of the canvas's size in order, and
//! a second of sound becomes AAC packets of 1,024 frames. Windows only,
//! where Media Foundation has the encoders and decoders (Linux has none
//! yet); a machine with no GPU or no encoder prints so, and the test
//! says it was skipped.

#![cfg(windows)]

use std::process::Command;

const PROGRAM: &str = "use std.gpu
use std.video
use std.audio

fn clip() -> [Packet] ! Error uses Window {
    const canvas = try gpu.canvas(1080, 1920)
    const enc = try video.encoder(1080, 1920, 30)
    let packets: [Packet] = []
    for i in 0..300 {
        const frame = try canvas.frame()
        frame.clear(Float32(i) / 300.0, 0.2, 0.3)
        frame.show()
        packets += try enc.encode(canvas)
    }
    packets += try enc.finish()
    packets
}

fn sound() -> [Packet] ! VideoError {
    const tone = audio.sound((0..96_000).map(i => Float32(0.25)), 48_000, 2)
    const enc = try video.aac_encoder(48_000, 2)
    let packets = try enc.encode(tone)
    packets += try enc.finish()
    packets
}

// The first 2 seconds of packets back into pictures, each let go once
// checked.
fn back(packets: [Packet]) -> String ! VideoError uses Window {
    const dec = try video.decoder(VideoCodec.H264)
    let (count, wrong) = (0, 0)
    for k in 0..60 {
        for picture in try dec.decode(packets[k]) {
            if picture.at != count or picture.texture.width != 1080 or picture.texture.height != 1920 {
                wrong += 1
            }
            count += 1
        }
    }
    count += (try dec.finish()).len()
    `{count} back, {wrong} wrong`
}

fn main() uses Window {
    const pictures = clip() catch e => {
        print(`no encoder: {e}`)
        return
    }
    let wrong = 0
    for k in 0..pictures.len() {
        const p = pictures[k]
        if p.at != k or (k % 60 == 0 and not p.key) or p.data.len() < 4 {
            wrong += 1
        }
    }
    print(`{pictures.len()} pictures, {wrong} wrong`)
    print(back(pictures) catch e => `no decoder: {e}`)
    const heard = sound() catch e => {
        print(`no encoder: {e}`)
        return
    }
    const keys = heard.filter(p => p.key).len()
    print(`{heard.len() >= 47} {keys == heard.len()} {heard[1].at}`)
}
";

/// Runs the program, natively or in the interpreter: its output and
/// errors.
fn run(native: bool) -> (String, String) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-video-{native}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd.arg("main.kav").current_dir(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr))
}

#[test]
fn a_clip_becomes_h264_and_aac_packets() {
    for native in [false, true] {
        let (got, err) = run(native);
        if got.starts_with("no encoder") {
            eprintln!("skipped: {got}");
            return;
        }
        assert_eq!(
            got, "300 pictures, 0 wrong\n60 back, 0 wrong\ntrue true 1024\n",
            "native {native}: {err}"
        );
    }
}
