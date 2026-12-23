// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Single AAC packets (spec 14.27): decoders by number for
//! `audio.aac_decoder`, each Symphonia's AAC-LC decoder (decision 0193)
//! made from a stream's configuration, as an MP4 file keeps it, and fed
//! one raw packet at a time.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use symphonia::core::codecs::audio::well_known::CODEC_ID_AAC;
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::packet::Packet;
use symphonia::core::units::{Duration, Timestamp};

/// One stream's decoder, with the rate and channels its configuration
/// gives.
struct Unpacker {
    decoder: Box<dyn AudioDecoder>,
    rate: u32,
    channels: usize,
}

#[derive(Default)]
struct Decoders {
    all: HashMap<i64, Unpacker>,
    next: i64,
}

fn decoders() -> MutexGuard<'static, Decoders> {
    static DECODERS: OnceLock<Mutex<Decoders>> = OnceLock::new();
    (DECODERS.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner())
}

/// A decoder for the AAC-LC stream whose AudioSpecificConfig (ISO/IEC
/// 14496-3 1.6.2.1, the bytes MP4's `esds` box ends with) is `config`:
/// its number, rate and channels, or why it can't be read.
pub fn decoder(config: &[u8]) -> Result<[i64; 3], String> {
    let bad = |why: String| format!("this is not an AAC-LC stream's configuration: {why}");
    if config.len() < 2 {
        return Err(bad("it has fewer than 2 bytes".into()));
    }
    let mut params = AudioCodecParameters::new();
    params
        .for_codec(CODEC_ID_AAC)
        .with_extra_data(config.into());
    let made = symphonia::default::get_codecs()
        .make_audio_decoder(&params, &AudioDecoderOptions::default())
        .map_err(|e| bad(e.to_string()))?;
    let said = made.codec_params();
    let rate = (said.sample_rate)
        .filter(|r| (1_000..=384_000).contains(r))
        .ok_or_else(|| bad("its rate is wrong".into()))?;
    let channels = (said.channels.as_ref()).map_or(0, |c| c.count());
    if !(1..=2).contains(&channels) {
        return Err(bad("it says no channels".into()));
    }
    let mut d = decoders();
    d.next += 1;
    let n = d.next;
    d.all.insert(
        n,
        Unpacker {
            decoder: made,
            rate,
            channels,
        },
    );
    Ok([n, i64::from(rate), channels as i64])
}

/// The sound in raw AAC packet `packet` (no ADTS header) from decoder
/// `n`, at the stream's rate and channels: its number, or why not.
pub fn decode(n: i64, packet: &[u8]) -> Result<i64, String> {
    let (samples, rate, channels) = {
        let mut all = decoders();
        let Some(d) = all.all.get_mut(&n) else {
            return Err("this AAC decoder is gone".into());
        };
        if packet.is_empty() {
            return Err("this AAC packet is empty".into());
        }
        let p = Packet::new(0, Timestamp::new(0), Duration::new(0), packet);
        let decoded = (d.decoder.decode(&p))
            .map_err(|e| format!("this is not an AAC packet of its stream: {e}"))?;
        if decoded.spec().channels().count() != d.channels {
            return Err("this AAC packet's channels aren't its stream's".into());
        }
        let mut samples = Vec::new();
        decoded.copy_to_vec_interleaved(&mut samples);
        (samples, d.rate, d.channels)
    };
    Ok(crate::sound(samples, rate, channels as u16))
}

/// Lets decoder `n` go.
pub fn drop_decoder(n: i64) {
    decoders().all.remove(&n);
}

#[cfg(test)]
mod tests {
    use super::{decode, decoder, drop_decoder};

    /// AAC-LC at 48,000 frames a second, 1 channel.
    const MONO_48K: [u8; 2] = [0x11, 0x88];
    /// One frame of silence, as `silence.aac` holds it after its ADTS
    /// header.
    const SILENT: [u8; 4] = [0x01, 0x40, 0x20, 0x07];

    #[test]
    fn a_packet_decodes_to_1024_frames_at_the_streams_rate() {
        let [d, rate, channels] = decoder(&MONO_48K).expect("a decoder");
        assert_eq!((rate, channels), (48_000, 1));
        for _ in 0..3 {
            let s = decode(d, &SILENT).expect("a sound");
            assert_eq!(crate::info(s), (48_000, 1, 1024));
            assert!(crate::samples(s).iter().all(|x| *x == 0.0));
        }
        drop_decoder(d);
        assert!(decode(d, &SILENT).is_err());
    }

    /// HE-AAC, cut configurations and other bytes are refused; damaged
    /// packets are refused, never a panic.
    #[test]
    fn other_streams_and_damaged_packets_are_refused() {
        for config in [&[][..], &[0x11], &[0x29, 0x90], &[0xF8, 0, 0, 0], &[0, 0]] {
            assert!(decoder(config).is_err(), "{config:?}");
        }
        let [d, ..] = decoder(&MONO_48K).expect("a decoder");
        assert!(decode(d, &[]).is_err());
        let mut seed = 7u32;
        for len in 1..200 {
            let packet: Vec<u8> = (0..len)
                .map(|_| {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    (seed >> 16) as u8
                })
                .collect();
            let _ = decode(d, &packet);
        }
        assert!(decode(d, &SILENT).is_ok());
    }
}
