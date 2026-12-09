// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! OpenEXR files (spec 14.29, decision 0206) through the `exr` crate: the
//! first layer with red, green and blue channels, at its largest size,
//! as linear 32-bit floats. Every layer's size is checked from the
//! headers before any pixel is read.

use crate::float::{FloatImage, float_too_big};
use ::exr::meta::MetaData;
use ::exr::prelude::{ReadChannels, ReadLayers};
use std::io::Cursor;

/// Whether `bytes` start as an OpenEXR file does.
pub(crate) fn is_exr(bytes: &[u8]) -> bool {
    bytes.starts_with(&::exr::meta::magic_number::BYTES)
}

/// The picture in OpenEXR file `bytes`, its pixels at most `most` bytes,
/// sixteen a pixel. All the file's layers together must fit `most`, as
/// the reader may make room for any of them.
pub(crate) fn decode(bytes: &[u8], most: u64) -> Result<FloatImage, String> {
    let bad = |e: ::exr::error::Error| format!("this OpenEXR file can't be read: {e}");
    let meta = MetaData::read_from_buffered(Cursor::new(bytes), false).map_err(bad)?;
    let mut all = 0u64;
    for header in &meta.headers {
        let size = header.layer_size;
        let side = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        float_too_big(side(size.0), side(size.1), most)?;
        all = all.saturating_add(size.0 as u64 * size.1 as u64 * 16);
    }
    if all > most {
        return Err(format!(
            "the file's {} layers would take {all} bytes, more than {most}",
            meta.headers.len()
        ));
    }
    let image = ::exr::prelude::read()
        .no_deep_data()
        .largest_resolution_level()
        .rgba_channels(
            |size, _| (size.0, vec![0f32; size.0 * size.1 * 4]),
            |(w, px): &mut (usize, Vec<f32>), at, (r, g, b, a): (f32, f32, f32, f32)| {
                let i = (at.1 * *w + at.0) * 4;
                if let Some(p) = px.get_mut(i..i + 4) {
                    p.copy_from_slice(&[r, g, b, a]);
                }
            },
        )
        .first_valid_layer()
        .all_attributes()
        .from_buffered(Cursor::new(bytes))
        .map_err(bad)?;
    let size = image.layer_data.size;
    let (_, rgba) = image.layer_data.channel_data.pixels;
    Ok(FloatImage {
        width: size.0 as u32,
        height: size.1 as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::decode;
    use ::exr::prelude::{
        Compression, Encoding, Image, Layer, LayerAttributes, SpecificChannels, Vec2, WritableImage,
    };
    use std::io::Cursor;

    /// A 3 × 2 OpenEXR file written by `exr` with `compression`: pixel
    /// (x, y) is (x, y, x + y, 0.5), as halves or floats.
    fn file(compression: Compression, half: bool) -> Vec<u8> {
        let encoding = Encoding {
            compression,
            ..Encoding::FAST_LOSSLESS
        };
        let mut out = Cursor::new(Vec::new());
        let at = |p: Vec2<usize>| (p.0 as f32, p.1 as f32, (p.0 + p.1) as f32, 0.5f32);
        if half {
            let channels = SpecificChannels::rgba(|p| {
                let (r, g, b, a) = at(p);
                use ::exr::prelude::f16;
                (
                    f16::from_f32(r),
                    f16::from_f32(g),
                    f16::from_f32(b),
                    f16::from_f32(a),
                )
            });
            let layer = Layer::new((3, 2), LayerAttributes::default(), encoding, channels);
            Image::from_layer(layer)
                .write()
                .to_buffered(&mut out)
                .expect("written");
        } else {
            let channels = SpecificChannels::rgba(at);
            let layer = Layer::new((3, 2), LayerAttributes::default(), encoding, channels);
            Image::from_layer(layer)
                .write()
                .to_buffered(&mut out)
                .expect("written");
        }
        out.into_inner()
    }

    fn expected() -> Vec<f32> {
        let mut px = Vec::new();
        for y in 0..2 {
            for x in 0..3 {
                px.extend([x as f32, y as f32, (x + y) as f32, 0.5]);
            }
        }
        px
    }

    #[test]
    fn every_compression_reads_back_row_by_row_from_the_top() {
        use Compression::*;
        // Lossless for these small whole numbers: PXR24 keeps 24 bits of a
        // float, and a half holds them exactly.
        for c in [
            Uncompressed,
            RLE,
            ZIP1,
            ZIP16,
            PIZ,
            PXR24,
            B44,
            B44A,
            DWAA(None),
            DWAB(None),
        ] {
            let lossy = matches!(c, B44 | B44A | DWAA(_) | DWAB(_));
            for half in [true, false] {
                let img = decode(&file(c, half), 1000).unwrap_or_else(|e| panic!("{c:?}: {e}"));
                assert_eq!((img.width, img.height), (3, 2));
                if lossy {
                    let near = img
                        .rgba
                        .iter()
                        .zip(expected())
                        .all(|(a, b)| (a - b).abs() < 0.1);
                    assert!(near, "{c:?}, half {half}: {:?}", img.rgba);
                } else {
                    assert_eq!(img.rgba, expected(), "{c:?}, half {half}");
                }
            }
        }
    }

    #[test]
    fn sizes_are_checked_from_the_headers() {
        let f = file(Compression::Uncompressed, false);
        assert!(decode(&f, 96).is_ok());
        assert!(decode(&f, 95).unwrap_err().contains("more than 95"));
    }

    #[test]
    fn every_cut_or_changed_byte_is_refused_or_read_never_a_panic() {
        for c in [
            Compression::Uncompressed,
            Compression::ZIP16,
            Compression::PIZ,
        ] {
            let whole = file(c, true);
            for end in 0..whole.len() {
                assert!(decode(&whole[..end], 1000).is_err(), "cut at {end}");
            }
            for i in 0..whole.len() {
                for v in [0, 1, 127, 128, 255] {
                    let mut f = whole.clone();
                    f[i] = v;
                    let _ = decode(&f, 1000);
                }
            }
        }
    }
}
