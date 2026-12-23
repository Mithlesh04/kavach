// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Encoders and decoders kept by number: what each refuses everywhere,
//! and on Windows, and Linux for H.264, real pictures and sound through
//! the system's encoders, and pictures encoded and decoded again. A
//! machine without them (a Windows N edition without the Media Feature
//! Pack, a Linux one without VA-API or a GPU) says so, and the test is
//! skipped.

use super::*;

/// The packets `info` names, taken from encoder `n`: bytes, `at`, key.
#[cfg(any(windows, target_os = "linux"))]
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
    assert!(matches!(decoder(Codec::Aac), Err(Fault::Unavailable(_))));
    assert!(decode(12_345, &[0, 0, 1, 0x65], 0, true).is_err());
    assert!(picture(12_345).is_none());
}

#[cfg(not(any(windows, target_os = "linux")))]
#[test]
fn other_systems_have_no_encoder_yet() {
    assert!(
        encoder(Codec::H264, 64, 64, 30)
            .unwrap_err()
            .contains("isn't built")
    );
    assert!(aac_encoder(48_000, 2).unwrap_err().contains("isn't built"));
    assert!(matches!(decoder(Codec::H264), Err(Fault::Unavailable(_))));
}

/// On Linux, each encoder and decoder works where the machine has
/// VA-API with a driver, and else is refused with a reason: no crash
/// where `libva`, a GPU or a driver is missing. AV1 and AAC are refused.
#[cfg(target_os = "linux")]
#[test]
fn linux_refuses_cleanly_without_a_driver() {
    match encoder(Codec::H264, 64, 64, 30) {
        Ok(n) => drop_encoder(n),
        Err(why) => assert!(!why.is_empty()),
    }
    match decoder(Codec::H264) {
        Ok(n) => drop_decoder(n),
        Err(fault) => assert!(matches!(fault, Fault::Unavailable(_)), "{fault:?}"),
    }
    assert!(
        encoder(Codec::Av1, 64, 64, 30)
            .unwrap_err()
            .contains("Linux")
    );
    assert!(aac_encoder(48_000, 2).unwrap_err().contains("Linux"));
    assert!(matches!(decoder(Codec::Av1), Err(Fault::Unavailable(_))));
}

/// Picture `i` of a moving test card, `width` × `height`.
#[cfg(any(windows, target_os = "linux"))]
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
#[cfg(any(windows, target_os = "linux"))]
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
#[cfg(any(windows, target_os = "linux"))]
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

/// 90 pictures of the card, `width` × `height`, as `codec`'s packets;
/// none when the system has no encoder for it.
#[cfg(any(windows, target_os = "linux"))]
fn card_packets(codec: Codec, width: usize, height: usize) -> Option<Vec<(Vec<u8>, i64, bool)>> {
    let n = match encoder(codec, width as u32, height as u32, 30) {
        Ok(n) => n,
        Err(why) => {
            eprintln!("skipped {codec:?}: {why}");
            return None;
        }
    };
    let mut packets = Vec::new();
    for i in 0..90 {
        let info = encode(n, &card(i, width, height)).expect("encoded");
        packets.extend(taken(n, &info));
    }
    packets.extend(taken(n, &finish(n).expect("finished")));
    drop_encoder(n);
    Some(packets)
}

/// The main check of encoding and decoding together: the card's
/// pictures as packets and back give each picture in order, its size,
/// and close to the card's colours. A packet before any key packet gives
/// nothing, and bytes that aren't a packet are `BadVideo`. 1,080 isn't a
/// whole number of the codec's blocks, so the decoder's padding is cut.
#[cfg(any(windows, target_os = "linux"))]
fn round_trip(codec: Codec) {
    let (w, h) = (1080, 1920);
    let Some(packets) = card_packets(codec, w, h) else {
        return;
    };
    assert_eq!(packets.len(), 90);
    let n = match decoder(codec) {
        Ok(n) => n,
        Err(why) => return eprintln!("skipped {codec:?} decoding: {why:?}"),
    };
    let bad = decode(n, &[0x80, 1, 2], 0, true);
    assert!(matches!(bad, Err(Fault::Bad(_))), "{bad:?}");
    let before = decode(n, &packets[1].0, 1, false).expect("skipped");
    assert!(before.is_empty(), "nothing before a key packet");
    let mut got = Vec::new();
    let mut keep = |info: Vec<i64>| {
        for p in info.chunks(3) {
            let (pw, ph, px) = picture(n).expect("a picture waits");
            assert_eq!([pw as i64, ph as i64], [p[1], p[2]]);
            assert_eq!((pw as usize, ph as usize), (w, h));
            got.push((p[0], px));
        }
    };
    for (data, at, key) in &packets {
        keep(decode(n, data, *at, *key).expect("decoded"));
    }
    keep(finish_decoding(n).expect("finished"));
    drop_decoder(n);
    assert_eq!(got.len(), 90, "{codec:?}");
    let mut worst = 0f64;
    for (k, (at, px)) in got.iter().enumerate() {
        assert_eq!(*at, k as i64, "{codec:?} in the order shown");
        let card = card(k, w, h);
        let off: u64 = (px.iter().zip(&card))
            .enumerate()
            .filter(|(i, _)| i % 4 != 3)
            .map(|(_, (a, b))| u64::from(a.abs_diff(*b)))
            .sum();
        let mean = off as f64 / (w * h * 3) as f64;
        assert!(
            mean < 6.0,
            "{codec:?} picture {k} is {mean:.2} off on average"
        );
        worst = worst.max(mean);
    }
    eprintln!("{codec:?}: 90 pictures back, at most {worst:.2} off on average");
}

#[cfg(any(windows, target_os = "linux"))]
#[test]
fn h264_packets_decode_back_to_the_pictures() {
    round_trip(Codec::H264);
}

#[cfg(windows)]
#[test]
fn av1_packets_decode_back_to_the_pictures() {
    round_trip(Codec::Av1);
}
