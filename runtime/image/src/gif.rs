// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! GIF files (spec 14.29, decision 0192), through the `gif` crate: each
//! frame drawn over the ones before it as the file says, so every frame
//! is the whole picture.

use crate::{Frame, Image, too_big};

/// A part of the picture: left, top, width and height, in pixels.
type Part = (usize, usize, usize, usize);

/// The frames of GIF file `bytes`, all of them or only the first, their
/// pixels together at most `most` bytes; never none.
pub(crate) fn frames(bytes: &[u8], most: u64, all: bool) -> Result<Vec<Frame>, String> {
    let bad = |e: ::gif::DecodingError| format!("this GIF file can't be read: {e}");
    let mut options = ::gif::DecodeOptions::new();
    options.set_color_output(::gif::ColorOutput::RGBA);
    // One frame's pixels, which may stand out past the picture's edges,
    // at most `most` bytes too.
    if let Some(limit) = std::num::NonZeroU64::new(most) {
        options.set_memory_limit(::gif::MemoryLimit::Bytes(limit));
    }
    let mut decoder = options.read_info(bytes).map_err(bad)?;
    let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    too_big(width, height, most)?;
    let size = u64::from(width) * u64::from(height) * 4;
    let w = width as usize;
    let mut canvas = vec![0; size as usize];
    // What the frame before asked for once shown: the picture from before
    // it put back, or its part cleared to transparent.
    let mut put_back: Option<Vec<u8>> = None;
    let mut clear: Option<Part> = None;
    let mut out = Vec::new();
    while let Some(frame) = decoder.read_next_frame().map_err(bad)? {
        if let Some(before) = put_back.take() {
            canvas = before;
        }
        if let Some(part) = clear.take() {
            fill(&mut canvas, w, part, None);
        }
        let part = (
            usize::from(frame.left),
            usize::from(frame.top),
            usize::from(frame.width),
            usize::from(frame.height),
        );
        match frame.dispose {
            ::gif::DisposalMethod::Previous => put_back = Some(canvas.clone()),
            ::gif::DisposalMethod::Background => clear = Some(part),
            _ => {}
        }
        fill(&mut canvas, w, part, Some(&frame.buffer[..]));
        if (out.len() as u64 + 1) * size > most {
            return Err(format!(
                "the frames of {width} × {height} pixels would take more than {most} bytes"
            ));
        }
        out.push(Frame {
            image: Image {
                width,
                height,
                rgba: canvas.clone(),
            },
            duration_ms: u32::from(frame.delay) * 10,
        });
        if !all {
            break;
        }
    }
    match out.is_empty() {
        true => Err("this GIF file has no picture".into()),
        false => Ok(out),
    }
}

/// Draws `pixels` (four bytes each, `part`'s width a row) into `part` of
/// `canvas`, `w` pixels wide, leaving what is under a transparent pixel;
/// or, with no pixels, clears `part` to transparent. What stands out past
/// the canvas is left out.
fn fill(canvas: &mut [u8], w: usize, part: Part, pixels: Option<&[u8]>) {
    let (left, top, pw, ph) = part;
    let h = canvas.len() / 4 / w.max(1);
    for y in top..(top + ph).min(h) {
        for x in left..(left + pw).min(w) {
            let at = (y * w + x) * 4;
            let new = match pixels {
                None => [0; 4],
                Some(px) => {
                    let from = ((y - top) * pw + x - left) * 4;
                    match px.get(from..from + 4) {
                        Some(&[r, g, b, a]) if a > 0 => [r, g, b, a],
                        _ => continue,
                    }
                }
            };
            canvas[at..at + 4].copy_from_slice(&new);
        }
    }
}
