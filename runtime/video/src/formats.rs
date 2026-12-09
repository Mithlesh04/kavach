// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What Media Foundation's encoders are asked for on Windows (spec
//! 14.38, decision 0214): the formats they take and give, as the values
//! of their media types. `media_foundation.rs` makes the types and finds
//! an encoder for them.

use super::Codec;
use windows::Win32::Media::MediaFoundation::*;
use windows::core::GUID;

/// A media type: its major type, its subtype, and the values set on it,
/// each a 32-bit number, or a 64-bit one (`true`) holding two numbers,
/// as sizes and rates are.
pub(crate) struct Format {
    pub major: GUID,
    pub sub: GUID,
    pub values: Vec<(GUID, u64, bool)>,
}

/// What an encoder is asked for: its category, the format it takes, the
/// format it gives, and for video, pictures from one key picture to the
/// next.
pub(crate) struct Wanted {
    pub category: GUID,
    pub input: Format,
    pub output: Format,
    pub gop: Option<u32>,
}

/// Two numbers in one 64-bit value, as Media Foundation keeps sizes and
/// ratios.
fn pair(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}

/// A number set on a media type.
fn number<T: Into<i64>>(key: GUID, value: T) -> (GUID, u64, bool) {
    (key, value.into() as u64, false)
}

/// `codec` from NV12 pictures in BT.709's limited range, `width` ×
/// `height`, `fps` a second, at `bitrate` bits a second, with a key
/// picture every 2 seconds and, for H.264, the High profile.
pub(crate) fn video(codec: Codec, width: u32, height: u32, fps: u32, bitrate: u32) -> Wanted {
    let sub = match codec {
        Codec::Av1 => MFVideoFormat_AV1,
        _ => MFVideoFormat_H264,
    };
    let shared = vec![
        (MF_MT_FRAME_SIZE, pair(width, height), true),
        (MF_MT_FRAME_RATE, pair(fps, 1), true),
        (MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1), true),
        number(MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0),
    ];
    let mut out = shared.clone();
    out.push(number(MF_MT_AVG_BITRATE, bitrate));
    if codec == Codec::H264 {
        out.push(number(MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0));
    }
    let mut input = shared;
    input.extend([
        number(MF_MT_DEFAULT_STRIDE, width),
        number(MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0),
        number(MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0),
        number(MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0),
        number(MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0),
    ]);
    let format = |sub, values| Format {
        major: MFMediaType_Video,
        sub,
        values,
    };
    Wanted {
        category: MFT_CATEGORY_VIDEO_ENCODER,
        input: format(MFVideoFormat_NV12, input),
        output: format(sub, out),
        gop: Some(fps * 2),
    }
}

/// AAC-LC, as raw AAC frames, from 16-bit PCM at `rate` frames a second
/// with `channels`, at `bitrate` bits a second.
pub(crate) fn aac(rate: u32, channels: u32, bitrate: u32) -> Wanted {
    let shared = vec![
        number(MF_MT_AUDIO_BITS_PER_SAMPLE, 16),
        number(MF_MT_AUDIO_SAMPLES_PER_SECOND, rate),
        number(MF_MT_AUDIO_NUM_CHANNELS, channels),
    ];
    let mut out = shared.clone();
    out.extend([
        number(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bitrate / 8),
        number(MF_MT_AAC_PAYLOAD_TYPE, 0),
    ]);
    let mut input = shared;
    input.extend([
        number(MF_MT_AUDIO_BLOCK_ALIGNMENT, channels * 2),
        number(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate * channels * 2),
    ]);
    let format = |sub, values| Format {
        major: MFMediaType_Audio,
        sub,
        values,
    };
    Wanted {
        category: MFT_CATEGORY_AUDIO_ENCODER,
        input: format(MFAudioFormat_PCM, input),
        output: format(MFAudioFormat_AAC, out),
        gop: None,
    }
}
