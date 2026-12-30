// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Video for `std.video` (spec 14.38, decision 0214): pictures into
//! H.264 or AV1 packets, sound into AAC packets, and packets back into
//! pictures (`decoding.rs`), through the system's own encoders and
//! decoders, which use the GPU's video hardware where it has some.
//! Windows has them through Media Foundation (`media_foundation.rs`,
//! `mf_decoder.rs`), Linux H.264 through VA-API (`va_encoder.rs`,
//! `va_decoder.rs`, decision 0331); other systems have none yet, so
//! every encoder and decoder there is refused. Encoders are kept by number, as the
//! interpreter and native code hold them; the packets an encoder made
//! wait in it until they are taken.

#[cfg(any(windows, target_os = "linux", test))]
mod bits;
mod convert;
mod decoding;
#[cfg(windows)]
mod formats;
#[cfg(any(target_os = "linux", test))]
mod h264_refs;
#[cfg(any(windows, target_os = "linux", test))]
mod h264_sets;
#[cfg(any(target_os = "linux", test))]
mod h264_slice;
#[cfg(windows)]
mod media_foundation;
#[cfg(windows)]
mod mf_decoder;
mod packets;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_h264;
#[cfg(target_os = "linux")]
mod va;
#[cfg(target_os = "linux")]
mod va_decoder;
#[cfg(target_os = "linux")]
mod va_encoder;
#[cfg(target_os = "linux")]
mod va_types;

pub use decoding::{Fault, decode, decoder, drop_decoder, finish_decoding, picture};
#[cfg(windows)]
use media_foundation as system;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
#[cfg(target_os = "linux")]
use va_encoder as system;

/// What an encoder makes: spec 14.38's `VideoCodec`, and AAC.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    H264,
    Av1,
    Aac,
}

/// Where no system encoder is built yet: every encoder is refused.
#[cfg(not(any(windows, target_os = "linux")))]
mod system {
    use super::Codec;

    pub(crate) struct Out {
        pub data: Vec<u8>,
        pub time: i64,
        pub key: bool,
    }

    pub(crate) struct Encoder {
        pub(crate) header: Vec<u8>,
    }

    impl Encoder {
        pub(crate) fn video(_: Codec, _: u32, _: u32, _: u32, _: u32) -> Result<Self, String> {
            Err("video encoding isn't built for this system yet".into())
        }

        pub(crate) fn aac(_: u32, _: u32, _: u32) -> Result<Self, String> {
            Err("AAC encoding isn't built for this system yet".into())
        }

        pub(crate) fn push(&mut self, _: &[u8], _: i64, _: i64) -> Result<Vec<Out>, String> {
            Ok(Vec::new())
        }

        pub(crate) fn drain(&mut self) -> Result<Vec<Out>, String> {
            Ok(Vec::new())
        }
    }
}

/// 100-nanosecond units in a second, Media Foundation's clock.
const TICKS: i64 = 10_000_000;

/// Frames in an AAC packet.
const AAC_FRAMES: usize = 1024;

/// One encoder and the packets it made that wait to be taken.
struct Kept {
    encoder: system::Encoder,
    codec: Codec,
    /// Pictures a second, or sound frames a second for AAC.
    rate: i64,
    channels: usize,
    width: usize,
    height: usize,
    /// Pictures, or sound frames, handed in.
    given: i64,
    /// AAC packets given out.
    made: i64,
    /// Sound waiting for a whole packet's frames.
    held: Vec<i16>,
    finished: bool,
    ready: VecDeque<Vec<u8>>,
}

#[derive(Default)]
struct Store {
    next: i64,
    kept: HashMap<i64, Arc<Mutex<Kept>>>,
}

fn store() -> MutexGuard<'static, Store> {
    static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);
    STORE.lock().unwrap_or_else(|e| e.into_inner())
}

fn keep(kept: Kept) -> i64 {
    let mut s = store();
    s.next += 1;
    let n = s.next;
    s.kept.insert(n, Arc::new(Mutex::new(kept)));
    n
}

/// Encoder `n`, locked for one call.
fn with<R>(n: i64, f: impl FnOnce(&mut Kept) -> Result<R, String>) -> Result<R, String> {
    let Some(kept) = store().kept.get(&n).cloned() else {
        return Err("the encoder is gone".into());
    };
    let mut k = kept.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut k)
}

fn kept(encoder: system::Encoder, codec: Codec, rate: u32, channels: usize) -> Kept {
    Kept {
        encoder,
        codec,
        rate: i64::from(rate),
        channels,
        width: 0,
        height: 0,
        given: 0,
        made: 0,
        held: Vec::new(),
        finished: false,
        ready: VecDeque::new(),
    }
}

/// An encoder of `width` × `height` pictures (even, 64 to 4,096), `fps`
/// a second, into `codec`'s packets (H.264 or AV1), at the bit rate spec
/// 14.38 gives: its number, or why there is none.
pub fn encoder(codec: Codec, width: u32, height: u32, fps: u32) -> Result<i64, String> {
    if codec == Codec::Aac || width % 2 + height % 2 != 0 || !(1..=240).contains(&fps) {
        return Err("no such encoder".into());
    }
    let bitrate = u64::from(width) * u64::from(height) * u64::from(fps) / 8;
    let bitrate = u32::try_from(bitrate).unwrap_or(u32::MAX);
    let made = system::Encoder::video(codec, width, height, fps, bitrate)?;
    let mut k = kept(made, codec, fps, 0);
    (k.width, k.height) = (width as usize, height as usize);
    Ok(keep(k))
}

/// An AAC-LC encoder of sound at `rate` frames a second with 1 or 2
/// `channels`, at 128 kb/s for stereo and 96 kb/s for mono.
pub fn aac_encoder(rate: u32, channels: u32) -> Result<i64, String> {
    if !matches!(rate, 44_100 | 48_000) || !(1..=2).contains(&channels) {
        return Err("no such encoder".into());
    }
    let bitrate = if channels == 2 { 128_000 } else { 96_000 };
    let made = system::Encoder::aac(rate, channels, bitrate)?;
    Ok(keep(kept(made, Codec::Aac, rate, channels as usize)))
}

/// Keeps `outs` as packets, each as spec 14.38 gives it: their `at` and
/// whether each is key, two numbers a packet.
fn take_in(k: &mut Kept, outs: Vec<system::Out>) -> Vec<i64> {
    let mut info = Vec::with_capacity(outs.len() * 2);
    for out in outs {
        let (data, at, key) = match k.codec {
            Codec::Aac => {
                k.made += 1;
                (out.data, (k.made - 1) * AAC_FRAMES as i64, true)
            }
            Codec::H264 => {
                let key = out.key || packets::h264_key(&out.data);
                (
                    packets::h264(&out.data, key, &k.encoder.header),
                    at_of(out.time, k.rate),
                    key,
                )
            }
            Codec::Av1 => (packets::av1(&out.data), at_of(out.time, k.rate), out.key),
        };
        k.ready.push_back(data);
        info.extend([at, i64::from(key)]);
    }
    info
}

/// The number of the picture shown at `time`, at `fps` a second.
fn at_of(time: i64, fps: i64) -> i64 {
    (time * fps + TICKS / 2) / TICKS
}

/// Hands encoder `n` the next picture, `rgba` (four bytes a pixel, row
/// by row from the top, of the encoder's size): `at` and key (0 or 1)
/// for each packet ready, which `take` gives in turn.
pub fn encode(n: i64, rgba: &[u8]) -> Result<Vec<i64>, String> {
    with(n, |k| {
        if k.finished || k.codec == Codec::Aac || rgba.len() != k.width * k.height * 4 {
            return Err("not a picture for this encoder".into());
        }
        let picture = convert::nv12(rgba, k.width, k.height);
        let time = k.given * TICKS / k.rate;
        let next = (k.given + 1) * TICKS / k.rate;
        k.given += 1;
        let outs = k.encoder.push(&picture, time, next - time)?;
        Ok(take_in(k, outs))
    })
}

/// Hands AAC encoder `n` more sound, `samples` interleaved with its
/// channels: `at` and key for each packet ready, as `encode` gives.
/// Frames short of a packet wait for the next call or `finish`.
pub fn aac_encode(n: i64, samples: &[f32]) -> Result<Vec<i64>, String> {
    with(n, |k| {
        if k.finished || k.codec != Codec::Aac {
            return Err("not sound for this encoder".into());
        }
        k.held.extend(samples.iter().map(|s| convert::sample16(*s)));
        let mut info = Vec::new();
        let whole = AAC_FRAMES * k.channels;
        while k.held.len() >= whole {
            let packet: Vec<i16> = k.held.drain(..whole).collect();
            info.extend(push_sound(k, &packet)?);
        }
        Ok(info)
    })
}

/// One packet's frames of sound into AAC encoder `k`.
fn push_sound(k: &mut Kept, packet: &[i16]) -> Result<Vec<i64>, String> {
    let time = k.given * TICKS / k.rate;
    k.given += AAC_FRAMES as i64;
    let next = k.given * TICKS / k.rate;
    let outs = k.encoder.push(&convert::pcm16(packet), time, next - time)?;
    Ok(take_in(k, outs))
}

/// Ends encoder `n`'s stream: `at` and key for each packet of what it
/// still held, as `encode` gives. Sound short of a packet is filled out
/// with silence.
pub fn finish(n: i64) -> Result<Vec<i64>, String> {
    with(n, |k| {
        if k.finished {
            return Err("the stream has ended".into());
        }
        k.finished = true;
        let mut info = Vec::new();
        if !k.held.is_empty() {
            let mut packet = std::mem::take(&mut k.held);
            packet.resize(AAC_FRAMES * k.channels, 0);
            info.extend(push_sound(k, &packet)?);
        }
        let outs = k.encoder.drain()?;
        info.extend(take_in(k, outs));
        Ok(info)
    })
}

/// Whether encoder `n`'s stream has ended; true once it is gone.
pub fn finished(n: i64) -> bool {
    with(n, |k| Ok(k.finished)).unwrap_or(true)
}

/// The bytes of encoder `n`'s next packet waiting to be taken; empty
/// when none waits.
pub fn take(n: i64) -> Vec<u8> {
    with(n, |k| Ok(k.ready.pop_front().unwrap_or_default())).unwrap_or_default()
}

/// Lets encoder `n` go, with the packets it still held.
pub fn drop_encoder(n: i64) {
    let gone = store().kept.remove(&n);
    drop(gone);
}
