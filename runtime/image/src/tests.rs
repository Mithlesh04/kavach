// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! PNG written and read back, JPEG files of a known color read, and what
//! isn't an image refused.

use crate::{Image, decode, png};

#[test]
fn a_png_written_reads_back_the_same() {
    let rgba = vec![255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 9, 9, 9, 255];
    let file = png(2, 2, &rgba).expect("written");
    assert!(file.starts_with(b"\x89PNG"));
    assert_eq!(
        decode(&file).expect("read"),
        Image {
            width: 2,
            height: 2,
            rgba
        }
    );
}

#[test]
fn what_is_not_an_image_is_refused() {
    assert!(decode(b"hello").unwrap_err().contains("not a PNG or JPEG"));
    assert!(
        decode(b"\x89PNG\r\n\x1a\nbroken")
            .unwrap_err()
            .contains("PNG file can't be read")
    );
    assert!(
        decode(&[0xFF, 0xD8, 0xFF, 0x00])
            .unwrap_err()
            .contains("JPEG file can't be read")
    );
    assert!(png(2, 2, &[0; 3]).is_err());
}

/// 8 × 8 pixels of one color, made with ImageMagick: `red.jpg` of
/// rgb(200, 40, 40), and `grey.jpg`, a one-channel JPEG of 50% grey.
#[test]
fn a_jpeg_is_read_as_rgba() {
    let near = |a: u8, b: u8| a.abs_diff(b) <= 6;
    let red = decode(include_bytes!("red.jpg")).expect("read");
    assert_eq!((red.width, red.height, red.rgba.len()), (8, 8, 256));
    let [r, g, b, a] = red.rgba[..4] else {
        unreachable!()
    };
    assert!(
        near(r, 200) && near(g, 40) && near(b, 40) && a == 255,
        "{r} {g} {b} {a}"
    );
    let grey = decode(include_bytes!("grey.jpg")).expect("read");
    let [r, g, b, a] = grey.rgba[..4] else {
        unreachable!()
    };
    assert!(
        r == g && g == b && near(r, 128) && a == 255,
        "{r} {g} {b} {a}"
    );
}

/// Pixels a JPEG's header claims, when it has one.
fn claimed(bytes: &[u8]) -> Option<u64> {
    let mut d = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    d.read_info().ok()?;
    d.info().map(|i| u64::from(i.width) * u64::from(i.height))
}

/// Byte soup and damaged PNG and JPEG files never panic the decoder
/// (to-do item 11): each is read or refused with its reason.
/// Deterministic xorshift, so a failure reproduces; `KAVACH_FUZZ_CASES`
/// raises the count for a long run.
#[test]
fn damaged_images_never_panic() {
    let cases = std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300usize);
    let mut seed = 0x0016_A6E5_u64;
    let mut next = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let rgba: Vec<u8> = (0..16 * 16 * 4).map(|i| (i * 7) as u8).collect();
    let good: [Vec<u8>; 3] = [
        png(16, 16, &rgba).unwrap(),
        include_bytes!("red.jpg").to_vec(),
        include_bytes!("grey.jpg").to_vec(),
    ];
    for case in 0..cases {
        let mut file = match case % 6 {
            0 => {
                let head: &[u8] = [&b"\x89PNG\r\n\x1a\n"[..], &[0xFF, 0xD8, 0xFF]][case / 6 % 2];
                let mut f = head.to_vec();
                f.extend((0..next() % 200).map(|_| next() as u8));
                f
            }
            k => good[k % 3].clone(),
        };
        if case % 6 > 0 {
            for _ in 0..1 + next() % 6 {
                let at = (next() % file.len() as u64) as usize;
                file[at] = next() as u8;
            }
            if next().is_multiple_of(4) {
                file.truncate((next() % file.len() as u64) as usize);
            }
        }
        // A JPEG header claiming a huge picture is decoded whole, its
        // missing data as zeros: kept small here until there is a limit
        // (to-do item 11).
        if file.starts_with(&[0xFF, 0xD8]) && claimed(&file).is_some_and(|n| n > 1 << 20) {
            continue;
        }
        if let Ok(img) = decode(&file) {
            let pixels = u64::from(img.width) * u64::from(img.height);
            assert_eq!(img.rgba.len() as u64, pixels * 4);
        }
    }
}
