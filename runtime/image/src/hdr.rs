// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Radiance `.hdr` files (spec 14.29): pixels of three 8-bit parts sharing
//! one exponent (RGBE), flat or run-length coded, read into linear 32-bit
//! floats. Written in safe Rust, with no crate: every count and offset is
//! checked against the file and the row.

use crate::too_big;

/// A picture of floats: its size, and four parts a pixel (red, green,
/// blue, opacity), linear, row by row from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<f32>,
}

/// Bytes a float pixel takes: four parts of four bytes.
const PIXEL: u64 = 16;

const CUT: &str = "this Radiance file is cut short";

/// Whether `bytes` start as a Radiance file does.
pub(crate) fn is_hdr(bytes: &[u8]) -> bool {
    bytes.starts_with(b"#?")
}

/// The picture in Radiance file `bytes`, its pixels at most `most` bytes,
/// sixteen a pixel; a larger one is refused from its header.
pub(crate) fn decode(bytes: &[u8], most: u64) -> Result<FloatImage, String> {
    let mut at = 0;
    let first = line(bytes, &mut at).ok_or(CUT)?;
    if !first.starts_with(b"#?") {
        return Err("this is not a Radiance file".into());
    }
    // Variables, one a line, up to an empty line.
    loop {
        let l = line(bytes, &mut at).ok_or(CUT)?;
        if l.is_empty() {
            break;
        }
        if let Some(format) = l.strip_prefix(b"FORMAT=")
            && format.trim_ascii() != b"32-bit_rle_rgbe"
        {
            return Err("this Radiance file's colours aren't RGB: only RGBE is read".into());
        }
    }
    let (width, height) = size(line(bytes, &mut at).ok_or(CUT)?)?;
    too_big(width, height, u64::MAX)?;
    let need = u64::from(width) * u64::from(height) * PIXEL;
    if need > most {
        return Err(format!(
            "the picture would be {width} × {height} pixels, {need} bytes, more than {most}"
        ));
    }
    let w = width as usize;
    let mut row = vec![[0u8; 4]; w];
    let mut rgba = Vec::with_capacity(w * height as usize * 4);
    for _ in 0..height {
        scanline(bytes, &mut at, &mut row)?;
        rgba.extend(row.iter().flat_map(|p| linear(*p)));
    }
    Ok(FloatImage {
        width,
        height,
        rgba,
    })
}

/// The line at `*at`, without its `\n`, moving past it; none at the end.
fn line<'a>(bytes: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    let rest = bytes.get(*at..)?;
    let end = rest.iter().position(|b| *b == b'\n')?;
    *at += end + 1;
    Some(&rest[..end])
}

/// The size line, `-Y height +X width`: rows from the top, each from the
/// left, as nearly every file is. Other orders are refused.
fn size(l: &[u8]) -> Result<(u32, u32), String> {
    let text = std::str::from_utf8(l).unwrap_or("");
    let parts: Vec<&str> = text.split_ascii_whitespace().collect();
    let bad = || format!("this Radiance file's size line `{text}` can't be read");
    match parts[..] {
        ["-Y", h, "+X", w] => {
            let h = h.parse::<u32>().map_err(|_| bad())?;
            let w = w.parse::<u32>().map_err(|_| bad())?;
            Ok((w, h))
        }
        [_, _, _, _] => Err(format!(
            "this Radiance file's rows are in another order (`{text}`): only `-Y … +X …` is read"
        )),
        _ => Err(bad()),
    }
}

/// One row of pixels read into `row`: run-length coded by part, when the
/// row starts `2 2` and its width; otherwise flat, with the old runs
/// that repeat the pixel before.
fn scanline(data: &[u8], at: &mut usize, row: &mut [[u8; 4]]) -> Result<(), String> {
    let w = row.len();
    let over = "this Radiance file's runs go past the end of a row";
    let head = data.get(*at..*at + 4).ok_or(CUT)?;
    if (8..=0x7fff).contains(&w) && head[0] == 2 && head[1] == 2 && head[2] & 0x80 == 0 {
        let said = (usize::from(head[2]) << 8) | usize::from(head[3]);
        if said != w {
            return Err(format!(
                "a row of this Radiance file says it is {said} wide, not {w}"
            ));
        }
        *at += 4;
        for part in 0..4 {
            let mut x = 0;
            while x < w {
                let count = *data.get(*at).ok_or(CUT)?;
                *at += 1;
                if count > 128 {
                    let n = usize::from(count - 128);
                    let v = *data.get(*at).ok_or(CUT)?;
                    *at += 1;
                    for p in row.get_mut(x..x + n).ok_or(over)? {
                        p[part] = v;
                    }
                    x += n;
                } else if count == 0 {
                    return Err("this Radiance file has a run of no pixels".into());
                } else {
                    let n = usize::from(count);
                    let from = data.get(*at..*at + n).ok_or(CUT)?;
                    for (p, v) in row.get_mut(x..x + n).ok_or(over)?.iter_mut().zip(from) {
                        p[part] = *v;
                    }
                    *at += n;
                    x += n;
                }
            }
        }
        return Ok(());
    }
    // Flat: four bytes a pixel. `1 1 1 n` repeats the pixel before n
    // times, each such run in a row counting 256 times the one before.
    let (mut x, mut shift) = (0, 0u32);
    while x < w {
        let Some(&[r, g, b, e]) = data.get(*at..*at + 4) else {
            return Err(CUT.into());
        };
        *at += 4;
        if (r, g, b) == (1, 1, 1) {
            let before = *row
                .get(x.wrapping_sub(1))
                .ok_or("this Radiance file repeats a pixel before the first")?;
            let n = usize::from(e)
                .checked_shl(shift)
                .filter(|_| shift < 24)
                .ok_or(over)?;
            row.get_mut(x..x + n).ok_or(over)?.fill(before);
            x += n;
            shift += 8;
        } else {
            row[x] = [r, g, b, e];
            x += 1;
            shift = 0;
        }
    }
    Ok(())
}

/// An RGBE pixel as linear floats, fully opaque: each part times
/// 2^(exponent − 136), made from its bits so every machine gives the same.
fn linear([r, g, b, e]: [u8; 4]) -> [f32; 4] {
    if e == 0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let k = i32::from(e) - 136;
    let scale = if k >= -126 {
        f32::from_bits(((k + 127) as u32) << 23)
    } else {
        f32::from_bits(1 << (k + 149))
    };
    [
        f32::from(r) * scale,
        f32::from(g) * scale,
        f32::from(b) * scale,
        1.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::{FloatImage, decode, linear};

    fn file(size: &str, pixels: &[u8]) -> Vec<u8> {
        let mut f = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\nEXPOSURE=1.0\n\n".to_vec();
        f.extend_from_slice(size.as_bytes());
        f.push(b'\n');
        f.extend_from_slice(pixels);
        f
    }

    #[test]
    fn parts_share_one_exponent() {
        assert_eq!(linear([128, 64, 0, 129]), [1.0, 0.5, 0.0, 1.0]);
        assert_eq!(linear([200, 1, 1, 0]), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(linear([128, 0, 0, 137]), [256.0, 0.0, 0.0, 1.0]);
        // The smallest exponents give exact numbers below f32's normal
        // range.
        assert_eq!(
            linear([1, 0, 0, 1]),
            [f32::from_bits(1 << 14), 0.0, 0.0, 1.0]
        );
        assert_eq!(linear([255, 0, 0, 255])[0], 255.0 * 2f32.powi(119));
    }

    #[test]
    fn a_flat_file_reads_row_by_row_from_the_top() {
        let f = file("-Y 2 +X 1", &[128, 0, 0, 129, 0, 128, 0, 130]);
        assert_eq!(
            decode(&f, 1000).expect("read"),
            FloatImage {
                width: 1,
                height: 2,
                rgba: vec![1.0, 0.0, 0.0, 1.0, 0.0, 2.0, 0.0, 1.0],
            }
        );
    }

    #[test]
    fn run_length_rows_read_by_part() {
        // A row of 8: red a run of 8, green 4 literals then a run of 4,
        // blue a run, exponents a run.
        let row = [
            2, 2, 0, 8, // the row's head
            136, 128, // red: 8 × 128
            4, 1, 2, 3, 4, 132, 64, // green
            136, 0, // blue
            136, 129, // exponents
        ];
        let img = decode(&file("-Y 1 +X 8", &row), 1000).expect("read");
        let reds: Vec<f32> = img.rgba.iter().step_by(4).copied().collect();
        let greens: Vec<f32> = img.rgba.iter().skip(1).step_by(4).copied().collect();
        assert_eq!(reds, vec![1.0; 8]);
        assert_eq!(
            greens,
            [1, 2, 3, 4, 64, 64, 64, 64].map(|g| g as f32 / 128.0)
        );
    }

    #[test]
    fn old_runs_repeat_the_pixel_before() {
        let f = file("-Y 1 +X 4", &[128, 0, 0, 129, 1, 1, 1, 3]);
        let img = decode(&f, 1000).expect("read");
        assert_eq!(img.rgba, [1.0, 0.0, 0.0, 1.0].repeat(4));
        // A run with no pixel before it, or past the row, is refused.
        assert!(decode(&file("-Y 1 +X 4", &[1, 1, 1, 3]), 1000).is_err());
        assert!(decode(&file("-Y 1 +X 2", &[9, 9, 9, 129, 1, 1, 1, 3]), 1000).is_err());
    }

    #[test]
    fn sizes_are_checked_from_the_header() {
        // 1000 × 1000 pixels take 16,000,000 bytes: refused before any is
        // read, though the file has none.
        let big = file("-Y 1000 +X 1000", &[]);
        assert!(decode(&big, 15_999_999).unwrap_err().contains("more than"));
        assert!(decode(&big, 16_000_000).unwrap_err().contains("cut short"));
        assert!(
            decode(&file("-Y 0 +X 4", &[]), 1000)
                .unwrap_err()
                .contains("1 to 65,535")
        );
        assert!(decode(&file("-Y 1 +X 70000", &[]), u64::MAX).is_err());
    }

    #[test]
    fn other_files_are_refused() {
        let xyz = b"#?RADIANCE\nFORMAT=32-bit_rle_xyze\n\n-Y 1 +X 1\n\0\0\0\0";
        assert!(decode(xyz, 1000).unwrap_err().contains("RGB"));
        assert!(
            decode(&file("+Y 1 +X 1", &[0; 4]), 1000)
                .unwrap_err()
                .contains("order")
        );
        assert!(decode(&file("-Y one +X 1", &[0; 4]), 1000).is_err());
        assert!(decode(b"#?RADIANCE\nno end", 1000).is_err());
        // A run past the row, a run of none, a row of the wrong width.
        assert!(decode(&file("-Y 1 +X 8", &[2, 2, 0, 8, 137, 1]), 1000).is_err());
        assert!(decode(&file("-Y 1 +X 8", &[2, 2, 0, 8, 0]), 1000).is_err());
        assert!(decode(&file("-Y 1 +X 8", &[2, 2, 0, 9, 136, 1]), 1000).is_err());
    }

    #[test]
    fn every_cut_of_a_file_is_refused_never_a_panic() {
        let row = [
            2, 2, 0, 8, 136, 128, 4, 1, 2, 3, 4, 132, 64, 136, 0, 136, 129,
        ];
        let whole = file("-Y 1 +X 8", &row);
        for end in 0..whole.len() {
            assert!(decode(&whole[..end], 1000).is_err(), "cut at {end}");
        }
        // Every one-byte change reads or is refused, never a panic.
        for i in 0..whole.len() {
            for v in [0, 1, 2, 127, 128, 129, 255] {
                let mut f = whole.clone();
                f[i] = v;
                let _ = decode(&f, 1000);
            }
        }
    }
}
