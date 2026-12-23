// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A picture's size from its file's header, without decoding its pixels
//! (`image.size`, spec 14.29): the size `image.decode` gives at full
//! size, a JPEG file's turned upright as its EXIF data says.

use crate::{exif, too_big_each};

/// The width and height of the picture in a PNG, JPEG, GIF or WebP
/// file's bytes, read from its header; or why there is none. A side
/// outside 1 to 65,535 is refused, as `decode` refuses it.
pub fn size_of(bytes: &[u8]) -> Result<(u32, u32), String> {
    let (width, height) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let bad = |e: png::DecodingError| format!("this PNG file can't be read: {e}");
        let reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .map_err(bad)?;
        (reader.info().width, reader.info().height)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        jpeg_size(bytes)?
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        let bad = |e: ::gif::DecodingError| format!("this GIF file can't be read: {e}");
        let decoder = ::gif::DecodeOptions::new().read_info(bytes).map_err(bad)?;
        (u32::from(decoder.width()), u32::from(decoder.height()))
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(&b"WEBP"[..]) {
        let bad = |e: image_webp::DecodingError| format!("this WebP file can't be read: {e}");
        let decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(bad)?;
        decoder.dimensions()
    } else {
        return Err("this is not a PNG, JPEG, GIF or WebP file".into());
    };
    // Only the sides: no pixels are made, so `most` has nothing to bound.
    too_big_each(width, height, u64::MAX, 0)?;
    Ok((width, height))
}

/// A JPEG file's size from its frame header, its sides swapped when its
/// EXIF data turns it a quarter (orientations 5 to 8).
fn jpeg_size(bytes: &[u8]) -> Result<(u32, u32), String> {
    let bad = |e: jpeg_decoder::Error| format!("this JPEG file can't be read: {e}");
    let mut decoder = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
    decoder.read_info().map_err(bad)?;
    let info = decoder.info().ok_or("this JPEG file has no size")?;
    let (w, h) = (u32::from(info.width), u32::from(info.height));
    let turn = decoder.exif_data().map_or(1, exif::orientation);
    Ok(if turn >= 5 { (h, w) } else { (w, h) })
}

#[cfg(test)]
mod tests {
    use super::size_of;

    /// Each kind of file's size from its header is the size `decode`
    /// gives, a turned JPEG's too.
    #[test]
    fn the_header_gives_the_decoded_size() {
        let png = crate::png(3, 2, &[0; 3 * 2 * 4]).expect("a PNG file");
        let gif = crate::frames_tests::three_frames();
        let files: [&[u8]; 7] = [
            &png,
            &gif,
            include_bytes!("red.jpg"),
            include_bytes!("turned.jpg"),
            include_bytes!("wide.jpg"),
            include_bytes!("still.webp"),
            include_bytes!("anim.webp"),
        ];
        for file in files {
            let img = crate::decode(file).expect("a picture");
            assert_eq!(size_of(file), Ok((img.width, img.height)));
        }
    }

    /// A cut header, and bytes of no picture, are refused, never a panic.
    #[test]
    fn cut_headers_and_other_bytes_are_refused() {
        let jpeg: &[u8] = include_bytes!("red.jpg");
        for cut in [0, 3, 10, 20] {
            assert!(size_of(&jpeg[..cut]).is_err(), "cut at {cut}");
        }
        assert!(size_of(b"hello").is_err());
        // A GIF header claiming 0 × 0.
        assert!(size_of(b"GIF89a\0\0\0\0\0\0\0").is_err());
    }
}
