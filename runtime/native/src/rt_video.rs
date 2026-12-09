// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.video` in native code (spec 14.38, decision 0214), from
//! `kavach_runtime_video`, as the interpreter does: encoders by number.
//! An entry of its own, so only a program with video links the system's
//! encoders (decision 0024).

use crate::heap::{alloc_slots, release, slots};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape};
use kavach_runtime_video as video;

/// Leaves `why` as a `VideoError.Unavailable` for `kv_take_error`.
fn fail(why: &str) -> i64 {
    if let Some(ty) = crate::shapes::find_union("VideoError", "Unavailable") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(
            ty,
            "Unavailable",
            &[text as u64],
        ));
    }
    0
}

/// `made`, the `at` and key of each packet ready, as a list of the list
/// type `code`, or the error.
fn packets(made: Result<Vec<i64>, String>, code: i64) -> i64 {
    match made {
        Ok(info) => alloc_slots(
            type_of(code),
            0,
            info.into_iter().map(|v| v as u64).collect(),
        ),
        Err(why) => fail(&why),
    }
}

// `a` is an encoder's number, or the codec or rate it is made with; `b`
// and `c` as `media.ops` says for each op.
crate::rt_data::entry!(kv_rt_video, |op, a, b, _c, code, _line| {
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
        _ => 0,
    }
});
