// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! GIF and WebP files, still and animated (spec 14.29, decision 0192):
//! each frame whole, with its duration, and every size checked first.

use crate::{
    MOST, decode, decode_frames_within, decode_within, frames_kept, png, size, take_pixels,
};

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// One GIF frame: its part (left, top, width, height), its delay in
/// hundredths of a second, its disposal, its transparent index and its
/// pixels' indices.
type GifFrame<'a> = ((u16, u16, u16, u16), u16, u8, Option<u8>, &'a [u8]);

/// A GIF file of `width` × `height` pixels, written by hand: a palette of
/// red, green, blue and black, and each pixel its own LZW code after a
/// clear code, so the codes stay 3 bits.
fn gif_file(width: u16, height: u16, frames: &[GifFrame]) -> Vec<u8> {
    let mut f = b"GIF89a".to_vec();
    f.extend(width.to_le_bytes());
    f.extend(height.to_le_bytes());
    f.extend([0x81, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0]);
    for &((left, top, w, h), delay, dispose, transparent, pixels) in frames {
        f.extend([
            0x21,
            0xF9,
            4,
            (dispose << 2) | u8::from(transparent.is_some()),
        ]);
        f.extend(delay.to_le_bytes());
        f.extend([transparent.unwrap_or(0), 0, b',']);
        for v in [left, top, w, h] {
            f.extend(v.to_le_bytes());
        }
        f.push(0);
        let mut codes: Vec<u32> = pixels.iter().flat_map(|&p| [4, u32::from(p)]).collect();
        codes.push(5);
        let (mut bits, mut n, mut data) = (0u32, 0, Vec::new());
        for c in codes {
            bits |= c << n;
            n += 3;
            while n >= 8 {
                data.push(bits as u8);
                bits >>= 8;
                n -= 8;
            }
        }
        if n > 0 {
            data.push(bits as u8);
        }
        f.extend([2, data.len() as u8]);
        f.extend(data);
        f.push(0);
    }
    f.push(b';');
    f
}

/// 2 × 1 pixels: red and green for 100 ms; blue drawn over the right
/// pixel for 200 ms, then cleared; nothing but transparent for 50 ms.
pub(crate) fn three_frames() -> Vec<u8> {
    gif_file(
        2,
        1,
        &[
            ((0, 0, 2, 1), 10, 1, None, &[0, 1]),
            ((1, 0, 1, 1), 20, 2, Some(3), &[2]),
            ((0, 0, 2, 1), 5, 1, Some(3), &[3, 3]),
        ],
    )
}

fn pixels(parts: &[[u8; 4]]) -> Vec<u8> {
    parts.concat()
}

#[test]
fn a_gif_gives_every_frame_whole_with_its_duration() {
    let frames = decode_frames_within(&three_frames(), MOST).expect("read");
    let got: Vec<_> = frames
        .iter()
        .map(|f| {
            (
                f.image.width,
                f.image.height,
                f.image.rgba.clone(),
                f.duration_ms,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (2, 1, pixels(&[RED, GREEN]), 100),
            (2, 1, pixels(&[RED, BLUE]), 200),
            (2, 1, pixels(&[RED, CLEAR]), 50),
        ]
    );
    // `decode` gives the first frame, and reads no further.
    let file = three_frames();
    assert_eq!(decode(&file).expect("read").rgba, pixels(&[RED, GREEN]));
    let cut = &file[..file.len() - 20];
    assert_eq!(decode(cut).expect("read").rgba, pixels(&[RED, GREEN]));
    let why = decode_frames_within(cut, MOST).unwrap_err();
    assert!(why.starts_with("this GIF file can't be read"), "{why}");
}

#[test]
fn a_gif_frame_may_put_back_the_picture_from_before_it() {
    let file = gif_file(
        2,
        1,
        &[
            ((0, 0, 2, 1), 0, 1, None, &[0, 1]),
            ((1, 0, 1, 1), 0, 3, None, &[2]),
            ((0, 0, 1, 1), 0, 1, Some(3), &[3]),
        ],
    );
    let frames = decode_frames_within(&file, MOST).expect("read");
    let shown: Vec<_> = frames.iter().map(|f| f.image.rgba.clone()).collect();
    let want = [
        pixels(&[RED, GREEN]),
        pixels(&[RED, BLUE]),
        pixels(&[RED, GREEN]),
    ];
    assert_eq!(shown, want);
}

#[test]
fn a_gif_frame_past_the_edges_is_cut_to_the_picture() {
    let file = gif_file(2, 1, &[((1, 0, 3, 2), 0, 0, None, &[2, 1, 0, 0, 1, 2])]);
    let img = decode(&file).expect("read");
    assert_eq!((img.width, img.height), (2, 1));
    assert_eq!(img.rgba, pixels(&[CLEAR, BLUE]));
}

#[test]
fn every_size_is_checked_before_the_pixels_are_made() {
    // All the frames together count: three of 8 bytes are 24.
    assert_eq!(decode_frames_within(&three_frames(), 24).unwrap().len(), 3);
    let why = decode_frames_within(&three_frames(), 23).unwrap_err();
    assert!(why.contains("more than 23 bytes"), "{why}");
    // A side outside 1 to 65,535, which an `Image` can't hold.
    let none_wide = gif_file(0, 1, &[((0, 0, 1, 1), 0, 0, None, &[0])]);
    assert!(
        decode(&none_wide)
            .unwrap_err()
            .contains("sides must be 1 to 65,535")
    );
    let wide = png(65_536, 1, &vec![0; 65_536 * 4]).expect("written");
    assert!(decode(&wide).unwrap_err().contains("65536 × 1"));
    // A screen of 65,535 × 65,535 is refused from its header, at once.
    let started = std::time::Instant::now();
    let huge = gif_file(65_535, 65_535, &[((0, 0, 1, 1), 0, 0, None, &[0])]);
    assert!(decode(&huge).unwrap_err().contains("more than 64000000"));
    assert!(started.elapsed().as_secs() < 2);
}

#[test]
fn a_webp_file_is_read_still_or_animated() {
    // 2 × 2, lossless, made with Pillow: opacity kept exactly.
    let still = decode(include_bytes!("still.webp")).expect("read");
    let half_green = [0, 255, 0, 128];
    let dim = [10, 20, 30, 255];
    let want = pixels(&[RED, half_green, [0, 0, 255, 0], dim]);
    assert_eq!((still.width, still.height, still.rgba), (2, 2, want));
    // 8 × 8 of rgb(200, 40, 40), lossy and without opacity.
    let lossy = decode(include_bytes!("lossy.webp")).expect("read");
    assert_eq!(lossy.rgba.len(), 8 * 8 * 4);
    let [r, g, b, a] = lossy.rgba[..4] else {
        unreachable!()
    };
    assert!(r.abs_diff(200) <= 6 && g.abs_diff(40) <= 6 && b.abs_diff(40) <= 6 && a == 255);
    // Three frames, as `three_frames`'s, made with Pillow: the last
    // blended over the second's part, cleared.
    let frames = decode_frames_within(include_bytes!("anim.webp"), MOST).expect("read");
    let got: Vec<_> = frames
        .iter()
        .map(|f| (f.image.rgba.clone(), f.duration_ms))
        .collect();
    assert_eq!(
        got,
        [
            (pixels(&[RED, GREEN]), 100),
            (pixels(&[RED, BLUE]), 200),
            (pixels(&[RED, CLEAR]), 50),
        ]
    );
    assert_eq!(
        decode(include_bytes!("anim.webp")).unwrap().rgba,
        pixels(&[RED, GREEN])
    );
    // A WebP file says how many frames it has: too many are refused first.
    assert!(decode_frames_within(include_bytes!("anim.webp"), 24).is_ok());
    let why = decode_frames_within(include_bytes!("anim.webp"), 23).unwrap_err();
    assert!(why.starts_with("3 frames of 2 × 1 pixels"), "{why}");
    // Cut between two frames, which the decoder alone would read as two.
    let cut = &include_bytes!("anim.webp")[..150];
    let why = decode_frames_within(cut, MOST).unwrap_err();
    assert!(
        why.contains("cut short: it says it has 192 bytes, but has 150"),
        "{why}"
    );
}

#[test]
fn a_picture_inside_a_webp_file_claiming_more_is_refused() {
    let mut file = include_bytes!("anim.webp").to_vec();
    let at = file.windows(4).position(|w| w == b"VP8L").expect("a frame");
    // 16,384 × 16,384, in a file of 2 × 1.
    file[at + 9..at + 13].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0x0F]);
    let why = decode_frames_within(&file, MOST).unwrap_err();
    assert!(why.contains("claims 16384 × 16384 pixels"), "{why}");
}

#[test]
fn a_still_picture_is_one_frame_and_frames_are_kept_in_turn() {
    let file = png(1, 1, &RED).expect("written");
    let frames = decode_frames_within(&file, MOST).expect("read");
    assert_eq!((frames.len(), frames[0].duration_ms), (1, 0));
    let kept = frames_kept(&three_frames(), 1000).expect("read");
    assert_eq!((kept.len(), kept[1], kept[3], kept[5]), (6, 100, 200, 50));
    assert_eq!(size(kept[2]), (2, 1));
    assert_eq!(take_pixels(kept[2]), pixels(&[RED, BLUE]));
    assert!(frames_kept(&three_frames(), -1).is_err());
}

/// Damaged GIF and WebP files never panic the decoders: each is read or
/// refused with its reason, as `tests.rs` checks PNG and JPEG.
#[test]
fn damaged_gif_and_webp_files_never_panic() {
    let cases = std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300usize);
    let mut seed = 0x0019_2A6E_u64;
    let mut next = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let good: [Vec<u8>; 4] = [
        three_frames(),
        include_bytes!("still.webp").to_vec(),
        include_bytes!("lossy.webp").to_vec(),
        include_bytes!("anim.webp").to_vec(),
    ];
    for case in 0..cases {
        let mut file = good[case % 4].clone();
        for _ in 0..1 + next() % 6 {
            let at = (next() % file.len() as u64) as usize;
            file[at] = next() as u8;
        }
        if next().is_multiple_of(4) {
            file.truncate((next() % file.len() as u64) as usize);
        }
        if let Ok(frames) = decode_frames_within(&file, 1 << 22) {
            for f in frames {
                let pixels = u64::from(f.image.width) * u64::from(f.image.height);
                assert_eq!(f.image.rgba.len() as u64, pixels * 4);
            }
        }
        let _ = decode_within(&file, 1 << 22);
    }
}
