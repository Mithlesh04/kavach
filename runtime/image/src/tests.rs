// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! PNG written and read back, JPEG files of a known color read, turned
//! upright and decoded smaller, and what isn't an image refused.

use crate::{Image, MOST, decode, decode_reduced, decode_within, keep, png, size, take_pixels};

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
    assert!(
        decode(b"hello")
            .unwrap_err()
            .contains("not a PNG, JPEG, GIF or WebP")
    );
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
    let good: [Vec<u8>; 4] = [
        png(16, 16, &rgba).unwrap(),
        include_bytes!("red.jpg").to_vec(),
        include_bytes!("grey.jpg").to_vec(),
        include_bytes!("turned.jpg").to_vec(),
    ];
    for case in 0..cases {
        let mut file = match case % 6 {
            0 => {
                let head: &[u8] = [&b"\x89PNG\r\n\x1a\n"[..], &[0xFF, 0xD8, 0xFF]][case / 6 % 2];
                let mut f = head.to_vec();
                f.extend((0..next() % 200).map(|_| next() as u8));
                f
            }
            k => good[k % 4].clone(),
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
        // A header claiming a huge picture is refused before it is
        // decoded; a small `most` keeps each case quick.
        // Decoded smaller too, and turned as damaged EXIF data says.
        for side in [u32::MAX, 3] {
            if let Ok(img) = decode_reduced(&file, 1 << 22, side) {
                let pixels = u64::from(img.width) * u64::from(img.height);
                assert_eq!(img.rgba.len() as u64, pixels * 4);
            }
        }
    }
}

/// `turned.jpg`, made with Pillow: 16 × 8 pixels as stored, the left half
/// grey 40 and the right half grey 220, with EXIF orientation 6 (turn it
/// a quarter clockwise). It comes out 8 × 16, dark above light (spec
/// 14.29); decoded at 1/8, 1 × 2.
#[test]
fn a_jpeg_is_turned_upright_as_its_exif_says() {
    let img = decode(include_bytes!("turned.jpg")).expect("read");
    assert_eq!((img.width, img.height), (8, 16));
    let red = |x: usize, y: usize| img.rgba[(y * 8 + x) * 4];
    assert!(
        red(4, 2) < 60 && red(4, 13) > 200,
        "{} {}",
        red(4, 2),
        red(4, 13)
    );
    let small = decode_reduced(include_bytes!("turned.jpg"), MOST, 1).expect("read");
    assert_eq!((small.width, small.height), (1, 2));
    assert!(
        small.rgba[0] < 60 && small.rgba[4] > 200,
        "{:?}",
        small.rgba
    );
}

/// `wide.jpg`, made with Pillow: 4000 × 8 pixels of grey 120. It comes
/// out at the smallest of 1/8, 1/4 and 1/2 whose longer side is still at
/// least `max_side`, or whole; `most` counts its full size (spec 14.29).
#[test]
fn a_jpeg_is_decoded_smaller_when_asked() {
    let wide = include_bytes!("wide.jpg");
    let sizes = [
        (1, (500, 1)),
        (500, (500, 1)),
        (501, (1000, 2)),
        (1000, (1000, 2)),
        (1001, (2000, 4)),
        (2001, (4000, 8)),
        (4000, (4000, 8)),
        (u32::MAX, (4000, 8)),
    ];
    for (side, (w, h)) in sizes {
        let img = decode_reduced(wide, MOST, side).expect("read");
        assert_eq!((img.width, img.height), (w, h), "max_side {side}");
        assert_eq!(img.rgba.len(), (w * h * 4) as usize);
        let grey = |p: &[u8]| p[0].abs_diff(120) <= 2 && p[0] == p[2] && p[3] == 255;
        assert!(img.rgba.chunks(4).all(grey), "max_side {side}");
    }
    assert!(decode_reduced(wide, 4000 * 8 * 4, 500).is_ok());
    assert!(decode_reduced(wide, 4000 * 8 * 4 - 1, 500).is_err());
    // Other formats come out whole.
    let file = png(4, 2, &[9; 32]).unwrap();
    let img = decode_reduced(&file, MOST, 1).expect("read");
    assert_eq!((img.width, img.height), (4, 2));
}

/// `grey.jpg` with a header claiming `width` × `height` pixels, its data
/// cut off: the decoder reads what is missing as zeros.
fn claiming(width: u16, height: u16) -> Vec<u8> {
    let mut f = include_bytes!("grey.jpg").to_vec();
    let sof = f.windows(2).position(|w| w == [0xFF, 0xC0]).expect("SOF0");
    f[sof + 5..sof + 7].copy_from_slice(&height.to_be_bytes());
    f[sof + 7..sof + 9].copy_from_slice(&width.to_be_bytes());
    let sos = f.windows(2).position(|w| w == [0xFF, 0xDA]).expect("SOS");
    let len = usize::from(u16::from_be_bytes([f[sos + 2], f[sos + 3]]));
    f.truncate(sos + 2 + len);
    f.extend([0xFF, 0xD9]);
    f
}

/// A picture of more than `most` bytes is refused from its header (spec
/// 14.29): 158 bytes of JPEG made 268 MB of pixels in 8 seconds.
#[test]
fn a_picture_past_most_is_refused_from_its_header() {
    let started = std::time::Instant::now();
    let why = decode(&claiming(8192, 8192)).unwrap_err();
    assert!(why.contains(&format!("more than {MOST}")), "{why}");
    assert!(decode(&claiming(65_535, 65_535)).is_err());
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    // Exactly `most` is allowed, one byte less is not: PNG and JPEG alike.
    let file = png(2, 2, &[7; 16]).unwrap();
    assert!(decode_within(&file, 16).is_ok());
    assert!(
        decode_within(&file, 15)
            .unwrap_err()
            .contains("2 × 2 pixels")
    );
    let red = include_bytes!("red.jpg");
    assert!(decode_within(red, 256).is_ok());
    assert!(decode_within(red, 255).is_err());
}

#[test]
fn a_kept_picture_gives_its_size_then_its_pixels_once() {
    let rgba = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let n = keep(Image {
        width: 2,
        height: 1,
        rgba: rgba.clone(),
    });
    assert_eq!(size(n), (2, 1));
    assert_eq!(take_pixels(n), rgba);
    assert_eq!(size(n), (0, 0));
}
