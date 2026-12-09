// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pictures of floats for `image.decode_float` (spec 14.29): Radiance and
//! OpenEXR files, for HDR skies and light maps, read into linear 32-bit
//! floats, and kept by number until `std.image` has read them.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::{hdr, openexr, too_big};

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

/// The picture in a Radiance or OpenEXR file's bytes, told apart by their
/// first bytes, as linear floats, its pixels at most `most` bytes, sixteen
/// a pixel: a larger one is refused from its header.
pub fn decode_float_within(bytes: &[u8], most: u64) -> Result<FloatImage, String> {
    if hdr::is_hdr(bytes) {
        hdr::decode(bytes, most)
    } else if openexr::is_exr(bytes) {
        openexr::decode(bytes, most)
    } else {
        Err("this is not a Radiance or OpenEXR file".into())
    }
}

/// Why a picture of floats `width` × `height` can't be read within `most`
/// bytes, if it can't: a side outside 1 to 65,535, or more than `most`
/// bytes of pixels, sixteen a pixel.
pub(crate) fn float_too_big(width: u32, height: u32, most: u64) -> Result<(), String> {
    too_big(width, height, u64::MAX)?;
    let need = u64::from(width) * u64::from(height) * PIXEL;
    match need > most {
        true => Err(format!(
            "the picture would be {width} × {height} pixels, {need} bytes, more than {most}"
        )),
        false => Ok(()),
    }
}

/// Floats kept by number, and the last number given.
type Kept = (HashMap<i64, Vec<f32>>, i64);

fn kept() -> MutexGuard<'static, Kept> {
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    KEPT.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Decodes `bytes` as `decode_float_within` does and keeps the floats:
/// their number, then the picture's width and height. `std.image` makes
/// sure `most` is at least 0.
pub fn decode_float_kept(bytes: &[u8], most: i64) -> Result<[i64; 3], String> {
    let most = u64::try_from(most).map_err(|_| format!("`most` is {most}: it can't be below 0"))?;
    let img = decode_float_within(bytes, most)?;
    let mut k = kept();
    k.1 += 1;
    let n = k.1;
    k.0.insert(n, img.rgba);
    Ok([n, i64::from(img.width), i64::from(img.height)])
}

/// Kept floats `n`, taking them; none once they are gone.
pub fn take_float_pixels(n: i64) -> Vec<f32> {
    kept().0.remove(&n).unwrap_or_default()
}
