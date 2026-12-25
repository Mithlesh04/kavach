// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! MP3, AAC and FLAC files (decision 0193), and seeking and a voice's
//! position (spec 14.27), with no sound device: nothing is heard. The
//! files are the conformance tests' own, in
//! `tests/conformance/14-standard-library/sounds/` (made as its README
//! says).

use crate::mixer::{Controls, SoundData, Voice, mix};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FLAC: &[u8] =
    include_bytes!("../../../tests/conformance/14-standard-library/sounds/tone.flac");
const MP3: &[u8] =
    include_bytes!("../../../tests/conformance/14-standard-library/sounds/silence.mp3");
const AAC: &[u8] =
    include_bytes!("../../../tests/conformance/14-standard-library/sounds/silence.aac");
const M4A: &[u8] =
    include_bytes!("../../../tests/conformance/14-standard-library/sounds/silence.m4a");

/// `tone.flac`'s left side at frame `k`: a 440 Hz tone, 8,000 frames a
/// second, at 12,000 / 32,768; its right side is the same upside down.
fn tone(k: usize) -> f32 {
    let x = (2.0 * std::f64::consts::PI * 440.0 * k as f64 / 8_000.0).sin();
    (12_000.0 * x).round() as f32 / 32_768.0
}

#[test]
fn mp3_aac_and_flac_files_decode_to_their_length() {
    for (file, rate, channels, frames) in [
        (FLAC, 8_000, 2, 400),
        // 20 frames of 1,152, less the 576 + 864 its LAME tag drops.
        (MP3, 48_000, 1, 21_600),
        (AAC, 48_000, 1, 10_240),
        (M4A, 48_000, 1, 10_240),
    ] {
        let s = crate::decode::decode(file).expect("read");
        assert_eq!((s.rate, s.channels, s.frames()), (rate, channels, frames));
    }
    let s = crate::decode::decode(FLAC).expect("read");
    for k in [0, 1, 199, 200, 399] {
        assert_eq!(
            (s.samples[2 * k], s.samples[2 * k + 1]),
            (tone(k), -tone(k))
        );
    }
    for file in [MP3, AAC, M4A] {
        let s = crate::decode::decode(file).expect("read");
        assert!(s.samples.iter().all(|x| x.abs() < 1e-4), "silence");
    }
}

#[test]
fn a_cut_mp3_aac_or_flac_file_is_refused() {
    // Cut inside a frame, and for MP3 between frames too: its tag says
    // how many frames it has.
    for (file, cut) in [(FLAC, 100), (MP3, 50), (MP3, 3 * 96), (AAC, 2), (M4A, 2)] {
        let err = crate::decode::decode(&file[..file.len() - cut]).expect_err("cut");
        assert!(err.contains("file can't be read"), "{err}");
    }
}

/// A voice of a made-up sound at 48,000 frames a second.
fn sound_voice(frames: usize, looped: bool) -> (Voice, Arc<Controls>) {
    let controls = Arc::new(Controls::new(1.0, 0.0));
    let sound = Arc::new(SoundData {
        samples: (0..frames).map(|k| k as f32 / frames as f32).collect(),
        channels: 1,
        rate: 48_000,
    });
    let v = Voice::new(sound, looped, controls.clone());
    (v, controls)
}

#[test]
fn a_sound_seeks_to_the_frame_asked_and_says_where_it_is() {
    let (v, c) = sound_voice(48_000, false);
    let mut voices = vec![v];
    c.seek_to(250);
    assert_eq!(c.position_ms(), 250.0, "said at once");
    let mut out = vec![0.0f32; 480];
    mix(&mut out, 1, 48_000, 0, &mut voices, &mut |_| {});
    assert_eq!(out[0], 12_000.0 / 48_000.0, "frame 12,000 first");
    assert_eq!(c.position_ms(), 260.0, "480 frames on");
    // Past the end, a sound that doesn't loop ends, at once.
    c.seek_to(2_000);
    assert!(!c.playing(), "before the mixer takes it");
    mix(&mut out, 1, 48_000, 0, &mut voices, &mut |_| {});
    assert!(voices.is_empty());
    // A looped one starts again.
    let (v, c) = sound_voice(48_000, true);
    let mut voices = vec![v];
    c.seek_to(5_000);
    assert_eq!((c.position_ms(), c.playing()), (0.0, true), "at once");
    mix(&mut out, 1, 48_000, 0, &mut voices, &mut |_| {});
    assert_eq!((out[1], voices.len()), (1.0 / 48_000.0, 1));
    assert_eq!(c.position_ms(), 10.0);
}

/// A period the mixer began before a seek says where it ended after it;
/// the place asked for stands (spec 14.27).
#[test]
fn a_period_begun_before_a_seek_does_not_move_the_position_back() {
    let (_v, c) = sound_voice(48_000, true);
    c.seek_to(500);
    c.set_position(19.0);
    assert_eq!(c.position_ms(), 500.0, "not taken yet");
    assert_eq!(c.take_seek(), Some(500));
    assert_eq!(c.position_ms(), 500.0, "taken");
}

/// Writes `bytes` to a file of its own and streams it, looped or not.
fn stream_of(bytes: &[u8], name: &str, looped: bool) -> (Voice, Arc<Controls>) {
    let path = std::env::temp_dir().join(format!("kavach-{}-{name}", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let controls = Arc::new(Controls::new(1.0, 0.0));
    let source = crate::stream::start(&path.to_string_lossy(), looped, controls.clone());
    let _ = std::fs::remove_file(&path);
    let source = source.expect("streamed");
    let v = Voice::streamed(source, controls.clone());
    (v, controls)
}

/// Waits, at most 5 seconds, until the decoder thread takes the seek and
/// has written what follows.
fn seeked(c: &Controls) {
    let start = Instant::now();
    while c.seeking() && start.elapsed().as_secs() < 5 {
        std::thread::sleep(Duration::from_millis(5));
    }
    std::thread::sleep(Duration::from_millis(100));
}

#[test]
fn a_streamed_flac_file_seeks_to_the_frame_asked() {
    let (v, c) = stream_of(FLAC, "seek.flac", false);
    let mut voices = vec![v];
    c.seek_to(30);
    seeked(&c);
    let mut out = vec![0.0f32; 2 * 100];
    mix(&mut out, 2, 8_000, 0, &mut voices, &mut |_| {});
    // 30 ms is frame 240, inside the second block.
    for k in [0, 1, 99] {
        assert_eq!(
            (out[2 * k], out[2 * k + 1]),
            (tone(240 + k), -tone(240 + k))
        );
    }
    assert_eq!(c.position_ms(), 42.5, "frame 340");
}

#[test]
fn a_streamed_wav_and_ogg_vorbis_file_seek_to_the_frame_asked() {
    let samples: Vec<i16> = (0..4_800).map(|i| i as i16).collect();
    let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    for n in [16u32, 0x0001_0001, 48_000, 96_000, 0x0010_0002] {
        wav.extend(n.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    let (v, c) = stream_of(&wav, "seek.wav", false);
    let mut voices = vec![v];
    c.seek_to(50);
    seeked(&c);
    let mut out = vec![0.0f32; 2 * 10];
    mix(&mut out, 2, 48_000, 0, &mut voices, &mut |_| {});
    assert_eq!(out[0], 2_400.0 / 32_768.0, "frame 2,400 first");
    // Ogg Vorbis lands on the frame the whole file has there.
    let ogg = include_bytes!("tone.ogg");
    let whole = crate::decode::decode(ogg).expect("read");
    let (v, c) = stream_of(ogg, "seek.ogg", false);
    let mut voices = vec![v];
    c.seek_to(100);
    seeked(&c);
    mix(&mut out, 2, 22_050, 0, &mut voices, &mut |_| {});
    for k in 0..10 {
        let want = whole.samples[2 * (2_205 + k)];
        assert!((out[2 * k] - want).abs() < 1e-4, "frame {k}");
    }
}

/// A streamed file that says its length ends at once when moved past it,
/// and not just before it (spec 14.27); a looped one starts again.
#[test]
fn a_stream_moved_past_its_end_ends_at_once() {
    let ogg = include_bytes!("tone.ogg");
    for (file, name) in [(FLAC, "end.flac"), (&ogg[..], "end.ogg")] {
        let whole = crate::decode::decode(file).expect("read");
        let end = whole.frames() as u64 * 1000 / u64::from(whole.rate);
        let (_v, c) = stream_of(file, name, false);
        c.seek_to(end - 1);
        assert!(c.playing(), "{name}: before its end");
        c.seek_to(end + 1);
        assert!(!c.playing(), "{name}: past its end");
        let (_v, c) = stream_of(file, name, true);
        c.seek_to(end + 1);
        assert_eq!((c.position_ms(), c.playing()), (0.0, true), "{name}");
    }
}

/// Damaged MP3, AAC and FLAC files never panic the decoder: each is read
/// or refused. Deterministic xorshift, as `damaged_sound_files_never_panic`.
#[test]
fn damaged_mp3_aac_and_flac_files_never_panic() {
    let mut seed = 0x0C0D_ED00_u64;
    let mut next = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let good = [FLAC, MP3, AAC, M4A];
    for case in 0..200 {
        let mut file = good[case % 4].to_vec();
        for _ in 0..1 + next() % 6 {
            let at = (next() % file.len() as u64) as usize;
            file[at] = next() as u8;
        }
        if next().is_multiple_of(4) {
            file.truncate((next() % file.len() as u64) as usize);
        }
        if let Ok(sound) = crate::decode::decode(&file) {
            assert!((1..=8).contains(&sound.channels));
            assert_eq!(sound.samples.len() % usize::from(sound.channels), 0);
        }
    }
}
