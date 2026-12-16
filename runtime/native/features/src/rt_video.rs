// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.video` in native code (spec 14.38, decision 0214), from
//! `kavach_runtime_video`, as the interpreter does: encoders and
//! decoders by number, and each decoded picture made a texture.
//! An entry of its own, so only a program with video links the system's
//! encoders (decision 0024).

use crate::heap::{alloc_slots, release, slots};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_video as video;

/// Leaves `why` as a `VideoError.Unavailable` for `kv_take_error`.
fn fail(why: &str) -> i64 {
    fail_as("Unavailable", why)
}

/// Leaves `why` as `VideoError`'s `variant` for `kv_take_error`. The
/// union is found by its first variant.
fn fail_as(variant: &str, why: &str) -> i64 {
    if let Some(ty) = crate::shapes::find_union("VideoError", "Unavailable") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(ty, variant, &[text as u64]));
    }
    0
}

/// `made`, the `at` and key of each packet ready, as a list of the list
/// type `code`, or the error.
fn packets(made: Result<Vec<i64>, String>, code: i64) -> i64 {
    numbers(made.map_err(video::Fault::Unavailable), code)
}

/// `made`, the numbers of each packet or picture ready, as a list of the
/// list type `code`, or the error.
fn numbers(made: Result<Vec<i64>, video::Fault>, code: i64) -> i64 {
    match made {
        Ok(info) => alloc_slots(
            type_of(code),
            0,
            info.into_iter().map(|v| v as u64).collect(),
        ),
        Err(fault) => {
            let (variant, why) = fault.parts();
            fail_as(variant, &why)
        }
    }
}

// `a` is an encoder's or decoder's number, or the codec or rate it is
// made with; `b` and `c` as `media.ops` says for each op.
crate::rt_data::entry!(kv_rt_video, |op, a, b, c, code, _line| {
    match op {
        RtOp::VideoEncoder => {
            let size: Vec<u32> = (slots(b).iter())
                .map(|s| u32::try_from(*s as i64).unwrap_or(0))
                .collect();
            release(b);
            let part = |k: usize| size.get(k).copied().unwrap_or(0);
            let codec = if a == 1 {
                video::Codec::Av1
            } else {
                video::Codec::H264
            };
            video::encoder(codec, part(0), part(1), part(2)).unwrap_or_else(|why| fail(&why))
        }
        RtOp::VideoAacEncoder => {
            let fit = |v: i64| u32::try_from(v).unwrap_or(0);
            video::aac_encoder(fit(a), fit(b)).unwrap_or_else(|why| fail(&why))
        }
        RtOp::VideoEncode => {
            let made = crate::rt_bytes::with_bytes(b, |px| video::encode(a, px));
            release(b);
            packets(made, code)
        }
        RtOp::VideoAacEncode => packets(
            video::aac_encode(a, &kavach_runtime_audio::samples(b)),
            code,
        ),
        RtOp::VideoFinish => packets(video::finish(a), code),
        RtOp::VideoTake => crate::rt_bytes::new_bytes(video::take(a), type_of(code)),
        RtOp::VideoFinished => i64::from(video::finished(a)),
        RtOp::VideoDrop => {
            video::drop_encoder(a);
            0
        }
        RtOp::VideoDecoder => {
            let codec = if a == 1 {
                video::Codec::Av1
            } else {
                video::Codec::H264
            };
            video::decoder(codec).unwrap_or_else(|fault| {
                let (variant, why) = fault.parts();
                fail_as(variant, &why)
            })
        }
        // `b` the packet's bytes, `c` its `at` and key (both owned).
        RtOp::VideoDecode => {
            let place = slots(c).to_vec();
            release(c);
            let at = place.first().map_or(0, |v| *v as i64);
            let key = place.get(1).is_some_and(|v| *v == 1);
            let made = crate::rt_bytes::with_bytes(b, |data| video::decode(a, data, at, key));
            release(b);
            numbers(made, code)
        }
        RtOp::VideoDecodeFinish => numbers(video::finish_decoding(a), code),
        RtOp::VideoPicture => match video::picture(a) {
            Some((w, h, px)) => kavach_runtime_gpu::texture::texture_of(
                (w, h, 1),
                &px,
                4,
                Default::default(),
                false,
            )
            .unwrap_or_else(|why| fail(&why)),
            None => fail("no picture waits"),
        },
        RtOp::VideoDropDecoder => {
            video::drop_decoder(a);
            0
        }
        _ => 0,
    }
});
