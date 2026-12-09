// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Sound files into samples (decision 0114): WAV, read here, and Ogg
//! Vorbis, MP3, AAC and FLAC, through Symphonia (`coded.rs`, decision
//! 0193), and Ogg Opus through libopus (decision 0210). A file of more
//! than eight channels keeps its first eight.

use crate::mixer::{MOST_CHANNELS, SoundData};

/// The samples of a WAV, Ogg (Vorbis or Opus), MP3, AAC or FLAC file, told apart
/// by their first bytes; or why it can't be read.
pub fn decode(bytes: &[u8]) -> Result<SoundData, String> {
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        wav(bytes)
    } else if let Some(kind) = crate::coded::sniff(bytes) {
        crate::coded::decode(bytes, kind)
    } else {
        Err(NOT_SOUND.into())
    }
}

/// Why bytes that start as no sound file Kavach reads are refused.
pub(crate) const NOT_SOUND: &str = "this is not a WAV, Ogg, MP3, AAC or FLAC file";

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A WAV file: whole-number samples of 8, 16, 24 or 32 bits, or 32-bit
/// floats.
fn wav(bytes: &[u8]) -> Result<SoundData, String> {
    let bad = |why: &str| format!("this WAV file can't be read: {why}");
    let (mut format, mut channels, mut rate, mut bits) = (None, 0u16, 0u32, 0u16);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(bytes, at + 4).ok_or_else(|| bad("a chunk is cut"))? as usize;
        let body = bytes
            .get(at + 8..(at + 8).saturating_add(size))
            .ok_or_else(|| bad("a chunk is cut"))?;
        if id == b"fmt " {
            let tag = u16_at(body, 0).ok_or_else(|| bad("its format is cut"))?;
            channels = u16_at(body, 2).unwrap_or(0);
            rate = u32_at(body, 4).unwrap_or(0);
            bits = u16_at(body, 14).unwrap_or(0);
            // WAVE_FORMAT_EXTENSIBLE names the format in its sub-format.
            format = Some(if tag == 0xFFFE {
                u16_at(body, 24).unwrap_or(0)
            } else {
                tag
            });
        } else if id == b"data" {
            let format = format.ok_or_else(|| bad("its data comes before its format"))?;
            if channels == 0 || !(1_000..=384_000).contains(&rate) {
                return Err(bad("its channels or rate are wrong"));
            }
            let samples = samples(body, format, bits).ok_or_else(|| {
                bad(&format!(
                    "{bits}-bit samples of format {format} aren't supported"
                ))
            })?;
            return Ok(at_most_eight(samples, channels, rate));
        }
        at += 8 + size + (size & 1);
    }
    Err(bad("it has no data"))
}

/// Raw WAV samples as floats from -1 to 1.
pub(crate) fn samples(body: &[u8], format: u16, bits: u16) -> Option<Vec<f32>> {
    Some(match (format, bits) {
        (1, 8) => body
            .iter()
            .map(|b| (f32::from(*b) - 128.0) / 128.0)
            .collect(),
        (1, 16) => (body.as_chunks::<2>().0.iter())
            .map(|c| f32::from(i16::from_le_bytes(*c)) / 32_768.0)
            .collect(),
        (1, 24) => (body.as_chunks::<3>().0.iter())
            .map(|c| (i32::from_le_bytes([0, c[0], c[1], c[2]]) >> 8) as f32 / 8_388_608.0)
            .collect(),
        (1, 32) => (body.as_chunks::<4>().0.iter())
            .map(|c| i32::from_le_bytes(*c) as f32 / 2_147_483_648.0)
            .collect(),
        (3, 32) => (body.as_chunks::<4>().0.iter())
            .map(|c| f32::from_le_bytes(*c).clamp(-1.0, 1.0))
            .collect(),
        _ => return None,
    })
}

/// The first `MOST_CHANNELS` channels of interleaved `samples` of
/// `channels`, in whole frames.
pub(crate) fn at_most_eight(samples: Vec<f32>, channels: u16, rate: u32) -> SoundData {
    let n = usize::from(channels.max(1));
    let kept = channels.clamp(1, MOST_CHANNELS);
    let samples = if channels <= MOST_CHANNELS {
        let mut samples = samples;
        samples.truncate(samples.len() - samples.len() % n);
        samples
    } else {
        (samples.chunks_exact(n))
            .flat_map(|f| f[..usize::from(kept)].iter().copied())
            .collect()
    };
    SoundData {
        samples,
        channels: kept,
        rate,
    }
}
