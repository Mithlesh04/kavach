// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.audio` in native code (spec 14.27, decision 0114), from
//! `kavach_runtime_audio`, as the interpreter does: sounds and voices by
//! number. An entry of its own, so only a program with sound links
//! `cpal` (decision 0024), or on Linux the code that loads ALSA on first
//! use (decision 0151).

use crate::heap::{alloc_slots, new_str, release, shape, str_of};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use crate::shapes::items_of;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_audio as audio;

/// Leaves `why` as an `AudioError` of `variant` for `kv_take_error`.
fn fail(variant: &str, why: &str) -> i64 {
    // The union is found by its first variant.
    if let Some(ty) = crate::shapes::find_union("AudioError", "Unavailable") {
        let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
        set_error(crate::rt_json::new_variant(ty, variant, &[text as u64]));
    }
    0
}

/// Text `p` (owned).
fn text(p: i64) -> String {
    let t = str_of(p);
    release(p);
    t
}

/// The devices, a name then its channels for each, as a list of the
/// list type `code`.
fn devices(inputs: bool, code: i64) -> i64 {
    let item = match shape(type_of(code)) {
        Shape::List(t) => *t,
        _ => Type::I64,
    };
    let texts = (audio::devices(inputs).into_iter())
        .flat_map(|d| [d.name, d.channels.to_string()])
        .map(|t| new_str(t, item) as u64)
        .collect();
    alloc_slots(type_of(code), 0, texts)
}

/// The floats in list `p` (owned) of `Float`s.
fn floats(p: i64) -> Vec<f64> {
    let all = items_of(p).iter().map(|s| f64::from_bits(*s)).collect();
    release(p);
    all
}

// `a` is a sound's or a voice's number, or what a sound is made from;
// `b` and `c` as `media.ops` says for each op.
crate::rt_data::entry!(kv_rt_audio, |op, a, b, c, code, _line| {
    match op {
        RtOp::AudioSound => {
            let samples = items_of(a)
                .iter()
                .map(|s| f32::from_bits(*s as u32))
                .collect();
            release(a);
            let fit = |v: i64, top: i64| v.clamp(1, top) as u32;
            audio::sound(samples, fit(b, 384_000), fit(c, 8) as u16)
        }
        RtOp::AudioDecode => {
            let made = crate::rt_bytes::with_bytes(a, audio::decode);
            release(a);
            made.unwrap_or_else(|why| fail("BadSound", &why))
        }
        RtOp::AudioInfo => {
            let (rate, channels, frames) = audio::info(a);
            alloc_slots(
                type_of(code),
                0,
                vec![rate as u64, channels as u64, frames as u64],
            )
        }
        RtOp::AudioSamples => {
            // A `Float32` item is its bits in a slot of its own.
            let all = audio::samples(a).into_iter();
            alloc_slots(
                type_of(code),
                0,
                all.map(|f| u64::from(f.to_bits())).collect(),
            )
        }
        RtOp::AudioDropSound => {
            audio::drop_sound(a);
            0
        }
        RtOp::AudioPlay => {
            let settings = floats(b);
            let part = |k: usize| settings.get(k).copied().unwrap_or(0.0);
            audio::play(a, part(0), part(1), c != 0, part(2) as i64)
                .unwrap_or_else(|why| fail("Unavailable", &why))
        }
        RtOp::AudioVoice => {
            let settings = floats(a);
            let part = |k: usize| settings.get(k).copied().unwrap_or(0.0);
            audio::voice(part(0), part(1)).unwrap_or_else(|why| fail("Unavailable", &why))
        }
        RtOp::AudioVoiceRoom => audio::voice_room(a),
        RtOp::AudioVoiceFeed => {
            let samples: Vec<f32> = items_of(b)
                .iter()
                .map(|s| f32::from_bits(*s as u32))
                .collect();
            release(b);
            audio::voice_feed(a, &samples);
            0
        }
        RtOp::AudioStream => {
            let path = crate::shapes::str_of(a);
            release(a);
            let settings = floats(b);
            let part = |k: usize| settings.get(k).copied().unwrap_or(0.0);
            if !crate::rt_scopes::allowed(&path) {
                return fail(
                    "BadSound",
                    &format!("{path} is outside the folders this code may read"),
                );
            }
            match audio::stream(&path, part(0), part(1), c != 0) {
                Ok(v) => v,
                Err(Ok(why)) => fail("BadSound", &why),
                Err(Err(why)) => fail("Unavailable", &why),
            }
        }
        RtOp::AudioStop => {
            audio::stop(a);
            0
        }
        RtOp::AudioSet => {
            let values = floats(b);
            let part = |k: usize| values.get(k).copied().unwrap_or(0.0);
            match c {
                0 => audio::set_volume(a, part(0)),
                1 => audio::set_pan(a, part(0)),
                2 => audio::seek(a, part(0)),
                _ => audio::ramp(a, part(0), part(1)),
            }
            0
        }
        RtOp::AudioPosition => audio::position_ms(a),
        RtOp::AudioNow => audio::now(),
        RtOp::AudioListen => {
            audio::listen(&text(a)).unwrap_or_else(|why| fail("Unavailable", &why))
        }
        RtOp::AudioOutputs => devices(false, code),
        RtOp::AudioInputs => devices(true, code),
        RtOp::AudioUseOutput => match audio::use_output(&text(a)) {
            Ok(()) => 0,
            Err(why) => fail("Unavailable", &why),
        },
        RtOp::AudioOpusEncoder => {
            let fit = |v: i64, top: i64| v.clamp(1, top) as u32;
            audio::opus_encoder(fit(a, 48_000), fit(b, 2) as u16)
        }
        RtOp::AudioOpusEncode => {
            let samples: Vec<f32> = items_of(b)
                .iter()
                .map(|s| f32::from_bits(*s as u32))
                .collect();
            release(b);
            crate::rt_bytes::new_bytes(audio::opus_encode(a, &samples), type_of(code))
        }
        RtOp::AudioOpusDecoder => audio::opus_decoder(),
        RtOp::AudioOpusDecode => {
            let made = crate::rt_bytes::with_bytes(b, |p| audio::opus_decode(a, p));
            release(b);
            made.unwrap_or_else(|why| fail("BadSound", &why))
        }
        RtOp::AudioOpusDrop => {
            audio::drop_opus(a);
            0
        }
        RtOp::AudioAacDecoder => {
            let made = crate::rt_bytes::with_bytes(a, audio::aac_decoder);
            release(a);
            match made {
                Ok(kept) => alloc_slots(type_of(code), 0, kept.map(|v| v as u64).to_vec()),
                Err(why) => fail("BadSound", &why),
            }
        }
        RtOp::AudioAacDecode => {
            let made = crate::rt_bytes::with_bytes(b, |p| audio::aac_decode(a, p));
            release(b);
            made.unwrap_or_else(|why| fail("BadSound", &why))
        }
        RtOp::AudioAacDrop => {
            audio::drop_aac(a);
            0
        }
        RtOp::AudioTake => audio::take(a),
        RtOp::AudioStopListening => {
            audio::stop_listening(a);
            0
        }
        RtOp::AudioDropRecording => {
            audio::drop_recording(a);
            0
        }
        RtOp::AudioRecord => {
            let device = text(b);
            audio::record(f64::from_bits(a as u64), &device)
                .unwrap_or_else(|why| fail("Unavailable", &why))
        }
        _ => i64::from(audio::playing(a)),
    }
});
