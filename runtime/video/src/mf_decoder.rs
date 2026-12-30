// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Media Foundation's decoder transforms on Windows (decision 0214):
//! H.264 or AV1 packets into NV12 pictures, read out of the decoder's
//! memory, copied. The synchronous decoders are asked for, with no GPU
//! device handed to them, so Microsoft's decode on the CPU: handed one,
//! its H.264 decoder used the video hardware but was slower here, each
//! picture copied back from the GPU (decision 0214). Every call into
//! Media Foundation is `unsafe`, so all of the decoder's are here, each
//! with a `SAFETY:` comment (AGENTS.md section 8).

#![allow(unsafe_code)]

use super::Codec;
use super::bits::Reader;
use super::convert;
use super::decoding::{Fault, Picture};
use super::formats::Format;
use super::h264_sets::read_sps;
use super::media_foundation::{candidates, grow, media_type, sample_of, start, why};
use super::packets;
use std::mem::ManuallyDrop;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{HRESULT, Interface};

/// One decoder transform, streaming.
pub(crate) struct Decoder {
    activate: IMFActivate,
    mft: IMFTransform,
    codec: Codec,
    /// The pictures' size in the decoder's memory, and their rows' bytes
    /// apart when the output type says.
    frame: (usize, usize),
    pitch: Option<usize>,
    /// The part shown: x, y, width, height.
    shown: [usize; 4],
    /// Whether each picture is given at once (`match_order`).
    at_once: bool,
}

// SAFETY: Media Foundation's transforms are free-threaded objects, made
// in the multithreaded apartment (`start`). The store's lock lets one
// thread at a time use a decoder.
unsafe impl Send for Decoder {}

/// Errors that mean the decoder stopped working, not that the packet
/// was bad: the GPU removed, reset or hung, or the decoder shut down.
const LOST: [HRESULT; 4] = [
    HRESULT(0x887A_0005_u32 as i32),
    HRESULT(0x887A_0006_u32 as i32),
    HRESULT(0x887A_0007_u32 as i32),
    MF_E_SHUTDOWN,
];

/// Why a call failed, as a `Fault`.
fn fault(what: &str) -> impl Fn(windows::core::Error) -> Fault + '_ {
    move |e| {
        let text = format!("{what}: {}", e.message());
        match LOST.contains(&e.code()) {
            true => Fault::Unavailable(text),
            false => Fault::Bad(text),
        }
    }
}

/// A format with no values: `sub` of video.
fn video(sub: windows::core::GUID) -> Format {
    Format {
        major: MFMediaType_Video,
        sub,
        values: Vec::new(),
    }
}

impl Decoder {
    /// The first decoder transform that takes `codec` and gives NV12.
    pub(crate) fn open(codec: Codec) -> Result<Self, String> {
        Self::open_as(codec, false)
    }

    /// `open`, with each picture given at once (`match_order`).
    fn open_as(codec: Codec, at_once: bool) -> Result<Self, String> {
        start()?;
        let input = video(match codec {
            Codec::Av1 => MFVideoFormat_AV1,
            _ => MFVideoFormat_H264,
        });
        let output = video(MFVideoFormat_NV12);
        let t = media_type(&input)?;
        let mut last = String::from("the system has no decoder for it");
        for activate in candidates(MFT_CATEGORY_VIDEO_DECODER, &input, &output, false) {
            match Self::ready(activate, &t, codec, at_once) {
                Ok(made) => return Ok(made),
                Err(why) => last = why,
            }
        }
        Err(last)
    }

    fn ready(
        activate: IMFActivate,
        input: &IMFMediaType,
        codec: Codec,
        at_once: bool,
    ) -> Result<Self, String> {
        // SAFETY: ActivateObject makes the transform the activation object
        // describes.
        let mft: IMFTransform =
            unsafe { activate.ActivateObject() }.map_err(why("the decoder didn't start"))?;
        let mut made = Decoder {
            activate,
            mft,
            codec,
            frame: (0, 0),
            pitch: None,
            shown: [0; 4],
            at_once,
        };
        // The mode is taken whole only before the input type: set after
        // it, the decoder still held 4 pictures.
        if at_once && let Ok(api) = made.mft.cast::<ICodecAPI>() {
            let on = VARIANT::from(1u32);
            // SAFETY: the key and the value live through the call. A
            // decoder that doesn't take it keeps its own setting.
            let _ = unsafe { api.SetValue(&CODECAPI_AVLowLatencyMode, &on) };
        }
        // SAFETY: the type lives through the call, which copies it.
        unsafe { made.mft.SetInputType(0, input, 0) }
            .map_err(why("the decoder refused the format"))?;
        // Some decoders (AV1's) take an output type only once they have
        // read the stream's first packet: theirs is set then.
        let _ = made.choose_output();
        // SAFETY: messages with no data.
        unsafe {
            let m = &made.mft;
            m.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                .and_then(|()| m.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0))
                .map_err(why("the decoder didn't start"))?;
        }
        Ok(made)
    }

    /// Sets the first NV12 output type the decoder offers, and keeps the
    /// size it says.
    fn choose_output(&mut self) -> Result<(), String> {
        for k in 0.. {
            // SAFETY: the decoder's own offers, read and set back on it.
            let set = unsafe {
                let Ok(t) = self.mft.GetOutputAvailableType(0, k) else {
                    break;
                };
                if t.GetGUID(&MF_MT_SUBTYPE).ok() != Some(MFVideoFormat_NV12) {
                    continue;
                }
                self.mft.SetOutputType(0, &t, 0).map(|()| t)
            };
            let t = set.map_err(why("the decoder's pictures"))?;
            self.read_size(&t);
            return Ok(());
        }
        Err("the decoder gives no 8-bit pictures (NV12)".into())
    }

    /// Keeps the size, rows and shown part output type `t` says.
    fn read_size(&mut self, t: &IMFMediaType) {
        // SAFETY: numbers and a blob read from the type, the blob into a
        // buffer of the size an `MFVideoArea` has.
        let (size, stride, area) = unsafe {
            let mut area = [0u8; 16];
            let read = t.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area, None);
            (
                t.GetUINT64(&MF_MT_FRAME_SIZE).unwrap_or(0),
                t.GetUINT32(&MF_MT_DEFAULT_STRIDE).ok(),
                read.ok().map(|()| area),
            )
        };
        let (w, h) = ((size >> 32) as usize, (size & 0xffff_ffff) as usize);
        self.frame = (w, h);
        self.pitch = stride.map(|s| (s as i32).unsigned_abs() as usize);
        // An `MFVideoArea`: x and y as a fraction and a whole number of
        // 16 bits each, then the width and height, 32 bits each.
        self.shown = match area {
            Some(a) => {
                let half = |at: usize| i16::from_le_bytes([a[at], a[at + 1]]).max(0) as usize;
                let word = |at: usize| u32::from_le_bytes([a[at], a[at + 1], a[at + 2], a[at + 3]]);
                [half(2), half(6), word(8) as usize, word(12) as usize]
            }
            None => [0, 0, w, h],
        };
    }

    /// Makes the transform again when H.264 packet `data` starts a stream
    /// that says it reorders no picture, or one that may after one that
    /// doesn't: the pictures it still held. In the other mode Microsoft's
    /// decoder holds about 18 pictures of any stream. What the low-latency
    /// mode does with a stream that reorders, Microsoft doesn't say, so
    /// such a stream doesn't get it.
    fn match_order(&mut self, data: &[u8]) -> Result<Vec<Picture>, Fault> {
        let units = packets::units(data);
        let Some(unit) = units.iter().find(|u| u[0] & 0x1f == 7) else {
            return Ok(Vec::new());
        };
        let read = read_sps(&mut Reader::new(&unit[1..]));
        let at_once = read.is_ok_and(|(_, sps)| sps.in_order());
        if at_once == self.at_once {
            return Ok(Vec::new());
        }
        let held = self.drain()?;
        *self = Self::open_as(Codec::H264, at_once).map_err(Fault::Unavailable)?;
        Ok(held)
    }

    /// Hands the decoder `data` at `time`: the pictures that are ready.
    pub(crate) fn push(&mut self, data: &[u8], time: i64) -> Result<Vec<Picture>, Fault> {
        let sample = sample_of(data, time, 0).map_err(Fault::Unavailable)?;
        let mut outs = match self.codec {
            Codec::H264 => self.match_order(data)?,
            _ => Vec::new(),
        };
        // SAFETY: the sample is a whole one of our own, alive through the
        // call; the transform keeps its own reference.
        let take = |m: &IMFTransform| unsafe { m.ProcessInput(0, &sample, 0) };
        if let Err(e) = take(&self.mft) {
            if e.code() != MF_E_NOTACCEPTING {
                return Err(fault("the decoder refused the packet")(e));
            }
            while self.output(&mut outs)? {}
            take(&self.mft).map_err(fault("the decoder refused the packet"))?;
        }
        while self.output(&mut outs)? {}
        Ok(outs)
    }

    /// The pictures the decoder still holds; then it takes packets again.
    pub(crate) fn drain(&mut self) -> Result<Vec<Picture>, Fault> {
        let mut outs = Vec::new();
        // SAFETY: messages with no data.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            self.mft
                .ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)
                .map_err(fault("the decoder didn't finish"))?;
        }
        while self.output(&mut outs)? {}
        // SAFETY: a message with no data.
        unsafe {
            self.mft
                .ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
        }
        .map_err(fault("the decoder didn't start again"))?;
        Ok(outs)
    }

    /// Takes one picture the decoder has: false when it needs input.
    fn output(&mut self, outs: &mut Vec<Picture>) -> Result<bool, Fault> {
        // SAFETY: reading the output stream's needs.
        let info = match unsafe { self.mft.GetOutputStreamInfo(0) } {
            Ok(info) => info,
            // No output type yet: set one once the decoder offers it.
            Err(e) if e.code() == MF_E_TRANSFORM_TYPE_NOT_SET => {
                return Ok(self.choose_output().is_ok());
            }
            Err(e) => return Err(fault("the decoder's output")(e)),
        };
        let gives =
            (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32;
        let given = match info.dwFlags & gives {
            0 => Some(
                sample_of(&[], 0, 0)
                    .and_then(|s| grow(&s, info.cbSize.max(1 << 16)))
                    .map_err(Fault::Unavailable)?,
            ),
            _ => None,
        };
        let mut buffers = [MFT_OUTPUT_DATA_BUFFER {
            dwStreamID: 0,
            pSample: ManuallyDrop::new(given),
            dwStatus: 0,
            pEvents: ManuallyDrop::new(None),
        }];
        let mut status = 0;
        // SAFETY: one buffer for the one output stream; the transform
        // fills in or replaces its sample and may add events, whose
        // references are taken back just after.
        let done = unsafe { self.mft.ProcessOutput(0, &mut buffers, &mut status) };
        let [buffer] = buffers;
        let sample = ManuallyDrop::into_inner(buffer.pSample);
        drop(ManuallyDrop::into_inner(buffer.pEvents));
        match done {
            Ok(()) => {
                if let Some(s) = sample {
                    outs.push(self.read(&s)?);
                }
                Ok(true)
            }
            Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => Ok(false),
            Err(e)
                if e.code() == MF_E_TRANSFORM_STREAM_CHANGE
                    || e.code() == MF_E_TRANSFORM_TYPE_NOT_SET =>
            {
                self.choose_output().map_err(Fault::Bad)?;
                Ok(true)
            }
            Err(e) => Err(fault("the decoder failed")(e)),
        }
    }

    /// The picture in `sample`: its shown part, copied out.
    fn read(&self, sample: &IMFSample) -> Result<Picture, Fault> {
        let (w, h) = self.frame;
        // SAFETY: the sample's time read; its first buffer locked while
        // the `len` bytes the lock gives are copied out, then unlocked.
        let (time, frame) = unsafe {
            let time = sample.GetSampleTime().unwrap_or(0);
            let buffer = sample
                .GetBufferByIndex(0)
                .map_err(fault("the decoder's picture"))?;
            let frame = match buffer.cast::<IMF2DBuffer2>() {
                Ok(two) => {
                    let (mut row0, mut pitch, mut begin, mut len) =
                        (std::ptr::null_mut(), 0, std::ptr::null_mut(), 0);
                    two.Lock2DSize(
                        MF2DBuffer_LockFlags_Read,
                        &mut row0,
                        &mut pitch,
                        &mut begin,
                        &mut len,
                    )
                    .map_err(fault("the decoder's picture"))?;
                    let skip = (row0 as usize).wrapping_sub(begin as usize);
                    let bytes = match pitch > 0 && !row0.is_null() && skip < len as usize {
                        true => std::slice::from_raw_parts(row0, len as usize - skip),
                        false => &[][..],
                    };
                    let got = convert::crop(bytes, pitch as usize, h, self.shown);
                    let _ = two.Unlock2D();
                    got
                }
                Err(_) => {
                    let one = sample
                        .ConvertToContiguousBuffer()
                        .map_err(fault("the decoder's picture"))?;
                    let (mut at, mut len) = (std::ptr::null_mut(), 0u32);
                    one.Lock(&mut at, None, Some(&mut len))
                        .map_err(fault("the decoder's picture"))?;
                    let bytes = match at.is_null() {
                        true => &[][..],
                        false => std::slice::from_raw_parts(at, len as usize),
                    };
                    let got = convert::crop(bytes, self.pitch.unwrap_or(w), h, self.shown);
                    let _ = one.Unlock();
                    got
                }
            };
            (time, frame)
        };
        let nv12 = frame.ok_or_else(|| Fault::Bad("the decoder's picture is cut short".into()))?;
        Ok(Picture {
            nv12,
            width: self.shown[2],
            height: self.shown[3],
            time,
        })
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: the steps Media Foundation asks for once a transform is
        // done with: end streaming, then shut its activation object down.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
            let _ = self.activate.ShutdownObject();
        }
    }
}
