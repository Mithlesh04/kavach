// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The mixer for games (spec 14.27), on rendered buffers with no sound
//! device: a voice started at an exact frame, volume ramps exact to the
//! frame, the soft limiter's curve, a thousand voices, and the
//! resampler's error.

use crate::device::{FIRST_ROOM, Handed, Mixer};
use crate::mixer::{Controls, KNEE, SoundData, Voice, limit, mix};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::sync_channel;

/// A voice of `samples` (mono) at `rate`, at volume 1.
fn voice(samples: Vec<f32>, rate: u32, looped: bool) -> (Voice, Arc<Controls>) {
    let controls = Arc::new(Controls::new(1.0, 0.0));
    let sound = Arc::new(SoundData {
        samples,
        channels: 1,
        rate,
    });
    (Voice::new(sound, looped, controls.clone()), controls)
}

#[test]
fn a_voice_starts_at_the_frame_asked() {
    let (mut v, c) = voice(vec![0.5, 0.25], 48_000, false);
    v.start = 100;
    let mut voices = vec![v];
    // Not in the first period: silent, and still waiting.
    let mut out = vec![9.0f32; 64];
    mix(&mut out, 1, 48_000, 0, &mut voices, &mut |_| {});
    assert!(out.iter().all(|s| *s == 0.0) && voices.len() == 1);
    // Frame 100 is the 37th of the period from frame 64.
    mix(&mut out, 1, 48_000, 64, &mut voices, &mut |_| {});
    assert_eq!(out[35..39], [0.0, 0.5, 0.25, 0.0]);
    assert!(voices.is_empty(), "played out");
    // One whose frame has passed starts at once; one stopped before its
    // frame ends without a sound.
    let (mut late, _) = voice(vec![0.5], 48_000, false);
    late.start = 10;
    let (mut never, c2) = voice(vec![0.5], 48_000, false);
    never.start = 1_000;
    c2.stop.store(true, Ordering::Relaxed);
    let mut voices = vec![late, never];
    mix(&mut out, 1, 48_000, 500, &mut voices, &mut |_| {});
    assert_eq!(out[..2], [0.5, 0.0]);
    assert!(voices.is_empty());
    assert!(c.done.load(Ordering::Acquire) && c2.done.load(Ordering::Acquire));
}

#[test]
fn a_ramp_moves_the_volume_frame_by_frame() {
    // At 1,000 frames a second, 0.004 seconds is 4 frames.
    let (v, c) = voice(vec![0.5; 100], 1_000, false);
    c.set_volume(0.0);
    c.ramp_to(1.0, 0.004);
    let mut voices = vec![v];
    let mut out = vec![0.0f32; 6];
    mix(&mut out, 1, 1_000, 0, &mut voices, &mut |_| {});
    assert_eq!(out, [0.125, 0.25, 0.375, 0.5, 0.5, 0.5]);
    // A new ramp starts from where the volume is; `set_volume` jumps.
    c.ramp_to(0.5, 0.002);
    mix(&mut out, 1, 1_000, 6, &mut voices, &mut |_| {});
    assert_eq!(out, [0.375, 0.25, 0.25, 0.25, 0.25, 0.25]);
    c.ramp_to(1.0, 1.0);
    mix(&mut out[..2], 1, 1_000, 12, &mut voices, &mut |_| {});
    c.set_volume(0.0);
    mix(&mut out, 1, 1_000, 14, &mut voices, &mut |_| {});
    assert_eq!(out, [0.0; 6]);
}

#[test]
fn a_ramp_asked_before_a_voice_starts_starts_with_it() {
    let (mut v, c) = voice(vec![0.5; 10], 1_000, false);
    v.start = 3;
    c.set_volume(0.0);
    c.ramp_to(1.0, 0.002);
    let mut voices = vec![v];
    let mut out = vec![0.0f32; 6];
    mix(&mut out, 1, 1_000, 0, &mut voices, &mut |_| {});
    assert_eq!(out, [0.0, 0.0, 0.0, 0.25, 0.5, 0.5]);
}

#[test]
fn the_limiter_leaves_quiet_sound_and_bends_loud_sound_under_one() {
    for x in [0.0, 0.3, -0.7, KNEE, -KNEE] {
        assert_eq!(limit(x), x);
    }
    let mut before = limit(-50.0);
    for i in -5_000..=5_000 {
        let x = i as f32 / 100.0;
        let y = limit(x);
        assert!(y >= before, "rises at {x}");
        assert!((-1.0..=1.0).contains(&y), "under 1 at {x}");
        assert_eq!(limit(-x), -y, "the same below 0");
        before = y;
    }
    // Smooth at the knee: just above it, nearly as it is.
    assert!((limit(KNEE + 0.001) - (KNEE + 0.001)).abs() < 1e-5);
    assert!((limit(1.0) - (KNEE + (1.0 - KNEE) * 1f32.tanh())).abs() < 1e-6);
    assert_eq!(limit(f32::INFINITY), 1.0);
    assert_eq!(limit(f32::NAN), 0.0);
}

#[test]
fn a_thousand_voices_play_and_the_mixer_makes_no_list() {
    let (add, handed) = sync_channel(2_048);
    let (to_free, freed) = sync_channel(2_048);
    let mut mixer = Mixer::new(handed, to_free, Arc::new(AtomicU64::new(0)));
    // The program's side: a longer list before the mixer's would fill.
    let mut room = 0;
    let mut longest = 0;
    for playing in 0..1_000 {
        if let Some(list) = crate::longer_list(&mut room, playing) {
            longest = list.capacity();
            add.send(Handed::List(list)).unwrap();
        }
        let (v, _) = voice(vec![0.0005; 8], 48_000, true);
        add.send(Handed::Voice(v)).unwrap();
    }
    assert_eq!(room, 4 * FIRST_ROOM);
    let mut out = vec![0.0f32; 2 * 8];
    mixer.period(&mut out, 2, 48_000);
    assert_eq!(mixer.voices.len(), 1_000);
    assert_eq!(
        mixer.voices.capacity(),
        longest,
        "the list handed, not one made"
    );
    for s in &out {
        assert!((s - 0.5).abs() < 1e-4, "a thousand voices add up: {s}");
    }
    // The two shorter lists came back to be freed.
    let lists = freed
        .try_iter()
        .filter(|h| matches!(h, Handed::List(_)))
        .count();
    assert_eq!(lists, 2);
}

#[test]
fn the_clock_moves_by_each_period_and_maps_to_the_mixers_frames() {
    let (_add, handed) = sync_channel(4);
    let (to_free, _freed) = sync_channel(4);
    let clock = Arc::new(AtomicU64::new(0));
    let mut mixer = Mixer::new(handed, to_free, clock.clone());
    let mut out = vec![0.0f32; 2 * 441];
    mixer.period(&mut out, 2, 44_100);
    mixer.period(&mut out, 2, 44_100);
    assert_eq!(clock.load(Ordering::Acquire), 882);
    // The sound clock counts 48,000 a second; the mixer's, its rate.
    assert_eq!(crate::mixer_frame(48_000, 44_100), 44_100);
    assert_eq!(crate::mixer_frame(1, 44_100), 1, "the first not before");
    assert_eq!(crate::mixer_frame(480, 48_000), 480);
    assert_eq!(crate::mixer_frame(-5, 48_000), 0);
}

/// The largest difference between a sine of `hz` at 44,100 frames a
/// second played at 48,000, and the sine itself; then the same with the
/// blend between two frames the mixer used before.
fn sine_error(hz: f64) -> (f32, f32) {
    let wave = |t: f64| (0.5 * (2.0 * std::f64::consts::PI * hz * t).sin()) as f32;
    let samples: Vec<f32> = (0..4_410).map(|k| wave(k as f64 / 44_100.0)).collect();
    let (v, _) = voice(samples.clone(), 44_100, false);
    let mut voices = vec![v];
    let mut out = vec![0.0f32; 4_000];
    mix(&mut out, 1, 48_000, 0, &mut voices, &mut |_| {});
    let (mut sinc, mut linear) = (0.0f32, 0.0f32);
    // Away from the ends, where the filter reads silence.
    for (n, got) in out.iter().enumerate().take(3_900).skip(100) {
        let t = n as f64 / 48_000.0;
        sinc = sinc.max((got - wave(t)).abs());
        let at = t * 44_100.0;
        let (k, f) = (at as usize, (at - at.floor()) as f32);
        let blended = samples[k] + (samples[k + 1] - samples[k]) * f;
        linear = linear.max((blended - wave(t)).abs());
    }
    (sinc, linear)
}

#[test]
fn the_resampler_stays_close_to_the_sound() {
    for (hz, most) in [(1_000.0, 2e-3), (8_000.0, 3e-3)] {
        let (sinc, linear) = sine_error(hz);
        assert!(sinc < most, "{hz} Hz: {sinc}");
        if hz > 5_000.0 {
            assert!(sinc * 5.0 < linear, "{hz} Hz: {sinc}, linear {linear}");
        }
    }
}

#[test]
fn a_streamed_voice_at_another_rate_goes_through_the_resampler() {
    let source = crate::stream::fed();
    let frames: Vec<f32> = (0..400).flat_map(|_| [0.5, -0.25]).collect();
    source.ring.write(frames.into_iter());
    let controls = Arc::new(Controls::new(1.0, 0.0));
    let mut voices = vec![Voice::streamed(source, controls)];
    let mut out = vec![0.0f32; 2 * 200];
    // The fed voice is at 48,000; the device here at 44,100.
    mix(&mut out, 2, 44_100, 0, &mut voices, &mut |_| {});
    for k in 20..200 {
        let (l, r) = (out[2 * k], out[2 * k + 1]);
        assert!(
            (l - 0.5).abs() < 1e-4 && (r + 0.25).abs() < 1e-4,
            "frame {k}"
        );
    }
}
