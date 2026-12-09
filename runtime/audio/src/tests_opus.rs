// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Opus both ways (spec 14.27, decision 0210): packets encoded and
//! decoded again, a lost packet's guess, and Ogg Opus files, written here
//! page by page, read whole and seeked in.

use crate::opus::{decode, decoder, drop_coder, encode, encoder};

/// 20 ms at 48,000 frames a second.
const FRAME: usize = 960;

/// A 440 Hz tone at half strength, frame `k` at 48,000 a second.
fn tone(k: usize) -> f32 {
    (0.5 * (2.0 * std::f64::consts::PI * 440.0 * k as f64 / 48_000.0).sin()) as f32
}

/// `packets` packets of the tone in mono, 20 ms each.
fn tone_packets(enc: i64, packets: usize) -> Vec<Vec<u8>> {
    (0..packets)
        .map(|p| {
            let samples: Vec<f32> = (0..FRAME).map(|k| tone(p * FRAME + k)).collect();
            encode(enc, &samples)
        })
        .collect()
}

/// The sound's samples, rate and channels, from its number.
fn samples_of(n: i64) -> (Vec<f32>, u32, u16) {
    let s = crate::store();
    let d = s.sounds.get(&n).expect("a sound");
    (d.samples.clone(), d.rate, d.channels)
}

/// How far `got` is from the tone, at the delay that fits it best: the
/// error's strength over the tone's.
fn error_from_tone(got: &[f32]) -> f64 {
    let strength: f64 = (0..got.len()).map(|k| f64::from(tone(k)).powi(2)).sum();
    (0..=FRAME)
        .map(|lag| {
            let error: f64 = (lag..got.len())
                .map(|k| f64::from(got[k] - tone(k - lag)).powi(2))
                .sum();
            (error / strength).sqrt()
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn speech_packets_decode_back_to_the_tone() {
    let enc = encoder(48_000, 1);
    let dec = decoder();
    let packets = tone_packets(enc, 50);
    assert!(packets.iter().all(|p| !p.is_empty() && p.len() < 400));
    let mut got = Vec::new();
    for p in &packets {
        let (samples, rate, channels) = samples_of(decode(dec, p).expect("a packet"));
        assert_eq!((rate, channels, samples.len()), (48_000, 1, FRAME));
        got.extend(samples);
    }
    // The first 100 ms settle in; then the tone comes back closely.
    let error = error_from_tone(&got[5 * FRAME..]);
    assert!(error < 0.25, "error {error}");
    drop_coder(enc);
    drop_coder(dec);
}

#[test]
fn a_stereo_packet_decodes_to_two_channels() {
    let enc = encoder(48_000, 2);
    let dec = decoder();
    let samples: Vec<f32> = (0..FRAME).flat_map(|k| [tone(k), -tone(k)]).collect();
    let packet = encode(enc, &samples);
    let (got, _, channels) = samples_of(decode(dec, &packet).expect("a packet"));
    assert_eq!((channels, got.len()), (2, 2 * FRAME));
}

#[test]
fn a_lost_packet_is_guessed_as_long_as_the_last() {
    let enc = encoder(48_000, 1);
    let dec = decoder();
    // Before any packet: 20 ms of one channel.
    let (first, _, channels) = samples_of(decode(dec, &[]).expect("a guess"));
    assert_eq!((channels, first.len()), (1, FRAME));
    // 10 ms packets, then one lost: a guess of 10 ms that carries the
    // tone on, then the packets after it decode.
    for p in 0..20 {
        let samples: Vec<f32> = (0..480).map(|k| tone(p * 480 + k)).collect();
        decode(dec, &encode(enc, &samples)).expect("a packet");
    }
    let (guess, _, channels) = samples_of(decode(dec, &[]).expect("a guess"));
    assert_eq!((channels, guess.len()), (1, 480));
    let strength = guess.iter().map(|x| x * x).sum::<f32>() / 480.0;
    assert!(strength > 0.01, "the guess is silent: {strength}");
    let after: Vec<f32> = (0..480).map(|k| tone(21 * 480 + k)).collect();
    decode(dec, &encode(enc, &after)).expect("the packet after");
}

#[test]
fn bytes_that_are_not_a_packet_are_refused() {
    let dec = decoder();
    // Code 3 (a count of frames follows) with a count of 0.
    let why = decode(dec, &[0x03, 0x00]).expect_err("not a packet");
    assert!(why.contains("not an Opus packet"), "{why}");
    assert!(decode(-1, &[0x03, 0x00]).is_err());
}

#[test]
fn a_rate_opus_doesnt_take_makes_no_encoder() {
    assert_eq!(encoder(44_100, 1), 0);
    assert!(encode(0, &[0.0; FRAME]).is_empty());
    // Samples that aren't one of the six lengths give no packet.
    let enc = encoder(48_000, 1);
    assert!(encode(enc, &[0.0; 1000]).is_empty());
}

/// Ogg's page checksum: CRC-32, polynomial 0x04C11DB7, not reflected.
fn ogg_crc(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0u32, |crc, b| {
        (0..8).fold(crc ^ (u32::from(*b) << 24), |c, _| {
            if c & 0x8000_0000 != 0 {
                (c << 1) ^ 0x04C1_1DB7
            } else {
                c << 1
            }
        })
    })
}

/// One Ogg page of `packets`, with `kind` (2 first, 4 last) and `granule`.
fn page(out: &mut Vec<u8>, kind: u8, granule: u64, seq: u32, packets: &[&[u8]]) {
    let start = out.len();
    out.extend(b"OggS\0");
    out.push(kind);
    out.extend(granule.to_le_bytes());
    out.extend(0x4B41_5641u32.to_le_bytes());
    out.extend(seq.to_le_bytes());
    out.extend([0; 4]);
    let lacing: Vec<u8> = (packets.iter())
        .flat_map(|p| {
            let mut l = vec![255u8; p.len() / 255];
            l.push((p.len() % 255) as u8);
            l
        })
        .collect();
    out.push(lacing.len() as u8);
    out.extend(&lacing);
    packets.iter().for_each(|p| out.extend(*p));
    let crc = ogg_crc(&out[start..]);
    out[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
}

/// An Ogg Opus file of `channels` channels and channel mapping `family`
/// (with its stream counts and mapping after it in `layout`), of the
/// packets `encode` makes for each 20 ms (from the packet's number),
/// `packets` of them, saying it holds `frames` frames: its bytes.
fn ogg_file(
    (channels, family, layout): (u8, u8, &[u8]),
    skip: u16,
    packets: usize,
    frames: u64,
    mut encode: impl FnMut(usize) -> Vec<u8>,
) -> Vec<u8> {
    let mut head = b"OpusHead\x01".to_vec();
    head.push(channels);
    head.extend(skip.to_le_bytes());
    head.extend(48_000u32.to_le_bytes());
    head.extend([0, 0, family]);
    head.extend(layout);
    let tags = b"OpusTags\x06\0\0\0kavach\0\0\0\0";
    let mut out = Vec::new();
    page(&mut out, 2, 0, 0, &[&head]);
    page(&mut out, 0, 0, 1, &[tags]);
    for p in 0..packets {
        let packet = encode(p);
        let last = p + 1 == packets;
        let end = if last {
            frames
        } else {
            ((p + 1) * FRAME) as u64
        };
        let kind = if last { 4 } else { 0 };
        page(
            &mut out,
            kind,
            u64::from(skip) + end,
            p as u32 + 2,
            &[&packet],
        );
    }
    out
}

/// An Ogg Opus file of the tone in mono, `packets` packets of 20 ms,
/// saying it holds `frames` frames: its bytes.
fn ogg_opus(packets: usize, frames: u64) -> Vec<u8> {
    let mut enc =
        opus::Encoder::new(48_000, opus::Channels::Mono, opus::Application::Voip).unwrap();
    let skip = enc.get_lookahead().unwrap() as u16;
    ogg_file((1, 0, &[]), skip, packets, frames, |p| {
        let samples: Vec<f32> = (0..FRAME).map(|k| tone(p * FRAME + k)).collect();
        enc.encode_vec_float(&samples, 4_000).unwrap()
    })
}

#[test]
fn a_surround_ogg_opus_file_keeps_its_channels_in_kavachs_order() {
    // 5.1 as libopus lays it out: four streams, two of them stereo.
    let mapping = [0u8, 4, 1, 2, 3, 5];
    let app = opus::Application::Audio;
    let mut enc = opus::MSEncoder::new(48_000, 4, 2, &mapping, app).unwrap();
    let mut layout = vec![4u8, 2];
    layout.extend(mapping);
    // The tone only in Vorbis's channel 1, the centre.
    let file = ogg_file((6, 1, &layout), 0, 10, 9_600, |p| {
        let mut samples = vec![0f32; FRAME * 6];
        (0..FRAME).for_each(|k| samples[k * 6 + 1] = tone(p * FRAME + k));
        let mut packet = vec![0u8; 4_000];
        let n = enc.encode_float(&samples, &mut packet).unwrap();
        packet.truncate(n);
        packet
    });
    let s = crate::decode::decode(&file).expect("a 5.1 Ogg Opus file");
    assert_eq!((s.channels, s.samples.len()), (6, 9_600 * 6));
    // Kavach's centre is its third channel.
    let strength = |ch: usize| -> f32 {
        let tail = &s.samples[5 * FRAME * 6..];
        tail.iter().skip(ch).step_by(6).map(|x| x * x).sum()
    };
    let centre = strength(2);
    assert!(centre > 100.0, "centre {centre}");
    for ch in [0, 1, 3, 4, 5] {
        assert!(strength(ch) < centre / 20.0, "channel {ch}");
    }
}

#[test]
fn an_ogg_opus_file_decodes_to_the_frames_it_says() {
    let file = ogg_opus(10, 9_000);
    let s = crate::decode::decode(&file).expect("an Ogg Opus file");
    assert_eq!((s.rate, s.channels, s.samples.len()), (48_000, 1, 9_000));
    // The encoder's delay is dropped, so the tone starts on time.
    let error = error_from_tone(&s.samples[2 * FRAME..]);
    assert!(error < 0.3, "error {error}");
}

#[test]
fn an_ogg_opus_file_seeks_and_plays_on() {
    let file = ogg_opus(50, 48_000);
    let mut coded = crate::coded::open(Box::new(std::io::Cursor::new(file))).expect("open");
    assert!(coded.seek(24_000));
    let mut pieces = Vec::new();
    while let Some(piece) = coded.piece().expect("a piece") {
        pieces.push(piece.len());
    }
    let after: usize = pieces.iter().sum();
    assert_eq!(after, 24_000, "{pieces:?}");
}

#[test]
fn a_damaged_ogg_opus_file_is_refused() {
    let mut file = ogg_opus(10, 9_000);
    let n = file.len();
    file.truncate(n - 30);
    assert!(crate::decode::decode(&file).is_err());
}
