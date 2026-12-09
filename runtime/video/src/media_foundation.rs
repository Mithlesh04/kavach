// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Media Foundation's encoder transforms on Windows (decision 0214):
//! the GPU maker's hardware ones first (NVENC, AMF, Quick Sync under
//! Media Foundation), then Microsoft's software ones. The hardware's are
//! asynchronous: they ask for each input and say when output is ready,
//! as events. Pictures and sound go in through system memory, copied.
//! Every call into Media Foundation and COM is `unsafe`, so all of them
//! are here, each with a `SAFETY:` comment (AGENTS.md section 8).

#![allow(unsafe_code)]

use super::Codec;
use super::formats::{self, Format, Wanted};
use std::mem::ManuallyDrop;
use std::sync::OnceLock;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{GUID, Interface};

/// A packet as the encoder gave it: its bytes, its time in 100 ns
/// units, and whether it is one a decoder can start from.
pub(crate) struct Out {
    pub data: Vec<u8>,
    pub time: i64,
    pub key: bool,
}

/// One encoder transform, streaming.
pub(crate) struct Encoder {
    activate: IMFActivate,
    mft: IMFTransform,
    /// Its events, when it is asynchronous.
    events: Option<IMFMediaEventGenerator>,
    /// Inputs it asked for and wasn't given yet.
    asked: u32,
    drained: bool,
    /// The stream's parameter sets, as the output type has them.
    pub(crate) header: Vec<u8>,
}

// SAFETY: Media Foundation's transforms are free-threaded objects, made
// here in the multithreaded apartment. The store's lock lets one thread
// at a time use an encoder.
unsafe impl Send for Encoder {}

/// Why a call failed, as text.
pub(crate) fn why(what: &str) -> impl Fn(windows::core::Error) -> String + '_ {
    move |e| format!("{what}: {}", e.message())
}

/// Joins this thread to COM, once, and starts Media Foundation, once.
pub(crate) fn start() -> Result<(), String> {
    thread_local!(static JOINED: () = {
        // SAFETY: no reserved pointer. S_FALSE (joined already) and
        // RPC_E_CHANGED_MODE (a single-threaded apartment, as a window's
        // thread is) both leave a thread that can make the transforms.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    });
    JOINED.with(|_| ());
    static STARTED: OnceLock<Result<(), String>> = OnceLock::new();
    (STARTED.get_or_init(|| {
        // SAFETY: the version this crate's declarations are for. It is
        // never shut down: an encoder may live until the program ends.
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET) }
            .map_err(why("Media Foundation didn't start"))
    }))
    .clone()
}

/// The transforms of `category` from `input` to `output`: the
/// hardware's first, when `hardware`, then the synchronous ones.
pub(crate) fn candidates(
    category: GUID,
    input: &Format,
    output: &Format,
    hardware: bool,
) -> Vec<IMFActivate> {
    let info = |f: &Format| MFT_REGISTER_TYPE_INFO {
        guidMajorType: f.major,
        guidSubtype: f.sub,
    };
    let (input, output) = (info(input), info(output));
    let mut all = Vec::new();
    let sort = MFT_ENUM_FLAG_SORTANDFILTER;
    let hard = [MFT_ENUM_FLAG_HARDWARE | sort]
        .into_iter()
        .filter(|_| hardware);
    for flags in hard.chain([MFT_ENUM_FLAG_SYNCMFT | sort]) {
        let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        // SAFETY: the two type infos live through the call, which fills
        // `list` with `count` references in memory from CoTaskMemAlloc.
        let found = unsafe {
            MFTEnumEx(
                category,
                flags,
                Some(&input as *const _),
                Some(&output as *const _),
                &mut list,
                &mut count,
            )
        };
        if found.is_err() || list.is_null() {
            continue;
        }
        for k in 0..count as usize {
            // SAFETY: `k` is below `count`, and each entry is read once,
            // taking its reference out before the array is freed.
            if let Some(a) = unsafe { list.add(k).read() } {
                all.push(a);
            }
        }
        // SAFETY: the array came from CoTaskMemAlloc, and every reference
        // in it was taken out above.
        unsafe { CoTaskMemFree(Some(list as *const _)) };
    }
    all
}

/// A media type of `format`.
pub(crate) fn media_type(format: &Format) -> Result<IMFMediaType, String> {
    // SAFETY: MFCreateMediaType gives a new, empty type; each setter
    // copies the key and the value, which live through the call.
    unsafe {
        let t = MFCreateMediaType().map_err(why("no media type"))?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &format.major)
            .map_err(why("a media type"))?;
        t.SetGUID(&MF_MT_SUBTYPE, &format.sub)
            .map_err(why("a media type"))?;
        for (key, value, wide) in &format.values {
            let set = match *wide {
                true => t.SetUINT64(key, *value),
                false => t.SetUINT32(key, *value as u32),
            };
            set.map_err(why("a media type"))?;
        }
        Ok(t)
    }
}

impl Encoder {
    /// A video encoder of `codec` (`formats::video`).
    pub(crate) fn video(
        codec: Codec,
        width: u32,
        height: u32,
        fps: u32,
        bitrate: u32,
    ) -> Result<Self, String> {
        Self::open(formats::video(codec, width, height, fps, bitrate))
    }

    /// An AAC-LC encoder (`formats::aac`).
    pub(crate) fn aac(rate: u32, channels: u32, bitrate: u32) -> Result<Self, String> {
        Self::open(formats::aac(rate, channels, bitrate))
    }

    /// The first transform, hardware first, that takes what is
    /// `wanted`, streaming.
    fn open(wanted: Wanted) -> Result<Self, String> {
        start()?;
        let out = media_type(&wanted.output)?;
        let input = media_type(&wanted.input)?;
        let mut last = String::from("the system has no encoder for it");
        for activate in candidates(wanted.category, &wanted.input, &wanted.output, true) {
            match Self::ready(activate, &out, &input, wanted.gop) {
                Ok(made) => return Ok(made),
                Err(why) => last = why,
            }
        }
        Err(last)
    }

    fn ready(
        activate: IMFActivate,
        out: &IMFMediaType,
        input: &IMFMediaType,
        gop: Option<u32>,
    ) -> Result<Self, String> {
        // SAFETY: ActivateObject makes the transform the activation object
        // describes; the attributes are the transform's own.
        let (mft, attributes) = unsafe {
            let mft: IMFTransform = activate
                .ActivateObject()
                .map_err(why("the encoder didn't start"))?;
            let attributes = mft.GetAttributes().ok();
            (mft, attributes)
        };
        let mut made = Encoder {
            activate,
            mft,
            events: None,
            asked: 0,
            drained: false,
            header: Vec::new(),
        };
        if let Some(a) = attributes {
            // SAFETY: reading and setting numbers on the transform's own
            // attributes. An asynchronous transform must be unlocked
            // before any other call.
            let unlocked = unsafe {
                match a.GetUINT32(&MF_TRANSFORM_ASYNC).unwrap_or(0) {
                    0 => None,
                    _ => Some(a.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)),
                }
            };
            if let Some(done) = unlocked {
                done.map_err(why("the encoder stayed locked"))?;
                made.events = Some(
                    made.mft
                        .cast()
                        .map_err(why("the encoder gives no events"))?,
                );
            }
        }
        if let Some(gop) = gop
            && let Ok(api) = made.mft.cast::<ICodecAPI>()
        {
            for (key, value) in [
                (CODECAPI_AVEncMPVGOPSize, gop),
                (CODECAPI_AVEncMPVDefaultBPictureCount, 0),
            ] {
                // SAFETY: the key and the value live through the call. An
                // encoder that doesn't take one keeps its own setting.
                let _ = unsafe { api.SetValue(&key, &VARIANT::from(value)) };
            }
        }
        // SAFETY: the types live through the calls, which copy them. Most
        // encoders take the output type first, some the input type.
        unsafe {
            let m = &made.mft;
            let set = m
                .SetOutputType(0, out, 0)
                .and_then(|()| m.SetInputType(0, input, 0));
            if set.is_err() {
                (m.SetInputType(0, input, 0)
                    .and_then(|()| m.SetOutputType(0, out, 0)))
                .map_err(why("the encoder refused the format"))?;
            }
            m.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
                .map_err(why("the encoder didn't start"))?;
            m.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
                .map_err(why("the encoder didn't start"))?;
        }
        made.read_header();
        Ok(made)
    }

    /// Keeps the parameter sets the output type has, if any.
    fn read_header(&mut self) {
        // SAFETY: the blob is copied into a buffer of the size the type
        // says it has.
        unsafe {
            let Ok(t) = self.mft.GetOutputCurrentType(0) else {
                return;
            };
            let Ok(size) = t.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER) else {
                return;
            };
            let mut blob = vec![0u8; size as usize];
            if t.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut blob, None)
                .is_ok()
            {
                self.header = blob;
            }
        }
    }

    /// Hands the encoder `data`, shown at `time` for `duration` (100 ns
    /// units): the packets that are ready.
    pub(crate) fn push(
        &mut self,
        data: &[u8],
        time: i64,
        duration: i64,
    ) -> Result<Vec<Out>, String> {
        let sample = sample_of(data, time, duration)?;
        let mut outs = Vec::new();
        let take = |m: &IMFTransform| {
            // SAFETY: the sample is a whole one of our own, alive through
            // the call; the transform keeps its own reference.
            unsafe { m.ProcessInput(0, &sample, 0) }
        };
        if let Some(events) = self.events.clone() {
            while self.asked == 0 {
                self.event(&events, true, &mut outs)?;
            }
            self.asked -= 1;
            take(&self.mft).map_err(why("the encoder refused a picture"))?;
            while self.event(&events, false, &mut outs)? {}
            return Ok(outs);
        }
        if let Err(e) = take(&self.mft) {
            if e.code() != MF_E_NOTACCEPTING {
                return Err(why("the encoder refused a picture")(e));
            }
            while self.output(&mut outs)? {}
            take(&self.mft).map_err(why("the encoder refused a picture"))?;
        }
        while self.output(&mut outs)? {}
        Ok(outs)
    }

    /// Ends the stream: the packets of what the encoder still held.
    pub(crate) fn drain(&mut self) -> Result<Vec<Out>, String> {
        let mut outs = Vec::new();
        // SAFETY: messages with no data.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
            self.mft
                .ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)
                .map_err(why("the encoder didn't finish"))?;
        }
        match self.events.clone() {
            Some(events) => {
                self.drained = false;
                while !self.drained {
                    self.event(&events, true, &mut outs)?;
                }
            }
            None => while self.output(&mut outs)? {},
        }
        Ok(outs)
    }

    /// An asynchronous encoder's next event, waiting for one if `wait`:
    /// false when there was none.
    fn event(
        &mut self,
        events: &IMFMediaEventGenerator,
        wait: bool,
        outs: &mut Vec<Out>,
    ) -> Result<bool, String> {
        let flags = match wait {
            true => MEDIA_EVENT_GENERATOR_GET_EVENT_FLAGS(0),
            false => MF_EVENT_FLAG_NO_WAIT,
        };
        // SAFETY: GetEvent gives the next event as a new reference, and
        // GetType reads it.
        let kind = unsafe { events.GetEvent(flags).map(|event| event.GetType()) };
        let kind = match kind {
            Ok(kind) => kind.map_err(why("the encoder's event"))?,
            Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => return Ok(false),
            Err(e) => return Err(why("the encoder stopped")(e)),
        };
        match kind as i32 {
            k if k == METransformNeedInput.0 => self.asked += 1,
            k if k == METransformHaveOutput.0 => {
                self.output(outs)?;
            }
            k if k == METransformDrainComplete.0 => self.drained = true,
            _ => {}
        }
        Ok(true)
    }

    /// Takes one packet the encoder has: false when it needs input first.
    fn output(&mut self, outs: &mut Vec<Out>) -> Result<bool, String> {
        // SAFETY: reading the output stream's needs.
        let info =
            unsafe { self.mft.GetOutputStreamInfo(0) }.map_err(why("the encoder's output"))?;
        let gives =
            (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0) as u32;
        let given = match info.dwFlags & gives {
            0 => Some(sample_of(&[], 0, 0).and_then(|s| grow(&s, info.cbSize.max(1 << 16)))?),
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
                    outs.push(read(&s)?);
                }
                Ok(true)
            }
            Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => Ok(false),
            Err(e) if e.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                // SAFETY: the type the transform offers, set back on it.
                unsafe {
                    let t = self
                        .mft
                        .GetOutputAvailableType(0, 0)
                        .map_err(why("the encoder's new format"))?;
                    self.mft
                        .SetOutputType(0, &t, 0)
                        .map_err(why("the encoder's new format"))?;
                }
                self.read_header();
                Ok(true)
            }
            Err(e) => Err(why("the encoder failed")(e)),
        }
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        // SAFETY: the steps Media Foundation asks for once a transform is
        // done with: end streaming, then shut its activation object down.
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
            let _ = self.activate.ShutdownObject();
        }
    }
}

/// A sample holding a copy of `data`, at `time` for `duration`.
pub(crate) fn sample_of(data: &[u8], time: i64, duration: i64) -> Result<IMFSample, String> {
    // SAFETY: the buffer is made with room for `data`, which is copied in
    // while it is locked; the sample keeps its own reference to it.
    unsafe {
        let sample = MFCreateSample().map_err(why("no sample"))?;
        if !data.is_empty() {
            let buffer = MFCreateMemoryBuffer(data.len() as u32).map_err(why("no buffer"))?;
            let mut at = std::ptr::null_mut();
            buffer.Lock(&mut at, None, None).map_err(why("a buffer"))?;
            std::ptr::copy_nonoverlapping(data.as_ptr(), at, data.len());
            buffer.Unlock().map_err(why("a buffer"))?;
            buffer
                .SetCurrentLength(data.len() as u32)
                .map_err(why("a buffer"))?;
            sample.AddBuffer(&buffer).map_err(why("a sample"))?;
        }
        sample.SetSampleTime(time).map_err(why("a sample"))?;
        sample
            .SetSampleDuration(duration)
            .map_err(why("a sample"))?;
        Ok(sample)
    }
}

/// `sample` with an empty buffer of `size` bytes for the encoder to fill.
pub(crate) fn grow(sample: &IMFSample, size: u32) -> Result<IMFSample, String> {
    // SAFETY: a new buffer, handed to the sample, which keeps it.
    unsafe {
        let buffer = MFCreateMemoryBuffer(size).map_err(why("no buffer"))?;
        sample.AddBuffer(&buffer).map_err(why("a sample"))?;
    }
    Ok(sample.clone())
}

/// A packet out of `sample`: its bytes, time and whether it is key.
fn read(sample: &IMFSample) -> Result<Out, String> {
    // SAFETY: the buffer is locked while its `len` bytes are copied out;
    // the time and the key flag are read from the sample's attributes.
    unsafe {
        let buffer = sample
            .ConvertToContiguousBuffer()
            .map_err(why("a packet"))?;
        let mut at = std::ptr::null_mut();
        let mut len = 0u32;
        buffer
            .Lock(&mut at, None, Some(&mut len))
            .map_err(why("a packet"))?;
        let data = match at.is_null() {
            true => Vec::new(),
            false => std::slice::from_raw_parts(at, len as usize).to_vec(),
        };
        buffer.Unlock().map_err(why("a packet"))?;
        Ok(Out {
            data,
            time: sample.GetSampleTime().unwrap_or(0),
            key: sample.GetUINT32(&MFSampleExtension_CleanPoint).unwrap_or(0) != 0,
        })
    }
}
