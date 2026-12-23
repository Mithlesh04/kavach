// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Images for `std.image` (spec 14.29, decisions 0117 and 0192): PNG,
//! JPEG, GIF and WebP files decoded to RGBA pixels, 8 bits a part, row by
//! row from the top, or a PNG file's 16 bits a part (`sixteen.rs`), an
//! animated file's frames each whole, and PNG written. A JPEG file is turned upright as its EXIF data says, and can
//! be decoded smaller. A decoded image is kept by number until
//! `std.image` has read its size and pixels.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

mod exif;
mod float;
mod gif;
mod hdr;
mod openexr;
mod sixteen;
mod size;
mod webp;

pub use float::{FloatImage, decode_float_kept, decode_float_within, take_float_pixels};
pub use sixteen::{Image16, decode16_kept, decode16_within};
pub use size::size_of;

#[cfg(test)]
mod frames_tests;
#[cfg(test)]
mod tests;

/// A picture: its size, and four bytes a pixel (red, green, blue,
/// opacity), row by row from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// One frame of an animation: the whole picture as it shows, and for how
/// many milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub image: Image,
    pub duration_ms: u32,
}

/// The most bytes of pixels `image.decode` makes unless told otherwise
/// (spec 14.29): four a pixel.
pub const MOST: u64 = 64_000_000;

/// The picture in a PNG, JPEG, GIF or WebP file's bytes, told apart by
/// their first bytes, an animated file's first frame; or why there is
/// none. At most `MOST` bytes of pixels.
pub fn decode(bytes: &[u8]) -> Result<Image, String> {
    decode_within(bytes, MOST)
}

/// As `decode`, with pixels of at most `most` bytes, four a pixel: a
/// larger picture is refused from its header, before it is decoded, so a
/// small hostile file can't make a huge one (spec 14.29).
pub fn decode_within(bytes: &[u8], most: u64) -> Result<Image, String> {
    decode_reduced(bytes, most, u32::MAX)
}

/// As `decode_within`, a JPEG file whose longer side is past `max_side`
/// decoded at 1/2, 1/4 or 1/8 of its size: the smallest of these whose
/// longer side is still at least `max_side`. Other files come out whole
/// (spec 14.29). `most` counts the picture at its full size.
pub fn decode_reduced(bytes: &[u8], most: u64, max_side: u32) -> Result<Image, String> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        png_image(bytes, most)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        jpeg_image(bytes, most, max_side)
    } else {
        let first = animated(bytes, most, false)?.into_iter().next();
        first
            .map(|f| f.image)
            .ok_or_else(|| "this file has no picture".to_string())
    }
}

/// Every frame in a GIF or WebP file's bytes, each the whole picture, all
/// their pixels together at most `most` bytes; a still picture, in any of
/// the four formats, is one frame of 0 ms (spec 14.29).
pub fn decode_frames_within(bytes: &[u8], most: u64) -> Result<Vec<Frame>, String> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        let image = decode_within(bytes, most)?;
        return Ok(vec![Frame {
            image,
            duration_ms: 0,
        }]);
    }
    animated(bytes, most, true)
}

/// A GIF or WebP file's frames, never none: all of them, or only the
/// first.
fn animated(bytes: &[u8], most: u64, all: bool) -> Result<Vec<Frame>, String> {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        self::gif::frames(bytes, most, all)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]) {
        webp::frames(bytes, most, all)
    } else {
        Err("this is not a PNG, JPEG, GIF or WebP file".into())
    }
}

/// Why a picture of `width` × `height` pixels can't be read within `most`
/// bytes, if it can't: a side outside 1 to 65,535, which an `Image` can't
/// hold, or more than `most` bytes of pixels.
pub(crate) fn too_big(width: u32, height: u32, most: u64) -> Result<(), String> {
    too_big_each(width, height, most, 4)
}

/// As `too_big`, a pixel taking `each` bytes.
pub(crate) fn too_big_each(width: u32, height: u32, most: u64, each: u64) -> Result<(), String> {
    let side = 1..=65_535;
    if !side.contains(&width) || !side.contains(&height) {
        return Err(format!(
            "the picture is {width} × {height} pixels: its sides must be 1 to 65,535"
        ));
    }
    let bytes = u64::from(width) * u64::from(height) * each;
    match bytes > most {
        true => Err(format!(
            "the picture would be {width} × {height} pixels, {bytes} bytes, more than {most}"
        )),
        false => Ok(()),
    }
}

/// A PNG file's picture as the `png` crate gives it, its pixels at most
/// `most` bytes, `each` a pixel, checked from its header: palettes and
/// low bit depths widened to 8 bits, and 16-bit parts cut to 8 unless
/// `each` is 8, two bytes a part.
pub(crate) fn png_frame(
    bytes: &[u8],
    most: u64,
    each: u64,
) -> Result<(png::OutputInfo, Vec<u8>), String> {
    let bad = |e: png::DecodingError| format!("this PNG file can't be read: {e}");
    // `too_big` bounds the picture; the decoder's own budget covers its
    // other buffers too.
    let budget = usize::try_from(most.saturating_mul(2)).unwrap_or(usize::MAX);
    let limits = png::Limits {
        bytes: budget.max(64 << 20),
    };
    let mut decoder = png::Decoder::new_with_limits(std::io::Cursor::new(bytes), limits);
    decoder.set_transformations(match each {
        8 => png::Transformations::EXPAND,
        _ => png::Transformations::EXPAND | png::Transformations::STRIP_16,
    });
    let mut reader = decoder.read_info().map_err(bad)?;
    too_big_each(reader.info().width, reader.info().height, most, each)?;
    let size = reader
        .output_buffer_size()
        .ok_or("this PNG file is too big")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(bad)?;
    buf.truncate(info.buffer_size());
    Ok((info, buf))
}

fn png_image(bytes: &[u8], most: u64) -> Result<Image, String> {
    let (info, buf) = png_frame(bytes, most, 4)?;
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        png::ColorType::Indexed => return Err("this PNG file's palette can't be read".into()),
    };
    Ok(Image {
        width: info.width,
        height: info.height,
        rgba,
    })
}

fn jpeg_image(bytes: &[u8], most: u64, max_side: u32) -> Result<Image, String> {
    let bad = |e: jpeg_decoder::Error| format!("this JPEG file can't be read: {e}");
    let mut decoder = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    // The header first: a JPEG's missing data is decoded as zeros, so the
    // size it claims alone decides the work. A progressive file keeps data
    // for every pixel of its full size, so a smaller size changes nothing.
    decoder.read_info().map_err(bad)?;
    let claimed = decoder.info().ok_or("this JPEG file has no size")?;
    too_big(u32::from(claimed.width), u32::from(claimed.height), most)?;
    // Decoded smaller, the decoder picking the scale, sides rounded up. A
    // lossless file has no smaller sizes: it comes out whole.
    let longer = claimed.width.max(claimed.height);
    let lossless = claimed.coding_process == jpeg_decoder::CodingProcess::Lossless;
    if u32::from(longer) > max_side && !lossless {
        let side = u16::try_from(max_side).unwrap_or(longer);
        decoder.scale(side, side).map_err(bad)?;
    }
    let pixels = decoder.decode().map_err(bad)?;
    let info = decoder.info().ok_or("this JPEG file has no size")?;
    use jpeg_decoder::PixelFormat as F;
    let each = match info.pixel_format {
        F::L8 => 1,
        F::L16 => 2,
        F::RGB24 => 3,
        F::CMYK32 => 4,
    };
    if pixels.len() != usize::from(info.width) * usize::from(info.height) * each {
        return Err("this JPEG file's pixels don't fill its size".into());
    }
    let rgba = match info.pixel_format {
        F::RGB24 => pixels
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        F::L8 => pixels.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        // Two bytes a pixel, the high one first.
        F::L16 => pixels
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], 255])
            .collect(),
        F::CMYK32 => (pixels.as_chunks::<4>().0.iter())
            .flat_map(|p| {
                let k = 255 - u16::from(p[3]);
                let part = |c: u8| ((255 - u16::from(c)) * k / 255) as u8;
                [part(p[0]), part(p[1]), part(p[2]), 255]
            })
            .collect(),
    };
    let img = Image {
        width: u32::from(info.width),
        height: u32::from(info.height),
        rgba,
    };
    // Turned upright, as the camera that took it says.
    let turn = decoder.exif_data().map_or(1, exif::orientation);
    Ok(exif::upright(img, turn))
}

/// `rgba` (`width` × `height` pixels, four bytes each) as a PNG file; or
/// eight bytes each, 16-bit parts with the low byte first, as
/// `image.png16` gives them, as a PNG file of 16 bits a part.
pub fn png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let pixels = u64::from(width) * u64::from(height);
    let sixteen = rgba.len() as u64 == pixels * 8;
    if !(sixteen || rgba.len() as u64 == pixels * 4) || width == 0 || height == 0 {
        return Err(format!(
            "{width} × {height} pixels take {} bytes",
            pixels * 4
        ));
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(match sixteen {
        true => png::BitDepth::Sixteen,
        false => png::BitDepth::Eight,
    });
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    // A PNG file stores a 16-bit part with its high byte first.
    let data: std::borrow::Cow<[u8]> = match sixteen {
        true => (rgba.as_chunks::<2>().0.iter())
            .flat_map(|p| [p[1], p[0]])
            .collect(),
        false => rgba.into(),
    };
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

fn kept() -> MutexGuard<'static, (HashMap<i64, Image>, i64)> {
    static KEPT: OnceLock<Mutex<(HashMap<i64, Image>, i64)>> = OnceLock::new();
    KEPT.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Decodes `bytes`, its pixels at most `most` bytes, a JPEG file smaller
/// when its longer side is past `max_side`, and keeps the picture: its
/// number. `std.image` makes sure `max_side` is at least 1.
pub fn decode_kept(bytes: &[u8], most: i64, max_side: i64) -> Result<i64, String> {
    let side = u32::try_from(max_side.max(1)).unwrap_or(u32::MAX);
    Ok(keep(decode_reduced(bytes, at_most(most)?, side)?))
}

/// Decodes every frame in `bytes`, their pixels together at most `most`
/// bytes, and keeps each picture: its number, then its duration, for each
/// frame in turn.
pub fn frames_kept(bytes: &[u8], most: i64) -> Result<Vec<i64>, String> {
    let frames = decode_frames_within(bytes, at_most(most)?)?;
    let kept = frames
        .into_iter()
        .map(|f| [keep(f.image), i64::from(f.duration_ms)]);
    Ok(kept.flatten().collect())
}

/// `most` as `std.image` gives it: never below 0 (spec 14.29).
pub(crate) fn at_most(most: i64) -> Result<u64, String> {
    u64::try_from(most).map_err(|_| format!("`most` is {most}: it can't be below 0"))
}

/// Keeps `img` until `std.image` has read its size and pixels (as
/// `take_pixels` does): its number. The clipboard's picture comes this
/// way too (spec 14.17).
pub fn keep(img: Image) -> i64 {
    let mut k = kept();
    k.1 += 1;
    let n = k.1;
    k.0.insert(n, img);
    n
}

/// Picture `n`'s size; `(0, 0)` once it is gone.
pub fn size(n: i64) -> (i64, i64) {
    kept()
        .0
        .get(&n)
        .map_or((0, 0), |i| (i64::from(i.width), i64::from(i.height)))
}

/// Picture `n`'s pixels, taking them: the picture is let go.
pub fn take_pixels(n: i64) -> Vec<u8> {
    kept().0.remove(&n).map(|i| i.rgba).unwrap_or_default()
}
