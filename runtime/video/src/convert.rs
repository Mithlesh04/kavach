// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pictures and sound in the forms the system's encoders take (spec
//! 14.38): a canvas's sRGB pixels as NV12 in BT.709's limited range, and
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

    #[test]
    fn samples_become_16_bits() {
        assert_eq!(sample16(1.0), 32_767);
        assert_eq!(sample16(-2.0), -32_767);
        assert_eq!(sample16(0.0), 0);
        assert_eq!(sample16(f32::NAN), 0);
        assert_eq!(pcm16(&[1, -2]), vec![1, 0, 254, 255]);
    }
}
