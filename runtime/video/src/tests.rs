// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Encoders kept by number: what each refuses everywhere, and on Windows
//! real pictures and sound through the system's encoders. A Windows
//! machine without them (an N edition without the Media Feature Pack)
//! says so, and the test is skipped.

use super::*;

/// The packets `info` names, taken from encoder `n`: bytes, `at`, key.
fn taken(n: i64, info: &[i64]) -> Vec<(Vec<u8>, i64, bool)> {
    (info.chunks(2))
        .map(|p| (take(n), p[0], p[1] == 1))
        .collect()
}

#[test]
fn sizes_rates_and_codecs_outside_the_rules_are_refused() {
    assert!(encoder(Codec::H264, 63, 64, 30).is_err());
    assert!(encoder(Codec::H264, 64, 64, 0).is_err());
    assert!(encoder(Codec::Aac, 64, 64, 30).is_err());
    assert!(aac_encoder(22_050, 2).is_err());
    assert!(aac_encoder(48_000, 3).is_err());
    assert!(encode(12_345, &[]).is_err());
    assert!(finished(12_345));
    assert!(take(12_345).is_empty());
}

#[cfg(not(windows))]
#[test]
fn other_systems_have_no_encoder_yet() {
    assert!(
        encoder(Codec::H264, 64, 64, 30)
            .unwrap_err()
            .contains("isn't built")
    );
    assert!(aac_encoder(48_000, 2).unwrap_err().contains("isn't built"));
}

/// Picture `i` of a moving test card, `width` × `height`.
#[cfg(windows)]
fn card(i: usize, width: usize, height: usize) -> Vec<u8> {
    let mut px = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let band = ((x + 4 * i) / 64) % 4;
            let shade: (u8, u8, u8) =
                [(230, 40, 40), (40, 200, 60), (50, 60, 220), (240, 240, 240)][band];
            let dim = (y * 255 / height) as u8 / 2;
            px.extend([
                shade.0.saturating_sub(dim / 2),
                shade.1.saturating_sub(dim / 3),
                shade.2.saturating_sub(dim / 4),
                255,
            ]);
        }
    }
    px
}

/// The H.264 units' types in a packet, read from its start codes.
#[cfg(windows)]
fn unit_types(data: &[u8]) -> Vec<u8> {
    (data.windows(5))
        .filter(|w| w[..4] == [0, 0, 0, 1])
        .map(|w| w[4] & 0x1f)
        .collect()
}

/// Ten seconds at 30 a second, upright for a phone: 300 pictures give
/// 300 packets in order, each in Annex B, the first and one every 2
/// seconds key and starting with the parameter sets. The stream is
/// written to the temporary folder for a second player to check by hand.
#[cfg(windows)]
#[test]
fn three_hundred_pictures_become_h264_packets() {
    let (w, h) = (1080, 1920);
    let n = match encoder(Codec::H264, w as u32, h as u32, 30) {
        Ok(n) => n,
        Err(why) => return eprintln!("skipped: {why}"),
    };
    let mut packets = Vec::new();
    for i in 0..300 {
        let info = encode(n, &card(i, w, h)).expect("encoded");
        packets.extend(taken(n, &info));
    }
    let info = finish(n).expect("finished");
    packets.extend(taken(n, &info));
    assert!(finished(n));
    assert!(
        encode(n, &card(0, w, h)).is_err(),
        "no picture after finish"
    );
    drop_encoder(n);
    assert_eq!(packets.len(), 300);
    let mut stream = Vec::new();
    for (k, (data, at, key)) in packets.iter().enumerate() {
        assert_eq!(*at, k as i64, "in the order they went in");
        assert_eq!(data[..4], [0, 0, 0, 1], "packet {k} in Annex B");
        let types = unit_types(data);
        assert!(!types.contains(&9), "no delimiters: {types:?}");
        if *key {
            assert_eq!(types[..2], [7, 8], "packet {k}: {types:?}");
            assert!(types.contains(&5));
        }
        if k % 60 == 0 {
            assert!(key, "packet {k} is key");
        }
        stream.extend_from_slice(data);
    }
    let file = std::env::temp_dir().join("kavach-video-test.h264");
    std::fs::write(&file, &stream).expect("written");
    eprintln!("{} bytes in {}", stream.len(), file.display());
    // Some 7.8 Mb/s for ten seconds, give or take what a still card needs.
    assert!(
        stream.len() > 100_000 && stream.len() < 20_000_000,
        "{}",
        stream.len()
    );
}

/// A second of stereo at 48,000 frames a second, given in uneven parts:
/// AAC packets of 1,024 frames each, all key, numbered by frame.
#[cfg(windows)]
#[test]
fn a_second_of_sound_becomes_aac_packets() {
    let n = match aac_encoder(48_000, 2) {
        Ok(n) => n,
        Err(why) => return eprintln!("skipped: {why}"),
    };
    let tone: Vec<f32> = (0..48_000)
        .flat_map(|i| {
            let s = (i as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
            [s, s]
        })
        .collect();
    let mut packets = Vec::new();
    for part in tone.chunks(2 * 1000) {
        let info = aac_encode(n, part).expect("encoded");
        packets.extend(taken(n, &info));
    }
    let info = finish(n).expect("finished");
    packets.extend(taken(n, &info));
    assert!(aac_encode(n, &tone[..2]).is_err(), "no sound after finish");
    drop_encoder(n);
    // 47 whole packets and the last filled out, give or take the
    // encoder's own priming.
    assert!((47..=50).contains(&packets.len()), "{}", packets.len());
    for (k, (data, at, key)) in packets.iter().enumerate() {
        assert_eq!(*at, 1024 * k as i64);
        assert!(*key);
        assert!(
            !data.is_empty() && data.len() < 1500,
            "packet {k}: {}",
            data.len()
        );
        assert_ne!(data[..2], [0xff, 0xf1], "no ADTS header");
    }
}
