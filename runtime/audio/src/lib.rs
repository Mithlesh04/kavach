// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Sound for `std.audio` (spec 14.27, decision 0114), through `cpal`, or
//! on Linux through ALSA loaded on first use (`alsa.rs`, decision 0151):
//! sounds and voices by number, as the interpreter and native code call
//! them. The program's side keeps the sounds and each voice's controls;
//! the mixer (`mixer.rs`, with `resample.rs`) plays on the device's
//! real-time thread (`device.rs`). Decoding is `decode.rs` and `coded.rs`,
//! Opus `opus.rs`, single AAC packets `aac.rs`, the microphone `input.rs`,
//! and the list of outputs and inputs `devices.rs`.

mod aac;
#[cfg(target_os = "linux")]
mod alsa;
mod coded;
mod controls;
mod decode;
mod device;
mod devices;
mod input;
pub mod mixer;
mod opus;
mod resample;
mod stream;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_channels;
#[cfg(test)]
mod tests_coded;
#[cfg(test)]
mod tests_mixer;
#[cfg(test)]
mod tests_opus;

pub use aac::{decode as aac_decode, decoder as aac_decoder, drop_decoder as drop_aac};
pub use opus::{
    decode as opus_decode, decoder as opus_decoder, drop_coder as drop_opus, encode as opus_encode,
    encoder as opus_encoder,
};

use device::Handed;
pub use devices::SoundDevice;
use mixer::{Controls, SoundData, Voice};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

#[derive(Default)]
struct Store {
    sounds: HashMap<i64, Arc<SoundData>>,
    voices: HashMap<i64, Arc<Controls>>,
    recordings: HashMap<i64, input::Listening>,
    next: i64,
    /// The voices the mixer's list has room for: 0 until the first
    /// longer one, for `device::FIRST_ROOM`.
    room: usize,
}

fn store() -> MutexGuard<'static, Store> {
    static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
    STORE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Frees what the mixer finished with, here, off its thread; and forgets
/// voices that are done.
fn tidy(s: &mut Store) {
    if let Ok(out) = device::output()
        && let Ok(freed) = out.freed.lock()
    {
        while freed.try_recv().is_ok() {}
    }
    s.voices.retain(|_, c| !c.done.load(Ordering::Acquire));
}

/// The longer list the mixer needs before one more voice, when the
/// voices playing, `playing`, fill its `room` (0 for the first); `room`
/// then says the longer one's.
fn longer_list(room: &mut usize, playing: usize) -> Option<Vec<Voice>> {
    let now = (*room).max(device::FIRST_ROOM);
    *room = now;
    (playing >= now).then(|| {
        *room = now * 2;
        Vec::with_capacity(now * 2)
    })
}

/// Hands `voice` to the mixer of `out`, a longer list first when it
/// needs one, and keeps its controls: its number. Never more voices
/// than the mixer has room for, so it never makes a list itself.
fn hand(out: &device::Output, s: &mut Store, voice: Voice) -> Result<i64, String> {
    tidy(s);
    let mut room = s.room;
    if let Some(list) = longer_list(&mut room, s.voices.len()) {
        out.hand(Handed::List(list))?;
    }
    s.room = room;
    let controls = voice.controls.clone();
    out.hand(Handed::Voice(voice))?;
    s.next += 1;
    let v = s.next;
    s.voices.insert(v, controls);
    Ok(v)
}

fn keep(sound: SoundData) -> i64 {
    let mut s = store();
    s.next += 1;
    let n = s.next;
    s.sounds.insert(n, Arc::new(sound));
    n
}

/// A sound of `samples` (interleaved, `channels` of 1 to 8, each from -1
/// to 1) at `rate` frames a second: its number.
pub fn sound(samples: Vec<f32>, rate: u32, channels: u16) -> i64 {
    let channels = channels.clamp(1, mixer::MOST_CHANNELS);
    let mut samples = samples;
    samples.truncate(samples.len() - samples.len() % usize::from(channels));
    for x in &mut samples {
        *x = if x.is_nan() { 0.0 } else { x.clamp(-1.0, 1.0) };
    }
    keep(SoundData {
        samples,
        channels,
        rate: rate.clamp(1_000, 384_000),
    })
}

/// The sound in a WAV, Ogg (Vorbis or Opus), MP3, AAC or FLAC file: its number, or
/// why not.
pub fn decode(bytes: &[u8]) -> Result<i64, String> {
    decode::decode(bytes).map(keep)
}

/// Sound `n`'s rate, channels and frames; zeros once it is gone.
pub fn info(n: i64) -> (i64, i64, i64) {
    store().sounds.get(&n).map_or((0, 0, 0), |s| {
        (i64::from(s.rate), i64::from(s.channels), s.frames() as i64)
    })
}

/// Sound `n`'s samples, interleaved with its channels: `sound.samples()`
/// (spec 14.27), and for an encoder (spec 14.38); none once it is gone.
pub fn samples(n: i64) -> Vec<f32> {
    let sound = store().sounds.get(&n).cloned();
    sound.map(|s| s.samples.clone()).unwrap_or_default()
}

/// Lets sound `n` go; voices playing it play on.
pub fn drop_sound(n: i64) {
    store().sounds.remove(&n);
}

/// Controls at `volume` and `pan`, each kept in its range.
fn controls_at(volume: f64, pan: f64) -> Arc<Controls> {
    let controls = Controls::new(1.0, 0.0);
    controls.set_volume(volume as f32);
    controls.set_pan(pan as f32);
    Arc::new(controls)
}

/// The frames of the sound clock (spec 14.27) in a second.
const CLOCK_RATE: u64 = stream::VOICE_RATE as u64;

/// The sound clock (`audio.now()`, spec 14.27): the frame the mixer makes
/// next, at 48,000 a second since the output opened; 0 where nothing can
/// play.
pub fn now() -> i64 {
    device::output().map_or(0, |out| {
        let (frame, rate) = out.clock();
        (u128::from(frame) * u128::from(CLOCK_RATE) / u128::from(rate.max(1))) as i64
    })
}

/// Frame `at` of the sound clock as a frame of the mixer's, at `rate`:
/// the first not before it.
fn mixer_frame(at: i64, rate: u32) -> u64 {
    let at = u128::from(at.max(0) as u64) * u128::from(rate);
    at.div_ceil(u128::from(CLOCK_RATE))
        .min(u128::from(u64::MAX)) as u64
}

/// Plays sound `n` at `volume` (0 is silent, 1 as it is) and `pan` (-1
/// left to 1 right), from its start, over and over when `looped`, from
/// frame `at` of the sound clock (0, or one passed, at once): the voice's
/// number, or why nothing can play.
pub fn play(n: i64, volume: f64, pan: f64, looped: bool, at: i64) -> Result<i64, String> {
    let out = device::output()?;
    let mut s = store();
    let sound = s.sounds.get(&n).cloned().ok_or("this sound is gone")?;
    let mut voice = Voice::new(sound, looped, controls_at(volume, pan));
    voice.start = mixer_frame(at, out.clock().1);
    hand(out, &mut s, voice)
}

/// Plays the sound file at `path`, of a kind `decode` reads, a piece at
/// a time, as `play` plays a sound (spec 14.27): the voice's number; or
/// why not, a file that can't be read first (`Err(Ok(..))`), then no
/// device (`Err(Err(..))`).
pub fn stream(
    path: &str,
    volume: f64,
    pan: f64,
    looped: bool,
) -> Result<i64, Result<String, String>> {
    let controls = controls_at(volume, pan);
    let source = stream::start(path, looped, controls.clone()).map_err(Ok)?;
    let handed = device::output()
        .and_then(|out| hand(out, &mut store(), Voice::streamed(source, controls.clone())));
    // The decoder thread stops with its voice.
    if handed.is_err() {
        controls.stop.store(true, Ordering::Relaxed);
    }
    handed.map_err(Err)
}

/// Voice `v`'s controls, while it plays.
fn controls(v: i64) -> Option<Arc<Controls>> {
    store().voices.get(&v).cloned()
}

/// Stops voice `v`; nothing for one that ended.
pub fn stop(v: i64) {
    if let Some(c) = controls(v) {
        c.stop.store(true, Ordering::Relaxed);
    }
}

/// Voice `v`'s volume from now on.
pub fn set_volume(v: i64, volume: f64) {
    if let Some(c) = controls(v) {
        c.set_volume(volume as f32);
    }
}

/// Voice `v`'s volume moving in a straight line to `volume` over
/// `seconds`, frame by frame (spec 14.27).
pub fn ramp(v: i64, volume: f64, seconds: f64) {
    if let Some(c) = controls(v) {
        c.ramp_to(volume as f32, seconds);
    }
}

/// Voice `v`'s pan from now on.
pub fn set_pan(v: i64, pan: f64) {
    if let Some(c) = controls(v) {
        c.set_pan(pan as f32);
    }
}

/// Moves voice `v` to `ms` milliseconds from its sound's start (spec
/// 14.27); nothing for a voice the program fills, or one that ended.
pub fn seek(v: i64, ms: f64) {
    if fed_voices().contains_key(&v) {
        return;
    }
    if let Some(c) = controls(v) {
        c.seek_to(ms.max(0.0) as u64);
    }
}

/// Where voice `v` is, in milliseconds from its sound's start; 0 once it
/// has ended or was stopped.
pub fn position_ms(v: i64) -> i64 {
    controls(v)
        .filter(|c| !c.done.load(Ordering::Acquire) && !c.stop.load(Ordering::Relaxed))
        .map_or(0, |c| c.position_ms() as i64)
}

/// Whether voice `v` still plays.
pub fn playing(v: i64) -> bool {
    controls(v).is_some_and(|c| !c.done.load(Ordering::Acquire))
}

/// The outputs, or the inputs, the system has, its default first (spec
/// 14.27).
pub fn devices(inputs: bool) -> Vec<SoundDevice> {
    devices::list(inputs)
}

/// Plays all sound, from now on, on the output named `name` (`""`: the
/// system's default), voices already playing with it; or why not, the
/// sound staying where it was (spec 14.27).
pub fn use_output(name: &str) -> Result<(), String> {
    let to = devices::find(name, false)?;
    device::output()?.switch(to)
}

/// Starts recording from the input named `device` (`""`: the system's
/// default microphone): the recording's number, or why it can't.
pub fn listen(device: &str) -> Result<i64, String> {
    let recording = input::listen(devices::find(device, true)?)?;
    let mut s = store();
    s.next += 1;
    let n = s.next;
    s.recordings.insert(n, recording);
    Ok(n)
}

/// What recording `n` heard since the last take, as a new sound's number;
/// an empty sound once the recording is gone.
pub fn take(n: i64) -> i64 {
    let (samples, rate, channels) = match store().recordings.get(&n) {
        Some(r) => (r.ring.take(), r.rate, r.channels),
        None => (Vec::new(), 48_000, 1),
    };
    keep(SoundData {
        samples,
        channels,
        rate,
    })
}

/// Stops recording `n`; what it heard stays to be taken.
pub fn stop_listening(n: i64) {
    if let Some(r) = store().recordings.get(&n) {
        r.stop();
    }
}

/// Lets recording `n` go, stopping it.
pub fn drop_recording(n: i64) {
    if let Some(r) = store().recordings.remove(&n) {
        r.stop();
    }
}

/// Records `seconds` (at most an hour) from the input named `device`
/// (`""`: the default) and gives the sound's number, taking every second
/// so the ring never fills.
pub fn record(seconds: f64, device: &str) -> Result<i64, String> {
    let seconds = seconds.clamp(0.0, 3600.0);
    let recording = input::listen(devices::find(device, true)?)?;
    let (rate, channels) = (recording.rate, recording.channels);
    let want = (seconds * f64::from(rate)) as usize * usize::from(channels);
    let start = std::time::Instant::now();
    let mut samples = Vec::with_capacity(want);
    while samples.len() < want {
        let left = seconds - start.elapsed().as_secs_f64();
        std::thread::sleep(std::time::Duration::from_secs_f64(left.clamp(0.001, 1.0)));
        samples.extend(recording.ring.take());
        if left <= 0.0 && samples.len() < want {
            // The device gave less than asked for: what it gave.
            break;
        }
    }
    recording.stop();
    samples.truncate(want);
    Ok(keep(SoundData {
        samples,
        channels,
        rate,
    }))
}

/// Starts a voice the program fills itself (`audio.voice`, spec 14.27),
/// at `volume` and `pan`: its number, or why nothing can play.
pub fn voice(volume: f64, pan: f64) -> Result<i64, String> {
    let out = device::output()?;
    let source = stream::fed();
    let voice = Voice::streamed(source.clone(), controls_at(volume, pan));
    let v = hand(out, &mut store(), voice)?;
    fed_voices().insert(v, source);
    Ok(v)
}

fn fed_voices() -> MutexGuard<'static, HashMap<i64, Arc<stream::Stream>>> {
    static FED: OnceLock<Mutex<HashMap<i64, Arc<stream::Stream>>>> = OnceLock::new();
    FED.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// How many frames voice `v` takes now to be about 50 ms ahead; none for
/// a voice that isn't one the program fills, or has stopped.
pub fn voice_room(v: i64) -> i64 {
    if !playing(v) {
        fed_voices().remove(&v);
        return 0;
    }
    // Stopped, though the mixer may not have let it go yet.
    if controls(v).is_some_and(|c| c.stop.load(Ordering::Relaxed)) {
        return 0;
    }
    fed_voices().get(&v).map_or(0, |s| stream::room(s) as i64)
}

/// Queues `samples` (left and right in turn) on voice `v`; what doesn't
/// fit is dropped.
pub fn voice_feed(v: i64, samples: &[f32]) {
    if let Some(s) = fed_voices().get(&v) {
        let whole = samples.len() & !1;
        s.ring.write(samples[..whole].iter().copied());
    }
}
