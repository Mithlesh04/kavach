// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pictures of 16-bit parts for `image.decode16` (spec 14.29): a PNG
//! file's 16 bits a part kept whole, for heightmaps and normal maps; 8
//! bits a part widened. Written back by `png`, given eight bytes a pixel.

use crate::{Image, at_most, keep, png_frame};

/// A picture of 16-bit parts: its size, and four parts a pixel (red,
/// green, blue, opacity), row by row from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Image16 {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u16>,
}

/// The picture in a PNG file's bytes, 16 bits a part, its pixels at most
/// `most` bytes, eight a pixel: a larger one is refused from its header.
/// A part of 8 bits, or fewer, is widened, `v * 257`, so 255 is 65,535.
pub fn decode16_within(bytes: &[u8], most: u64) -> Result<Image16, String> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("this is not a PNG file".into());
    }
    let (info, buf) = png_frame(bytes, most, 8)?;
    let parts: Vec<u16> = match info.bit_depth {
        // Two bytes a part, the high one first.
        png::BitDepth::Sixteen => (buf.as_chunks::<2>().0.iter())
            .map(|p| u16::from_be_bytes(*p))
            .collect(),
        _ => buf.iter().map(|v| u16::from(*v) * 257).collect(),
    };
    const ALL: u16 = u16::MAX;
    let rgba = match info.color_type {
        png::ColorType::Rgba => parts,
        png::ColorType::Rgb => (parts.as_chunks::<3>().0.iter())
            .flat_map(|p| [p[0], p[1], p[2], ALL])
            .collect(),
        png::ColorType::GrayscaleAlpha => (parts.as_chunks::<2>().0.iter())
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => parts.iter().flat_map(|g| [*g, *g, *g, ALL]).collect(),
        png::ColorType::Indexed => return Err("this PNG file's palette can't be read".into()),
    };
    Ok(Image16 {
        width: info.width,
        height: info.height,
        rgba,
    })
}

/// Decodes `bytes` as `decode16_within` does and keeps the picture, as
/// `image.decode` keeps one, its pixels as bytes, each part's low byte
/// first: its number, for `size` and `take_pixels`.
pub fn decode16_kept(bytes: &[u8], most: i64) -> Result<i64, String> {
    let img = decode16_within(bytes, at_most(most)?)?;
    Ok(keep(Image {
        width: img.width,
        height: img.height,
        rgba: img.rgba.iter().flat_map(|p| p.to_le_bytes()).collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::{Image16, decode16_kept, decode16_within};
    use crate::{decode, png, size, take_pixels};

    /// A PNG file of `w` × `h` pixels of `color` at `depth`, from `data`
    /// as the file stores it.
    fn file(w: u32, h: u32, color: png::ColorType, depth: png::BitDepth, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(color);
        e.set_depth(depth);
        let mut writer = e.write_header().unwrap();
        writer.write_image_data(data).unwrap();
        writer.finish().unwrap();
        out
    }

    /// `parts` as `png` and `std.image` take them: the low byte first.
    fn le(parts: &[u16]) -> Vec<u8> {
        parts.iter().flat_map(|p| p.to_le_bytes()).collect()
    }

    #[test]
    fn sixteen_bits_a_part_are_kept_whole() {
        use png::{BitDepth::Sixteen, ColorType as C};
        // Grey, then grey and opacity, then RGB, high bytes first.
        let cases: [(C, &[u8], [u16; 4]); 4] = [
            (
                C::Grayscale,
                &[0x12, 0x34],
                [0x1234, 0x1234, 0x1234, 65_535],
            ),
            (C::GrayscaleAlpha, &[0, 1, 0x80, 0], [1, 1, 1, 0x8000]),
            (C::Rgb, &[0, 1, 0, 2, 0xFF, 0xFE], [1, 2, 65_534, 65_535]),
            (
                C::Rgba,
                &[1, 0, 0, 0, 0, 3, 0xAB, 0xCD],
                [256, 0, 3, 0xABCD],
            ),
        ];
        for (color, data, want) in cases {
            let img = decode16_within(&file(1, 1, color, Sixteen, data), 8).expect("read");
            assert_eq!(img.rgba, want, "{color:?}");
        }
    }

    #[test]
    fn eight_bits_and_fewer_are_widened() {
        use png::{BitDepth, ColorType as C};
        let rgb = file(1, 1, C::Rgb, BitDepth::Eight, &[0, 1, 255]);
        let img = decode16_within(&rgb, 8).expect("read");
        assert_eq!(img.rgba, [0, 257, 65_535, 65_535]);
        // Two pixels of one bit: black, then white.
        let bits = file(2, 1, C::Grayscale, BitDepth::One, &[0b0100_0000]);
        let img = decode16_within(&bits, 16).expect("read");
        assert_eq!(img.rgba, [0, 0, 0, 65_535, 65_535, 65_535, 65_535, 65_535]);
    }

    #[test]
    fn png_writes_sixteen_bits_and_reads_them_back() {
        let parts = [1, 258, 65_535, 0, 12_345, 54_321, 7, 65_534];
        let written = png(2, 1, &le(&parts)).expect("written");
        let want = Image16 {
            width: 2,
            height: 1,
            rgba: parts.to_vec(),
        };
        assert_eq!(decode16_within(&written, 16), Ok(want));
        // `image.decode` reads the same file, its parts' high 8 bits.
        assert_eq!(
            decode(&written).unwrap().rgba,
            [0, 1, 255, 0, 48, 212, 0, 255]
        );
    }

    #[test]
    fn most_counts_eight_bytes_a_pixel() {
        let written = png(2, 1, &le(&[9; 8])).unwrap();
        assert!(decode16_within(&written, 16).is_ok());
        let why = decode16_within(&written, 15).unwrap_err();
        assert_eq!(
            why,
            "the picture would be 2 × 1 pixels, 16 bytes, more than 15"
        );
    }

    #[test]
    fn only_png_files_are_read() {
        let jpeg = include_bytes!("red.jpg");
        assert_eq!(
            decode16_within(jpeg, 1 << 20).unwrap_err(),
            "this is not a PNG file"
        );
        let cut = png(2, 1, &le(&[9; 8])).unwrap();
        assert!(decode16_within(&cut[..cut.len() - 20], 64).is_err());
        assert!(
            decode16_kept(b"\x89PNG", -1)
                .unwrap_err()
                .contains("below 0")
        );
    }

    #[test]
    fn a_kept_picture_gives_its_parts_low_byte_first() {
        let written = png(1, 1, &le(&[1, 2, 3, 0xABCD])).unwrap();
        let n = decode16_kept(&written, 8).expect("kept");
        assert_eq!(size(n), (1, 1));
        assert_eq!(take_pixels(n), [1, 0, 2, 0, 3, 0, 0xCD, 0xAB]);
    }
}
