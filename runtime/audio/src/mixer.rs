// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The mixer (decision 0114): every playing voice added into the
//! device's buffer, on the real-time thread, then bent under 1 by a soft
//! limiter (spec 14.27). It never allocates, locks or waits: a voice's
//! volume, ramp, pan, stop and seek are atomics the program sets, its
//! position one the mixer sets, and a finished voice goes back to the
//! program's side to be freed. A voice starts at a frame of the mixer's
//! clock, and its volume moves frame by frame, so both are exact to the
//! sample. A sound of more than two channels goes channel by channel to
//! the output's own, or folded into its front two (`add_channel`).

pub use crate::controls::Controls;
use crate::controls::Gain;
use crate::resample::{HALF, TAPS, blend, weights};
use std::sync::Arc;
use std::sync::atomic::Ordering;

/// The frames a streamed voice takes before its first is heard: the
/// filter's frames before it, and the one after.
pub(crate) const LEAD: f64 = (HALF + 1) as f64;

/// Where the soft limiter starts to bend the mix (spec 14.27).
pub const KNEE: f32 = 0.9;

/// The most channels a sound has (spec 14.27): 7.1.
pub const MOST_CHANNELS: u16 = 8;

/// A sound's samples: interleaved, one to `MOST_CHANNELS` channels, at
/// `rate` frames a second, each from -1 to 1.
#[derive(Debug)]
pub struct SoundData {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub rate: u32,
}

impl SoundData {
    /// How many frames (one sample of each channel) it has.
    pub fn frames(&self) -> usize {
        self.samples.len() / usize::from(self.channels.max(1))
    }

    /// Frame `k` of a sound of one or two channels, as left and right.
    fn frame(&self, k: usize) -> (f32, f32) {
        if self.channels == 2 {
            (self.samples[2 * k], self.samples[2 * k + 1])
        } else {
            (self.samples[k], self.samples[k])
        }
    }
}

/// A sound playing: where it is, in frames of the sound.
#[derive(Debug)]
pub struct Voice {
    pub(crate) sound: Arc<SoundData>,
    pub(crate) at: f64,
    pub(crate) looped: bool,
    pub(crate) controls: Arc<Controls>,
    /// Played from its file a piece at a time instead (`stream.rs`): the
    /// frames around where it is, from `at`'s 0 to 1.
    pub(crate) streaming: Option<Streaming>,
    /// The frame of the mixer's clock it starts at: one already mixed
    /// starts it at once.
    pub(crate) start: u64,
    gain: Gain,
}

impl Voice {
    /// `sound` from its start, as `controls` asks.
    pub(crate) fn new(sound: Arc<SoundData>, looped: bool, controls: Arc<Controls>) -> Voice {
        controls.set_length(sound.frames() as u64, sound.rate, looped);
        Voice::at_start(sound, looped, controls)
    }

    fn at_start(sound: Arc<SoundData>, looped: bool, controls: Arc<Controls>) -> Voice {
        Voice {
            sound,
            at: 0.0,
            looped,
            gain: Gain::of(&controls),
            controls,
            streaming: None,
            start: 0,
        }
    }

    /// The frames `source` gives, as `controls` asks.
    pub(crate) fn streamed(source: Arc<crate::stream::Stream>, controls: Arc<Controls>) -> Voice {
        let empty = Arc::new(SoundData {
            samples: Vec::new(),
            channels: 2,
            rate: source.rate,
        });
        Voice {
            at: LEAD,
            streaming: Some(Streaming::new(source)),
            ..Voice::at_start(empty, false, controls)
        }
    }
}

/// A voice's place in a stream: its source, the filter's frames around
/// it, and which frame of the file the next one taken is.
#[derive(Debug)]
pub struct Streaming {
    pub(crate) source: Arc<crate::stream::Stream>,
    pub(crate) frames: [(f32, f32); TAPS],
    pub(crate) next: u64,
}

impl Streaming {
    /// A voice's place at the start of `source`.
    pub(crate) fn new(source: Arc<crate::stream::Stream>) -> Streaming {
        Streaming {
            source,
            frames: [(0.0, 0.0); TAPS],
            next: 0,
        }
    }
}

impl std::fmt::Debug for crate::stream::Stream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Stream({} frames a second)", self.rate)
    }
}

/// The soft limiter: a sample up to `KNEE` as it is, one above bent
/// toward 1 and never past it, `KNEE + (1 - KNEE) * tanh((x - KNEE) / (1
/// - KNEE))`, the same below 0; what isn't a number is silence.
pub fn limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= KNEE {
        return x;
    }
    if x.is_nan() {
        return 0.0;
    }
    let bent = KNEE + (1.0 - KNEE) * ((a - KNEE) / (1.0 - KNEE)).tanh();
    bent.min(1.0).copysign(x)
}

/// Mixes `voices` into `out`, `channels` samples a frame at `rate` frames
/// a second, from silence; `from` is the clock's frame of `out`'s first.
/// A voice that ends or is stopped is marked done and given to `dead`.
pub fn mix(
    out: &mut [f32],
    channels: usize,
    rate: u32,
    from: u64,
    voices: &mut Vec<Voice>,
    dead: &mut impl FnMut(Voice),
) {
    out.fill(0.0);
    let channels = channels.max(1);
    let frames = (out.len() / channels) as u64;
    let mut i = 0;
    while i < voices.len() {
        let v = &mut voices[i];
        // One that starts later in this period, or after it.
        let wait = v.start.saturating_sub(from);
        let finished = if wait >= frames {
            v.controls.stop.load(Ordering::Relaxed)
        } else {
            let skip = wait as usize * channels;
            play_into(&mut out[skip..], channels, rate, v)
        };
        if finished {
            let v = voices.swap_remove(i);
            v.controls.done.store(true, Ordering::Release);
            dead(v);
        } else {
            i += 1;
        }
    }
    for s in out.iter_mut() {
        *s = limit(*s);
    }
}

/// Adds voice `v` into `out`, first moving it where a seek asked;
/// whether it finished.
fn play_into(out: &mut [f32], channels: usize, rate: u32, v: &mut Voice) -> bool {
    if v.controls.stop.load(Ordering::Relaxed) {
        return true;
    }
    v.gain.take(&v.controls, rate);
    if v.streaming.is_some() {
        return stream_into(out, channels, rate, v);
    }
    let frames = v.sound.frames();
    if frames == 0 {
        return true;
    }
    let per_ms = f64::from(v.sound.rate) / 1000.0;
    if let Some(ms) = v.controls.take_seek() {
        v.at = ms as f64 * per_ms;
    }
    let finished = sound_into(out, channels, rate, v, frames);
    v.controls.set_position(v.at.min(frames as f64) / per_ms);
    finished
}

/// Adds left `l` and right `r` into a frame of `out`.
#[inline]
fn add(frame: &mut [f32], l: f32, r: f32) {
    if frame.len() == 1 {
        frame[0] += (l + r) / 2.0;
    } else {
        frame[0] += l;
        frame[1] += r;
    }
}

/// The weight of a channel folded into a front side: -3 dB.
const FOLD: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Sample `x` of channel `k` of a sound of more than two channels, as
/// left and right on an output without that channel (spec 14.27): the
/// front two as they are, the centre (2) into both at -3 dB, the
/// low-frequency channel (3) left out, and the rest into the left (`k`
/// even) or the right (`k` odd) at -3 dB.
pub(crate) fn fold(k: usize, x: f32) -> (f32, f32) {
    match k {
        0 => (x, 0.0),
        1 => (0.0, x),
        2 => (x * FOLD, x * FOLD),
        3 => (0.0, 0.0),
        k if k % 2 == 0 => (x * FOLD, 0.0),
        _ => (0.0, x * FOLD),
    }
}

/// Adds sample `x` of channel `k` of a sound of more than two channels
/// into `frame`. An output of 6 or 8 channels (5.1 or 7.1) plays it on
/// its own channel, a 7.1 sound's sides on 5.1's backs; any other output
/// takes it folded into its front two (`fold`).
#[inline]
fn add_channel(frame: &mut [f32], k: usize, x: f32) {
    let surround = matches!(frame.len(), 6 | 8);
    if surround && k < frame.len() {
        frame[k] += x;
    } else if surround && k < 8 {
        frame[k - 2] += x;
    } else {
        let (l, r) = fold(k, x);
        add(frame, l, r);
    }
}

/// Frame `i` of a sound of `frames` frames, as the filter reads it: none
/// (silence) before the start and past the end, or for a looped sound
/// the frame at the other end.
#[inline]
fn frame_at(i: isize, frames: usize, looped: bool) -> Option<usize> {
    if (0..frames as isize).contains(&i) {
        Some(i as usize)
    } else if looped {
        Some(i.rem_euclid(frames as isize) as usize)
    } else {
        None
    }
}

/// Adds voice `v`, a sound of `frames` frames, into `out`; whether it
/// finished. At the device's rate its frames are taken as they are;
/// at another, through the resampler.
fn sound_into(out: &mut [f32], channels: usize, rate: u32, v: &mut Voice, frames: usize) -> bool {
    let step = f64::from(v.sound.rate) / f64::from(rate.max(1));
    let (sl, sr) = v.controls.sides();
    let wide = v.sound.channels > 2;
    for frame in out.chunks_mut(channels) {
        if v.at >= frames as f64 {
            if !v.looped {
                return true;
            }
            v.at -= frames as f64;
        }
        let g = v.gain.next();
        if wide {
            wide_frame(frame, v, frames, step, g);
            v.at += step;
            continue;
        }
        let k = v.at as usize;
        let t = v.at - k as f64;
        let (l, r) = if step == 1.0 && t == 0.0 {
            v.sound.frame(k)
        } else {
            let (sound, looped) = (&v.sound, v.looped);
            blend(t as f32, |j| {
                let i = (k + j) as isize - (HALF as isize - 1);
                frame_at(i, frames, looped).map_or((0.0, 0.0), |f| sound.frame(f))
            })
        };
        add(frame, l * g * sl, r * g * sr);
        v.at += step;
    }
    false
}

/// Adds the frame where voice `v` is, of a sound of more than two
/// channels and `frames` frames, at volume `g`, into `frame`, channel by
/// channel; `step` is the sound's frames to one of the output's. Pan
/// moves only sounds of one or two channels.
fn wide_frame(frame: &mut [f32], v: &Voice, frames: usize, step: f64, g: f32) {
    let n = usize::from(v.sound.channels);
    let s = &v.sound.samples;
    let k = v.at as usize;
    let t = v.at - k as f64;
    if step == 1.0 && t == 0.0 {
        for c in 0..n {
            add_channel(frame, c, s[k * n + c] * g);
        }
        return;
    }
    let w = weights(t as f32);
    for c in 0..n {
        let mut x = 0.0;
        for (j, wj) in w.iter().enumerate() {
            let i = (k + j) as isize - (HALF as isize - 1);
            if let Some(f) = frame_at(i, frames, v.looped) {
                x += wj * s[f * n + c];
            }
        }
        add_channel(frame, c, x * g);
    }
}

/// Adds streamed voice `v` into `out`, frame by frame from its ring;
/// whether it finished. An empty ring that hasn't ended gives silence.
fn stream_into(out: &mut [f32], channels: usize, rate: u32, v: &mut Voice) -> bool {
    let (sl, sr) = v.controls.sides();
    let Some(st) = v.streaming.as_mut() else {
        return true;
    };
    let step = f64::from(st.source.rate) / f64::from(rate.max(1));
    for frame in out.chunks_mut(channels) {
        while v.at >= 1.0 {
            let next = match st.source.pop_frame(&mut st.next) {
                Some(f) => f,
                None if st.source.ended.load(Ordering::Acquire) => return true,
                None => (0.0, 0.0),
            };
            st.frames.copy_within(1.., 0);
            st.frames[TAPS - 1] = next;
            v.at -= 1.0;
        }
        let (l, r) = if step == 1.0 && v.at == 0.0 {
            st.frames[HALF - 1]
        } else {
            let frames = &st.frames;
            blend(v.at as f32, |j| frames[j])
        };
        let g = v.gain.next();
        add(frame, l * g * sl, r * g * sr);
        v.at += step;
    }
    // The frame played is `LEAD` before the next taken. A seek the
    // decoder hasn't made yet keeps the place it asked for.
    if !v.controls.seeking() {
        let at = st.next as f64 - LEAD + v.at;
        v.controls
            .set_position(at * 1000.0 / f64::from(st.source.rate.max(1)));
    }
    false
}
