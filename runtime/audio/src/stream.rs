// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Sound played from its file a piece at a time (`audio.stream`, spec
//! 14.27): long music without holding it whole in memory. A decoder
//! thread reads the file and fills a ring of about a second; the mixer's
//! voice takes frames from the ring, never waiting: if the ring is ever
//! empty it plays silence that moment. A seek is made by the decoder
//! thread, which marks where in the ring the new place starts; the mixer
//! drops what came before it.

use crate::coded::Coded;
use crate::input::Ring;
use crate::mixer::Controls;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

/// No mark in the ring (`Stream::mark`).
const NO_MARK: usize = usize::MAX;

/// What the decoder gives the mixer: frames as left and right, and
/// whether it reached the end and the ring was played out.
pub(crate) struct Stream {
    pub(crate) ring: Ring,
    pub(crate) rate: u32,
    pub(crate) ended: AtomicBool,
    /// Where in the ring (a count of samples written) the file is at
    /// frame `mark_frame`: after a seek, or a loop back to the start.
    mark: AtomicUsize,
    mark_frame: AtomicU64,
    /// Samples written before this count came before a seek: the mixer
    /// drops them.
    skip_to: AtomicUsize,
}

impl Stream {
    fn new(samples: usize, rate: u32) -> Stream {
        Stream {
            ring: Ring::new(samples),
            rate,
            ended: AtomicBool::new(false),
            mark: AtomicUsize::new(NO_MARK),
            mark_frame: AtomicU64::new(0),
            skip_to: AtomicUsize::new(0),
        }
    }

    /// The decoder's side: what it writes next is the file's frame
    /// `frame`; after a seek (`skip`), what it wrote before is dropped.
    fn mark(&self, frame: u64, skip: bool) {
        let at = self.ring.written_at();
        self.mark_frame.store(frame, Ordering::Relaxed);
        self.mark.store(at, Ordering::Release);
        if skip {
            self.skip_to.store(at, Ordering::Release);
        }
    }

    /// The mixer's side: the next frame, past what a seek dropped, with
    /// `next` kept as the file's frame after it; `None` when the ring is
    /// empty. Never waits.
    pub(crate) fn pop_frame(&self, next: &mut u64) -> Option<(f32, f32)> {
        self.ring.skip_to(self.skip_to.load(Ordering::Acquire));
        let read = self.ring.read_at();
        if self.mark.load(Ordering::Acquire) == read {
            *next = self.mark_frame.load(Ordering::Relaxed);
            let (done, now) = (Ordering::AcqRel, Ordering::Relaxed);
            let _ = self.mark.compare_exchange(read, NO_MARK, done, now);
        }
        let (Some(l), Some(r)) = (self.ring.pop(), self.ring.pop()) else {
            return None;
        };
        *next += 1;
        Some((l, r))
    }
}

/// A file being read: WAV samples left in its data (which starts at byte
/// `start` and has `size` bytes), or Ogg (Vorbis or Opus), MP3, AAC or FLAC.
enum Reader {
    Wav {
        file: BufReader<File>,
        format: u16,
        bits: u16,
        channels: u16,
        left: u64,
        start: u64,
        size: u64,
    },
    Coded(Box<Coded<'static>>),
}

/// Opens `path` for reading a piece at a time: the reader, its rate.
fn open(path: &str) -> Result<(Reader, u32), String> {
    let cant = |e: std::io::Error| format!("{path} can't be read: {e}");
    let mut file = BufReader::new(File::open(path).map_err(cant)?);
    let mut head = [0u8; 12];
    file.read_exact(&mut head).map_err(cant)?;
    file.seek(SeekFrom::Start(0)).map_err(cant)?;
    if &head[..4] == b"RIFF" && &head[8..12] == b"WAVE" {
        return wav_header(file, path);
    }
    let Some(kind) = crate::coded::sniff(&head) else {
        return Err(format!("{path} is not a WAV, Ogg, MP3, AAC or FLAC file"));
    };
    let coded = crate::coded::open(Box::new(file.into_inner()))
        .map_err(|e| format!("{path} can't be read as {kind}: {e}"))?;
    let rate = coded.rate;
    Ok((Reader::Coded(Box::new(coded)), rate))
}

/// Reads a WAV file's chunks up to its data: the reader there, its rate.
fn wav_header(mut file: BufReader<File>, path: &str) -> Result<(Reader, u32), String> {
    let bad = |why: &str| format!("{path} can't be read as WAV: {why}");
    file.seek(SeekFrom::Start(12))
        .map_err(|e| bad(&e.to_string()))?;
    let (mut format, mut channels, mut rate, mut bits) = (None, 0u16, 0u32, 0u16);
    loop {
        let mut chunk = [0u8; 8];
        file.read_exact(&mut chunk)
            .map_err(|_| bad("it has no data"))?;
        let size = u64::from(u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]));
        if &chunk[..4] == b"fmt " {
            let mut body = vec![0u8; size as usize];
            file.read_exact(&mut body)
                .map_err(|_| bad("its format is cut"))?;
            let at = |i: usize| {
                body.get(i..i + 2)
                    .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
            };
            channels = at(2);
            rate = u32::from(at(4)) | (u32::from(at(6)) << 16);
            bits = at(14);
            format = Some(if at(0) == 0xFFFE { at(24) } else { at(0) });
            if size & 1 == 1 {
                file.seek(SeekFrom::Current(1))
                    .map_err(|e| bad(&e.to_string()))?;
            }
        } else if &chunk[..4] == b"data" {
            let format = format.ok_or_else(|| bad("its data comes before its format"))?;
            if channels == 0 || !(1_000..=384_000).contains(&rate) {
                return Err(bad("its channels or rate are wrong"));
            }
            if crate::decode::samples(&[], format, bits).is_none() {
                return Err(bad(&format!(
                    "{bits}-bit samples of format {format} aren't supported"
                )));
            }
            let start = file.stream_position().map_err(|e| bad(&e.to_string()))?;
            let reader = Reader::Wav {
                file,
                format,
                bits,
                channels,
                left: size,
                start,
                size,
            };
            return Ok((reader, rate));
        } else {
            let skip = (size + (size & 1)) as i64;
            file.seek(SeekFrom::Current(skip))
                .map_err(|e| bad(&e.to_string()))?;
        }
    }
}

impl Reader {
    /// The next piece as left and right frames, interleaved; `None` at
    /// the end.
    fn next(&mut self) -> Option<Vec<f32>> {
        match self {
            Reader::Wav {
                file,
                format,
                bits,
                channels,
                left,
                ..
            } => {
                let frame = u64::from(*channels) * u64::from(*bits / 8);
                let want = (*left).min(4_096 * frame.max(1));
                if want == 0 {
                    return None;
                }
                let mut bytes = vec![0u8; want as usize];
                file.read_exact(&mut bytes).ok()?;
                *left -= want;
                let samples = crate::decode::samples(&bytes, *format, *bits)?;
                Some(stereo(&samples, *channels))
            }
            Reader::Coded(coded) => {
                let piece = coded.piece().ok()??;
                Some(stereo(&piece, coded.channels))
            }
        }
    }

    /// The frames the file has, where it says so.
    fn length(&self) -> Option<u64> {
        match self {
            Reader::Wav {
                bits,
                channels,
                size,
                ..
            } => size.checked_div(u64::from(*channels) * u64::from(*bits / 8)),
            Reader::Coded(coded) => coded.length,
        }
    }

    /// Goes to frame `frame` of the file, so `next` gives it first;
    /// `false` when it can't, as past the end.
    fn seek(&mut self, frame: u64) -> bool {
        match self {
            Reader::Wav {
                file,
                bits,
                channels,
                left,
                start,
                size,
                ..
            } => {
                let at = frame.saturating_mul(u64::from(*channels) * u64::from(*bits / 8));
                if at >= *size || file.seek(SeekFrom::Start(*start + at)).is_err() {
                    return false;
                }
                *left = *size - at;
                true
            }
            Reader::Coded(coded) => coded.seek(frame),
        }
    }
}

/// Interleaved `samples` of `channels` as left and right: a file of
/// more than two channels folded into two (spec 14.27).
pub(crate) fn stereo(samples: &[f32], channels: u16) -> Vec<f32> {
    let n = usize::from(channels.max(1));
    (samples.chunks_exact(n))
        .flat_map(|f| match n {
            1 => [f[0], f[0]],
            2 => [f[0], f[1]],
            _ => {
                let mut lr = [0.0f32; 2];
                for (k, x) in f.iter().enumerate() {
                    let (l, r) = crate::mixer::fold(k, *x);
                    lr[0] += l;
                    lr[1] += r;
                }
                lr
            }
        })
        .collect()
}

/// Starts reading `path` on a thread of its own, from its start again at
/// its end when `looped`, until `controls` says the voice is done.
pub(crate) fn start(
    path: &str,
    looped: bool,
    controls: Arc<Controls>,
) -> Result<Arc<Stream>, String> {
    let (reader, rate) = open(path)?;
    if let Some(frames) = reader.length() {
        controls.set_length(frames, rate, looped);
    }
    let stream = Arc::new(Stream::new(rate as usize * 2, rate));
    let (path, filled) = (path.to_string(), stream.clone());
    std::thread::Builder::new()
        .name("kavach-stream".into())
        .spawn(move || fill(reader, &path, looped, &filled, &controls))
        .map_err(|e| e.to_string())?;
    Ok(stream)
}

/// The decoder thread: pieces into the ring as it has room, and seeks
/// as the program asks. Past the end, a seek starts a looped file again
/// and ends another.
fn fill(mut reader: Reader, path: &str, looped: bool, stream: &Stream, controls: &Controls) {
    let gone = || controls.done.load(Ordering::Acquire) || controls.stop.load(Ordering::Relaxed);
    let mut pending: Vec<f32> = Vec::new();
    while !gone() {
        if let Some(ms) = controls.take_seek() {
            pending.clear();
            let frame = ms.saturating_mul(u64::from(stream.rate)) / 1000;
            if reader.seek(frame) {
                stream.mark(frame, true);
                continue;
            }
            stream.mark(0, true);
            match open(path) {
                Ok((again, _)) if looped => reader = again,
                _ => break,
            }
            continue;
        }
        if pending.is_empty() {
            match reader.next() {
                Some(piece) => pending = piece,
                // The mixer hasn't reached the last time through's start.
                None if looped && stream.mark.load(Ordering::Acquire) != NO_MARK => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                None if looped => match open(path) {
                    Ok((again, _)) => {
                        reader = again;
                        stream.mark(0, false);
                        continue;
                    }
                    Err(_) => break,
                },
                // At the end, a seek may still come while the ring plays.
                None if stream.ring.room() < stream.ring.capacity() => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                None => break,
            }
        }
        let fits = stream.ring.room().min(pending.len()) & !1;
        if fits == 0 {
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }
        stream.ring.write(pending.drain(..fits));
    }
    stream.ended.store(true, Ordering::Release);
}

/// The frames a second of a voice the program fills (`audio.voice`).
pub const VOICE_RATE: u32 = 48_000;

/// How far ahead `fill` keeps a voice: 50 ms of frames.
pub const AHEAD: usize = VOICE_RATE as usize / 20;

/// A source the program fills itself, a little ahead (`audio.voice`):
/// half a second of room, never ended until the voice is stopped.
pub(crate) fn fed() -> Arc<Stream> {
    Arc::new(Stream::new(VOICE_RATE as usize, VOICE_RATE))
}

/// How many frames `source` takes now to be `AHEAD` frames ahead.
pub(crate) fn room(source: &Stream) -> usize {
    let queued = (source.ring.capacity() - source.ring.room()) / 2;
    AHEAD.saturating_sub(queued)
}
