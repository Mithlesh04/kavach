// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More than two channels and choosing the device (spec 14.27), with no
//! sound device: sounds of 5.1 and 7.1 mixed into outputs of 6, 8 and 2
//! channels, files of many channels, the fake list of devices, and the
//! clock kept across a move to an output of another rate.

use crate::device::{Clock, Mixer};
use crate::devices::{SoundDevice, alsa_channels, parse_fake};
use crate::mixer::{Controls, SoundData, Voice, mix};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::sync_channel;

/// One frame of `channels`, each channel `k` holding `0.05 * (k + 1)`:
/// sums stay under the soft limiter's knee.
fn steps(channels: u16) -> Vec<f32> {
    (0..channels).map(|k| 0.05 * f32::from(k + 1)).collect()
}

/// The first frame an output of `out` channels at `rate` makes of a
/// sound of `samples` in `channels` at `sound_rate`, played at volume 1.
fn first_frame(
    samples: Vec<f32>,
    channels: u16,
    sound_rate: u32,
    out: usize,
    rate: u32,
) -> Vec<f32> {
    let sound = Arc::new(SoundData {
        samples,
        channels,
        rate: sound_rate,
    });
    let mut voices = vec![Voice::new(sound, true, Arc::new(Controls::new(1.0, 0.0)))];
    let mut buffer = vec![0.0f32; out * 32];
    mix(&mut buffer, out, rate, 0, &mut voices, &mut |_| {});
    buffer[..out].to_vec()
}

fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
}

#[test]
fn a_six_channel_sound_mixes_to_six() {
    let got = first_frame(steps(6), 6, 48_000, 6, 48_000);
    assert!(close(&got, &[0.05, 0.1, 0.15, 0.2, 0.25, 0.3]), "{got:?}");
    // On 7.1, 5.1 takes the first six; the sides stay silent.
    let got = first_frame(steps(6), 6, 48_000, 8, 48_000);
    assert!(
        close(&got, &[0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.0, 0.0]),
        "{got:?}"
    );
    // At another rate, through the resampler, each channel stays its own.
    let got = first_frame(steps(6).repeat(64), 6, 24_000, 6, 48_000);
    assert!(close(&got, &[0.05, 0.1, 0.15, 0.2, 0.25, 0.3]), "{got:?}");
}

#[test]
fn a_sound_of_more_channels_than_the_output_is_folded() {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    // 5.1 on stereo: the centre into both, the low channel left out, the
    // backs into their sides, each at -3 dB.
    let got = first_frame(steps(6), 6, 48_000, 2, 48_000);
    let want = [0.05 + 0.15 * h + 0.25 * h, 0.1 + 0.15 * h + 0.3 * h];
    assert!(close(&got, &want), "{got:?}");
    // 7.1 on 5.1: the sides on the backs.
    let got = first_frame(steps(8), 8, 48_000, 6, 48_000);
    assert!(
        close(&got, &[0.05, 0.1, 0.15, 0.2, 0.25 + 0.35, 0.3 + 0.4]),
        "{got:?}"
    );
    // On one channel, left and right are averaged.
    let got = first_frame(steps(6), 6, 48_000, 1, 48_000);
    assert!(close(&got, &[(want[0] + want[1]) / 2.0]), "{got:?}");
}

#[test]
fn a_stereo_sound_plays_on_the_first_two_of_six() {
    let got = first_frame(vec![0.25, -0.5], 2, 48_000, 6, 48_000);
    assert!(close(&got, &[0.25, -0.5, 0.0, 0.0, 0.0, 0.0]), "{got:?}");
}

#[test]
fn files_keep_up_to_eight_channels() {
    let six: Vec<i16> = (1..=6).map(|k| k * 1_000).collect();
    let s = crate::decode::decode(&crate::tests::wav16(6, 48_000, &six)).expect("read");
    assert_eq!((s.channels, s.frames()), (6, 1));
    let ten: Vec<i16> = (1..=10).map(|k| k * 1_000).collect();
    let s = crate::decode::decode(&crate::tests::wav16(10, 48_000, &ten)).expect("read");
    assert_eq!((s.channels, s.samples.len()), (8, 8));
    // Made sounds too; a streamed file is folded into two.
    let n = crate::sound(vec![0.0; 12], 48_000, 6);
    assert_eq!(crate::info(n), (48_000, 6, 2));
    let folded = crate::stream::stereo(&steps(6), 6);
    let h = std::f32::consts::FRAC_1_SQRT_2;
    assert!(
        close(&folded, &[0.05 + 0.4 * h, 0.1 + 0.45 * h]),
        "{folded:?}"
    );
}

#[test]
fn the_fake_list_stands_in_for_the_devices() {
    let fake = "output:2:Speakers;input:1:Mic;output:6:hw:CARD=X,DEV=0; output:x:Bad;speaker:2:No;output:2:";
    let outputs = parse_fake(fake, false);
    let device = |name: &str, channels| SoundDevice {
        name: name.into(),
        channels,
    };
    assert_eq!(
        outputs,
        [device("Speakers", 2), device("hw:CARD=X,DEV=0", 6)]
    );
    assert_eq!(parse_fake(fake, true), [device("Mic", 1)]);
    assert_eq!(alsa_channels("surround51:CARD=PCH,DEV=0"), 6);
    assert_eq!(alsa_channels("surround71:CARD=PCH,DEV=0"), 8);
    assert_eq!(alsa_channels("default"), 2);
}

#[test]
fn a_move_to_another_rate_keeps_the_sound_clock() {
    let (_add, handed) = sync_channel(4);
    let (to_free, _freed) = sync_channel(4);
    let clock = Arc::new(Clock::default());
    let mut mixer = Mixer::new(handed, to_free, clock.clone());
    mixer.rerate(48_000);
    let sound = Arc::new(SoundData {
        samples: vec![0.0; 8],
        channels: 1,
        rate: 48_000,
    });
    let mut v = Voice::new(sound, false, Arc::new(Controls::new(1.0, 0.0)));
    v.start = 4_800;
    mixer.voices.push(v);
    let mut out = vec![0.0f32; 480];
    mixer.period(&mut out, 1, 48_000);
    // At 44,100 a second, the same time is fewer frames, rounded up.
    mixer.rerate(44_100);
    assert_eq!(clock.frame.load(Ordering::Acquire), 441);
    assert_eq!(clock.rate.load(Ordering::Acquire), 44_100);
    assert_eq!(mixer.voices[0].start, 4_410);
}

#[cfg(target_os = "linux")]
#[test]
fn surround_frames_go_in_alsas_order() {
    let mut frame = steps(8);
    crate::device::system::alsa_order(&mut frame, 8);
    assert!(
        close(&frame, &[0.05, 0.1, 0.25, 0.3, 0.15, 0.2, 0.35, 0.4]),
        "{frame:?}"
    );
}
