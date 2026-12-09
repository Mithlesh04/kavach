// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pictures and sound in the forms the system's encoders take and its
//! decoders give (spec 14.38): a canvas's sRGB pixels as NV12 in
//! BT.709's limited range and back, a decoded picture's shown part, and
//! samples from -1 to 1 as 16-bit PCM.

/// BT.709's luma weights times 219/255 (limited range), in 65,536ths:
/// red, green, blue.
const LUMA: [i64; 3] = [11_966, 40_254, 4_064];
/// Blue's difference, times 224/255: red, green, blue.
const BLUE: [i64; 3] = [-6_596, -22_189, 28_785];
/// Red's difference, times 224/255: red, green, blue.
const RED: [i64; 3] = [28_785, -26_145, -2_640];

/// `weights` applied to `rgb`, a sum of `1 << shift` pixels, plus `base`.
fn weigh(weights: [i64; 3], rgb: [i64; 3], shift: u32, base: i64) -> u8 {
    let sum: i64 = weights.iter().zip(rgb).map(|(w, c)| w * c).sum();
    let scaled = (sum + (1 << (shift - 1))) >> shift;
    (base + scaled).clamp(0, 255) as u8
}

/// The `width` × `height` picture `rgba` (four bytes a pixel, row by
/// row from the top; both sides even) as NV12: a luma byte for each
/// pixel, then, for each two rows, a row of blue and red differences
/// interleaved, one pair for each 2 × 2 pixels. Opacity is dropped.
pub fn nv12(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    let pixel = |x: usize, y: usize| -> [i64; 3] {
        let at = (y * width + x) * 4;
        match rgba.get(at..at + 3) {
            Some(p) => [i64::from(p[0]), i64::from(p[1]), i64::from(p[2])],
            None => [0; 3],
        }
    };
    let mut out = vec![0u8; width * height + width * (height / 2)];
    let (luma, chroma) = out.split_at_mut(width * height);
    for y in 0..height {
        for x in 0..width {
            luma[y * width + x] = weigh(LUMA, pixel(x, y), 16, 16);
        }
    }
    for y in 0..height / 2 {
        for x in 0..width / 2 {
            let mut sum = [0i64; 3];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = pixel(2 * x + dx, 2 * y + dy);
                for k in 0..3 {
                    sum[k] += p[k];
                }
            }
            chroma[y * width + 2 * x] = weigh(BLUE, sum, 18, 128);
            chroma[y * width + 2 * x + 1] = weigh(RED, sum, 18, 128);
        }
    }
    out
}

/// BT.709's limited range back to sRGB, in 65,536ths: luma's scale, red
/// from red's difference, green from blue's and red's, blue from blue's.
const BACK: [i64; 5] = [76_309, 117_489, -13_975, -34_925, 138_438];

/// The NV12 picture `nv12`, `width` × `height` with no padding (a luma
/// byte a pixel, then for each two rows a row of the pairs of
/// differences, one pair for each 2 × 2 pixels, an odd side rounded up),
/// as sRGB pixels, four bytes a pixel, opaque.
pub fn rgba(nv12: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = width.div_ceil(2) * 2;
    let chroma = width * height;
    let mut out = Vec::with_capacity(width * height * 4);
    let byte = |at: usize| i64::from(nv12.get(at).copied().unwrap_or(128));
    for y in 0..height {
        for x in 0..width {
            let luma = (byte(y * width + x) - 16) * BACK[0];
            let pair = chroma + (y / 2) * row + (x / 2) * 2;
            let (blue, red) = (byte(pair) - 128, byte(pair + 1) - 128);
            let part = |sum: i64| ((sum + (1 << 15)) >> 16).clamp(0, 255) as u8;
            out.extend([
                part(luma + BACK[1] * red),
                part(luma + BACK[2] * blue + BACK[3] * red),
                part(luma + BACK[4] * blue),
                255,
            ]);
        }
    }
    out
}

/// The part `width` × `height` from pixel `x`, `y` of an NV12 picture in
/// a decoder's memory, `frame` (its rows `pitch` bytes apart, its
/// differences after `rows` rows), with no padding, as `rgba` takes it;
/// none when the part isn't all inside `frame`.
// Only Media Foundation's decoder reads its pictures this way, for now.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn crop(frame: &[u8], pitch: usize, rows: usize, area: [usize; 4]) -> Option<Vec<u8>> {
    let [x, y, width, height] = area;
    let (x, row) = (x / 2 * 2, width.div_ceil(2) * 2);
    let mut out = Vec::with_capacity(width * height + row * height.div_ceil(2));
    for k in 0..height {
        let at = (y + k) * pitch + x;
        out.extend_from_slice(frame.get(at..at + width)?);
    }
    for k in 0..height.div_ceil(2) {
        let at = (rows + y / 2 + k) * pitch + x;
        out.extend_from_slice(frame.get(at..at + row)?);
    }
    Some(out)
}

/// 16-bit samples as PCM bytes, little-endian.
pub fn pcm16(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// A sample from -1 to 1 as a 16-bit one; not a number is silence.
pub fn sample16(x: f32) -> i16 {
    if x.is_nan() {
        return 0;
    }
    (x.clamp(-1.0, 1.0) * 32_767.0).round() as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 × 2 picture of one colour: its four luma bytes and its one
    /// pair of differences.
    fn one(rgb: [u8; 3]) -> Vec<u8> {
        let px: Vec<u8> = (0..4).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        nv12(&px, 2, 2)
    }

    /// BT.709's limited range: black is 16, white 235, grey's differences
    /// 128, and the primaries where the standard puts them.
    #[test]
    fn colours_land_where_bt709_puts_them() {
        let table: [([u8; 3], [u8; 3]); 6] = [
            ([0, 0, 0], [16, 128, 128]),
            ([255, 255, 255], [235, 128, 128]),
            ([128, 128, 128], [126, 128, 128]),
            ([255, 0, 0], [63, 102, 240]),
            ([0, 255, 0], [173, 42, 26]),
            ([0, 0, 255], [32, 240, 118]),
        ];
        for (rgb, yuv) in table {
            let got = one(rgb);
            assert_eq!(got.len(), 6);
            assert!(got[..4].iter().all(|y| *y == yuv[0]), "{rgb:?}: {got:?}");
            assert_eq!(&got[4..], &yuv[1..], "{rgb:?}");
        }
    }

    /// Each 2 × 2 block shares one pair of differences, in its place.
    #[test]
    fn differences_are_one_pair_a_block() {
        // 4 × 2: a red block, then a blue one.
        let mut px = Vec::new();
        for _ in 0..2 {
            px.extend([
                255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255,
            ]);
        }
        let got = nv12(&px, 4, 2);
        assert_eq!(got.len(), 12);
        assert_eq!(&got[8..], &[102, 240, 240, 118]);
    }

    /// Each colour of the table comes back from its NV12 bytes within a
    /// step or two of rounding.
    #[test]
    fn nv12_turns_back_into_the_colours() {
        let colours = [
            [0, 0, 0],
            [255, 255, 255],
            [128, 128, 128],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [200, 120, 40],
        ];
        for rgb in colours {
            let back = rgba(&one(rgb), 2, 2);
            assert_eq!(back.len(), 16);
            for k in 0..3 {
                let off = i32::from(back[k]) - i32::from(rgb[k]);
                assert!(off.abs() <= 2, "{rgb:?} came back as {:?}", &back[..4]);
            }
            assert_eq!(back[3], 255);
        }
    }

    /// The shown part of a padded picture, an odd side's differences
    /// rounded up to a whole pair.
    #[test]
    fn a_padded_picture_is_cut_to_its_shown_part() {
        // 4 × 4 rows 6 bytes apart: luma k * 10 + x, differences 100 + ...
        let mut frame = Vec::new();
        for k in 0..4u8 {
            frame.extend([k * 10, k * 10 + 1, k * 10 + 2, k * 10 + 3, 0, 0]);
        }
        for k in 0..2u8 {
            frame.extend([100 + k, 110 + k, 120 + k, 130 + k, 0, 0]);
        }
        let got = crop(&frame, 6, 4, [0, 0, 3, 3]).expect("inside");
        assert_eq!(&got[..9], &[0, 1, 2, 10, 11, 12, 20, 21, 22]);
        assert_eq!(&got[9..], &[100, 110, 120, 130, 101, 111, 121, 131]);
        assert!(crop(&frame, 6, 4, [0, 2, 4, 4]).is_none());
        assert_eq!(rgba(&got, 3, 3).len(), 36);
    }

    #[test]
    fn samples_become_16_bits() {
        assert_eq!(sample16(1.0), 32_767);
        assert_eq!(sample16(-2.0), -32_767);
        assert_eq!(sample16(0.0), 0);
        assert_eq!(sample16(f32::NAN), 0);
        assert_eq!(pcm16(&[1, -2]), vec![1, 0, 254, 255]);
    }
}
