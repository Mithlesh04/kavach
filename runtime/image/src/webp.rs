// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! WebP files (spec 14.29, decision 0192), still or animated, lossy or
//! lossless, through `image-webp`, which draws each frame over the ones
//! before it.

use crate::{Frame, Image, too_big};
use image_webp::{DecodingError, WebPDecoder};

/// The frames of WebP file `bytes`, all of them or only the first, their
/// pixels together at most `most` bytes; never none. A still file is one
/// frame of 0 ms.
pub(crate) fn frames(bytes: &[u8], most: u64, all: bool) -> Result<Vec<Frame>, String> {
    let bad = |e: DecodingError| format!("this WebP file can't be read: {e}");
    // The decoder reads a file cut between two frames as one with fewer;
    // the file's size, after its first 8 bytes, says it is cut.
    let said = bytes
        .get(4..8)
        .map_or(0, |n| u32::from_le_bytes([n[0], n[1], n[2], n[3]]));
    if (bytes.len() as u64) < u64::from(said) + 8 {
        return Err(format!(
            "this WebP file is cut short: it says it has {} bytes, but has {}",
            u64::from(said) + 8,
            bytes.len()
        ));
    }
    let mut decoder = WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(bad)?;
    let (width, height) = decoder.dimensions();
    too_big(width, height, most)?;
    inner_sizes_fit(bytes, width, height)?;
    let animated = all && decoder.is_animated();
    // The file says how many frames it has: too many are refused before
    // any is decoded.
    let count = if animated { decoder.num_frames() } else { 1 };
    let size = u64::from(width) * u64::from(height) * 4;
    if u64::from(count).saturating_mul(size) > most {
        return Err(format!(
            "{count} frames of {width} × {height} pixels would take more than {most} bytes"
        ));
    }
    let len = decoder
        .output_buffer_size()
        .ok_or("this WebP file is too big")?;
    let mut buf = vec![0; len];
    let alpha = decoder.has_alpha();
    let image = |buf: &[u8]| Image {
        width,
        height,
        rgba: match alpha {
            true => buf.to_vec(),
            false => (buf.as_chunks::<3>().0.iter())
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
        },
    };
    if !animated {
        decoder.read_image(&mut buf).map_err(bad)?;
        return Ok(vec![Frame {
            image: image(&buf),
            duration_ms: 0,
        }]);
    }
    let mut out = Vec::new();
    for _ in 0..count {
        let duration_ms = decoder.read_frame(&mut buf).map_err(bad)?;
        out.push(Frame {
            image: image(&buf),
            duration_ms,
        });
    }
    Ok(out)
}

/// Each picture inside a WebP file claims its own size, which the decoder
/// makes room for before it compares it with the file's: one larger than
/// the file's `width` × `height` is refused first, so a small file can't
/// make a huge one. A chunk too short to say is left to the decoder.
fn inner_sizes_fit(bytes: &[u8], width: u32, height: u32) -> Result<(), String> {
    // The chunks after the 12-byte RIFF header, and those inside each
    // animation frame, after its own 16 bytes.
    let mut lists = vec![bytes.get(12..).unwrap_or_default()];
    while let Some(mut rest) = lists.pop() {
        while let [a, b, c, d, n0, n1, n2, n3, after @ ..] = rest {
            let n = u32::from_le_bytes([*n0, *n1, *n2, *n3]) as usize;
            let data = after.get(..n).unwrap_or(after);
            let claim = match (&[*a, *b, *c, *d], data) {
                (b"ANMF", _) => {
                    lists.push(data.get(16..).unwrap_or_default());
                    None
                }
                // A lossy picture: 14 bits each, after a 3-byte frame tag
                // and a 3-byte start code.
                (b"VP8 ", [_, _, _, _, _, _, w0, w1, h0, h1, ..]) => Some((
                    u32::from(u16::from_le_bytes([*w0, *w1]) & 0x3FFF),
                    u32::from(u16::from_le_bytes([*h0, *h1]) & 0x3FFF),
                )),
                // A lossless one: 14 bits each, less one, after a 1-byte
                // signature.
                (b"VP8L", [_, s0, s1, s2, s3, ..]) => {
                    let bits = u32::from_le_bytes([*s0, *s1, *s2, *s3]);
                    Some(((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1))
                }
                _ => None,
            };
            if let Some((w, h)) = claim
                && (w > width || h > height)
            {
                return Err(format!(
                    "a picture inside this WebP file claims {w} × {h} pixels, more than the file's {width} × {height}"
                ));
            }
            rest = after.get(n.saturating_add(n % 2)..).unwrap_or_default();
        }
    }
    Ok(())
}
