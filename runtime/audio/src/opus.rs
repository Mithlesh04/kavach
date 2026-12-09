// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Opus (spec 14.27, decision 0210), through libopus built from its C
//! source and the safe `opus` crate: encoders and decoders by number for
//! `audio.opus_encoder` and `audio.opus_decoder`, and the decoder of Ogg
//! Opus files (`coded.rs`).

use opus::{Application, Channels, Encoder, MSDecoder};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The most frames one packet holds: 120 ms at 48,000 a second.
const MOST_FRAMES: usize = 5_760;
/// The largest packet `encode` makes, as libopus advises.
const MOST_BYTES: usize = 4_000;
/// A lost packet's length when none came before it: 20 ms.
const FIRST_LOST: usize = 960;

/// A packet decoder for one stream: libopus's multistream decoder, which
/// reads plain mono and stereo packets as well as surround ones.
pub(crate) struct Unpacker {
    decoder: MSDecoder,
    /// The channels it gives, interleaved.
    pub(crate) channels: usize,
    /// The last packet's frames and channels, for a lost one's guess.
    last: (usize, usize),
    /// The output gain an Ogg Opus file asks for, as a factor.
    gain: f32,
    /// For a surround file, where each of Kavach's channels is in
    /// libopus's frames (spec 14.27's order from Vorbis's).
    order: Option<&'static [usize]>,
}

/// Vorbis's channel order, which Ogg Opus's surround files use (RFC 7845
/// 5.1.1.2), into Kavach's, WAV's: for each count, where each of
/// Kavach's channels is in Vorbis's.
const FROM_VORBIS: [&[usize]; 8] = [
    &[0],
    &[0, 1],
    &[0, 2, 1],
    &[0, 1, 2, 3],
    &[0, 2, 1, 3, 4],
    &[0, 2, 1, 5, 3, 4],
    &[0, 2, 1, 6, 5, 3, 4],
    &[0, 2, 1, 7, 5, 6, 3, 4],
];

impl Unpacker {
    fn new(streams: u8, coupled: u8, mapping: &[u8], gain: f32) -> Result<Self, String> {
        let decoder = MSDecoder::new(48_000, streams, coupled, mapping)
            .map_err(|e| format!("its Opus layout is wrong: {e}"))?;
        Ok(Unpacker {
            decoder,
            channels: mapping.len(),
            last: (FIRST_LOST, 1),
            gain,
            order: None,
        })
    }

    /// A decoder of the packets a voice-chat stream sends: two channels,
    /// a mono packet's the same in both.
    fn stereo() -> Result<Self, String> {
        Unpacker::new(1, 1, &[0, 1], 1.0)
    }

    /// The decoder an Ogg Opus file's header, `head` (its `OpusHead`
    /// packet, RFC 7845 5.1), asks for.
    pub(crate) fn from_head(head: &[u8]) -> Result<Self, String> {
        let cut = || "its Opus header is cut".to_string();
        let channels = *head.get(9).ok_or_else(cut)?;
        let gain_q8 = i16::from_le_bytes([*head.get(16).ok_or_else(cut)?, head[17]]);
        let gain = 10f32.powf(f32::from(gain_q8) / (20.0 * 256.0));
        match *head.get(18).ok_or_else(cut)? {
            0 if channels == 1 => Unpacker::new(1, 0, &[0], gain),
            0 if channels == 2 => Unpacker::new(1, 1, &[0, 1], gain),
            0 => Err("its Opus header says more than two channels in one stream".into()),
            _ => {
                let streams = *head.get(19).ok_or_else(cut)?;
                let coupled = *head.get(20).ok_or_else(cut)?;
                let mapping = head.get(21..21 + usize::from(channels)).ok_or_else(cut)?;
                let mut made = Unpacker::new(streams, coupled, mapping, gain)?;
                // Family 1 is Vorbis's order; any other's order is unknown,
                // so it is kept as it comes.
                if head[18] == 1 {
                    made.order = FROM_VORBIS
                        .get(usize::from(channels).wrapping_sub(1))
                        .copied();
                }
                Ok(made)
            }
        }
    }

    /// The frames in `packet`, interleaved in `channels`; an empty packet
    /// is a lost one, guessed as long as the last. Or why it can't be
    /// read.
    pub(crate) fn unpack(&mut self, packet: &[u8]) -> Result<Vec<f32>, String> {
        let room = if packet.is_empty() {
            self.last.0
        } else {
            MOST_FRAMES
        };
        let mut out = vec![0f32; room * self.channels];
        let frames = (self.decoder.decode_float(packet, &mut out, false))
            .map_err(|e| format!("this is not an Opus packet: {}", e.description()))?;
        out.truncate(frames * self.channels);
        if self.gain != 1.0 {
            out.iter_mut().for_each(|x| *x *= self.gain);
        }
        if let Some(order) = self.order {
            out = (out.chunks_exact(self.channels))
                .flat_map(|f| order.iter().map(|&k| f[k]))
                .collect();
        }
        if !packet.is_empty() {
            let channels = opus::packet::get_nb_channels(packet).map_or(1, |c| c as usize);
            self.last = (frames, channels);
        }
        Ok(out)
    }

    /// Forgets the packets before, as after a seek.
    pub(crate) fn reset(&mut self) {
        let _ = self.decoder.reset_state();
    }
}

enum Coder {
    Encoder(Box<Encoder>),
    Decoder(Box<Unpacker>),
}

#[derive(Default)]
struct Coders {
    all: HashMap<i64, Coder>,
    next: i64,
}

fn coders() -> MutexGuard<'static, Coders> {
    static CODERS: OnceLock<Mutex<Coders>> = OnceLock::new();
    (CODERS.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner())
}

fn keep(coder: Coder) -> i64 {
    let mut c = coders();
    c.next += 1;
    let n = c.next;
    c.all.insert(n, coder);
    n
}

/// An encoder for speech at `rate` (8,000, 12,000, 16,000, 24,000 or
/// 48,000) in 1 or 2 `channels`: its number, or 0 when libopus refuses
/// them (`std.audio`'s `require` keeps them to those).
pub fn encoder(rate: u32, channels: u16) -> i64 {
    let channels = if channels == 2 {
        Channels::Stereo
    } else {
        Channels::Mono
    };
    Encoder::new(rate, channels, Application::Voip)
        .map_or(0, |made| keep(Coder::Encoder(Box::new(made))))
}

/// One packet of `samples` (interleaved, a length libopus takes) from
/// encoder `n`; empty for no encoder or samples it refuses.
pub fn encode(n: i64, samples: &[f32]) -> Vec<u8> {
    match coders().all.get_mut(&n) {
        Some(Coder::Encoder(e)) => (e.encode_vec_float(samples, MOST_BYTES)).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// A decoder of voice-chat packets: its number (0 if libopus can't make
/// one, which it always can).
pub fn decoder() -> i64 {
    Unpacker::stereo().map_or(0, |made| keep(Coder::Decoder(Box::new(made))))
}

/// The sound in `packet` from decoder `n` (an empty packet: a lost one),
/// at 48,000 frames a second with the packet's channels: its number, or
/// why not.
pub fn decode(n: i64, packet: &[u8]) -> Result<i64, String> {
    let (samples, channels) = match coders().all.get_mut(&n) {
        Some(Coder::Decoder(d)) => (d.unpack(packet)?, d.last.1),
        _ => return Err("this Opus decoder is gone".into()),
    };
    let samples = if channels == 1 {
        samples.iter().step_by(2).copied().collect()
    } else {
        samples
    };
    Ok(crate::sound(samples, 48_000, channels as u16))
}

/// Lets encoder or decoder `n` go.
pub fn drop_coder(n: i64) {
    coders().all.remove(&n);
}
