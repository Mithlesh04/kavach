// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.image` in native code (spec 14.29, decisions 0117 and 0192), from
//! `kavach_runtime_image`, as the interpreter does. An entry of its own,
//! so only a program with images links the decoders (decision 0024).

use crate::heap::{alloc_slots, release};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_image as image;

/// Leaves `why` as an `ImageError.BadImage` for `kv_take_error`.
fn fail(why: &str) -> i64 {
    if let Some(ty) = crate::shapes::find_union("ImageError", "BadImage") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(ty, "BadImage", &[text as u64]));
    }
    0
}

// `a` is the file's bytes (owned) for `ImageDecode`, `ImageFrames`,
// `ImageDecodeFloat`, `ImageDecode16` and `ImageHeaderSize`, with `b` its `most` and, for
// `ImageDecode`, `c` its `max_side`; a picture's number; or the width for
// `ImagePng`, with `b` the height and `c` the pixels (owned).
crate::rt_data::entry!(kv_rt_image, |op, a, b, c, code, line| {
    match op {
        RtOp::ImageDecode => {
            let made = crate::rt_bytes::with_bytes(a, |bytes| image::decode_kept(bytes, b, c));
            release(a);
            made.unwrap_or_else(|why| fail(&why))
        }
        RtOp::ImageFrames => {
            let made = crate::rt_bytes::with_bytes(a, |bytes| image::frames_kept(bytes, b));
            release(a);
            match made {
                Ok(kept) => {
                    let slots = kept.into_iter().map(|v| v as u64).collect();
                    alloc_slots(type_of(code), 0, slots)
                }
                Err(why) => fail(&why),
            }
        }
        RtOp::ImageSize => {
            let (w, h) = image::size(a);
            alloc_slots(type_of(code), 0, vec![w as u64, h as u64])
        }
        RtOp::ImagePixels => crate::rt_bytes::new_bytes(image::take_pixels(a), type_of(code)),
        RtOp::ImageDecodeFloat => {
            let made = crate::rt_bytes::with_bytes(a, |bytes| image::decode_float_kept(bytes, b));
            release(a);
            match made {
                Ok(kept) => alloc_slots(type_of(code), 0, kept.map(|v| v as u64).to_vec()),
                Err(why) => fail(&why),
            }
        }
        RtOp::ImageDecode16 => {
            let made = crate::rt_bytes::with_bytes(a, |bytes| image::decode16_kept(bytes, b));
            release(a);
            made.unwrap_or_else(|why| fail(&why))
        }
        RtOp::ImageHeaderSize => {
            let made = crate::rt_bytes::with_bytes(a, image::size_of);
            release(a);
            match made {
                Ok((w, h)) => alloc_slots(type_of(code), 0, vec![u64::from(w), u64::from(h)]),
                Err(why) => fail(&why),
            }
        }
        RtOp::ImageFloatPixels => {
            // A `Float32` item is its bits in a slot of its own.
            let floats = image::take_float_pixels(a).into_iter();
            alloc_slots(
                type_of(code),
                0,
                floats.map(|f| u64::from(f.to_bits())).collect(),
            )
        }
        _ => {
            let fit = |v: i64| u32::try_from(v).unwrap_or(0);
            let made = crate::rt_bytes::with_bytes(c, |px| image::png(fit(a), fit(b), px));
            release(c);
            match made {
                Ok(file) => crate::rt_bytes::new_bytes(file, type_of(code)),
                Err(why) => crate::rt::panic_with(&why, line),
            }
        }
    }
});
