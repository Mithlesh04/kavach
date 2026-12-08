// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A JPEG file's EXIF orientation (spec 14.29): which way a camera says
//! to turn the picture it stored, read from the file's EXIF data and
//! applied, so the picture comes out upright. The data comes from
//! strangers, so every read is checked: damaged data is no orientation.

use crate::Image;

/// The orientation, 1 to 8, that EXIF data `exif` (from its TIFF header
/// on) gives; 1, as stored, when it gives none, or one outside 1 to 8.
pub(crate) fn orientation(exif: &[u8]) -> u32 {
    read(exif).filter(|o| (1..=8).contains(o)).unwrap_or(1)
}

/// The orientation tag (0x0112, a SHORT) of the first image's directory.
fn read(exif: &[u8]) -> Option<u32> {
    let big = match exif.get(..2)? {
        b"MM" => true,
        b"II" => false,
        _ => return None,
    };
    // `n` bytes from `from` as a number, in the data's byte order.
    let at = |from: usize, n: usize| -> Option<u32> {
        let part = exif.get(from..from.checked_add(n)?)?;
        let fold = |v: u32, b: &u8| (v << 8) | u32::from(*b);
        Some(match big {
            true => part.iter().fold(0, fold),
            false => part.iter().rev().fold(0, fold),
        })
    };
    if at(2, 2)? != 42 {
        return None;
    }
    let dir = usize::try_from(at(4, 4)?).ok()?;
    // Each entry is 12 bytes: tag, type, count, then the value.
    (0..at(dir, 2)?).find_map(|i| {
        let entry = dir.checked_add(2 + i as usize * 12)?;
        let ours = at(entry, 2)? == 0x0112 && at(entry.checked_add(2)?, 2)? == 3;
        if ours {
            at(entry.checked_add(8)?, 2)
        } else {
            None
        }
    })
}

/// `img` turned as orientation `o` says, so it shows upright: 2 mirrors
/// it, 3 turns it half round, 4 flips it, 5 mirrors it along its
/// diagonal, 6 turns it a quarter clockwise, 7 mirrors it along its other
/// diagonal, 8 turns it a quarter the other way. 5 to 8 swap its width
/// and height. `img`'s pixels must fill it.
pub(crate) fn upright(img: Image, o: u32) -> Image {
    if !(2..=8).contains(&o) {
        return img;
    }
    let (w, h) = (img.width as usize, img.height as usize);
    let (out_w, out_h) = if o >= 5 { (h, w) } else { (w, h) };
    let mut rgba = Vec::with_capacity(img.rgba.len());
    for y in 0..out_h {
        for x in 0..out_w {
            // The stored pixel that shows at (x, y).
            let (sx, sy) = match o {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (y, h - 1 - x),
                7 => (w - 1 - y, h - 1 - x),
                _ => (w - 1 - y, x),
            };
            let at = (sy * w + sx) * 4;
            rgba.extend_from_slice(&img.rgba[at..at + 4]);
        }
    }
    Image {
        width: out_w as u32,
        height: out_h as u32,
        rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::{orientation, upright};
    use crate::Image;

    /// EXIF data whose first directory holds `entries` (tag, type,
    /// value), in big-endian (`MM`) or little-endian (`II`) order.
    fn exif(big: bool, entries: &[(u16, u16, u16)]) -> Vec<u8> {
        let two = |v: u16| {
            if big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        };
        let four = |v: u32| {
            if big {
                v.to_be_bytes()
            } else {
                v.to_le_bytes()
            }
        };
        let mut d = if big { b"MM".to_vec() } else { b"II".to_vec() };
        d.extend(two(42));
        d.extend(four(8));
        d.extend(two(entries.len() as u16));
        for &(tag, kind, value) in entries {
            d.extend(two(tag));
            d.extend(two(kind));
            d.extend(four(1));
            d.extend(two(value));
            d.extend([0, 0]);
        }
        d.extend(four(0));
        d
    }

    #[test]
    fn the_orientation_is_read_in_either_byte_order() {
        for big in [true, false] {
            for o in 1..=8 {
                // Another tag first, as cameras write several.
                let data = exif(big, &[(0x010F, 2, 7), (0x0112, 3, o)]);
                assert_eq!(orientation(&data), u32::from(o), "big {big}, {o}");
            }
        }
    }

    #[test]
    fn missing_unknown_or_damaged_orientations_leave_the_picture() {
        assert_eq!(orientation(&exif(true, &[])), 1);
        assert_eq!(orientation(&exif(true, &[(0x0112, 3, 9)])), 1);
        assert_eq!(orientation(&exif(true, &[(0x0112, 3, 0)])), 1);
        // A LONG, not the SHORT EXIF says.
        assert_eq!(orientation(&exif(false, &[(0x0112, 4, 6)])), 1);
        assert_eq!(orientation(b"XX\0\x2a\0\0\0\x08"), 1);
        // Every cut of good data: the value ends at byte 20. And a
        // directory far past the end.
        let good = exif(false, &[(0x0112, 3, 6)]);
        for end in 0..good.len() {
            let want = if end >= 20 { 6 } else { 1 };
            assert_eq!(orientation(&good[..end]), want, "cut at {end}");
        }
        let mut far = good;
        far[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(orientation(&far), 1);
    }

    /// The picture's red parts, row by row.
    fn reds(img: &Image) -> Vec<u8> {
        img.rgba.iter().step_by(4).copied().collect()
    }

    #[test]
    fn each_orientation_shows_the_picture_upright() {
        // 3 × 2, stored as
        //   1 2 3
        //   4 5 6
        let stored = Image {
            width: 3,
            height: 2,
            rgba: (1..=6).flat_map(|v| [v, 0, 0, 255]).collect(),
        };
        let shown: [(u32, u32, [u8; 6]); 8] = [
            (3, 2, [1, 2, 3, 4, 5, 6]),
            (3, 2, [3, 2, 1, 6, 5, 4]),
            (3, 2, [6, 5, 4, 3, 2, 1]),
            (3, 2, [4, 5, 6, 1, 2, 3]),
            (2, 3, [1, 4, 2, 5, 3, 6]),
            (2, 3, [4, 1, 5, 2, 6, 3]),
            (2, 3, [6, 3, 5, 2, 4, 1]),
            (2, 3, [3, 6, 2, 5, 1, 4]),
        ];
        for (o, (w, h, red)) in (1..=8).zip(shown) {
            let img = upright(stored.clone(), o);
            assert_eq!((img.width, img.height), (w, h), "orientation {o}");
            assert_eq!(reds(&img), red, "orientation {o}");
            assert_eq!(img.rgba.len(), stored.rgba.len());
        }
    }
}
