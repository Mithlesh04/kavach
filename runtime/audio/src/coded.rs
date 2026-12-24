// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Ogg Vorbis, MP3, AAC-LC (in ADTS or MP4) and FLAC through Symphonia
//! (decision 0193), and Ogg Opus through Symphonia's Ogg reader and
//! libopus (`opus.rs`, decision 0210): whole, for `audio.decode`, or a
//! piece at a time, for `audio.stream`, with seeking to an exact frame.

use crate::mixer::SoundData;
use crate::opus::Unpacker;
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::well_known::{FORMAT_ID_FLAC, FORMAT_ID_MP3, FORMAT_ID_OGG};
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{TimeBase, Timestamp};

/// The most samples `decode` holds (1 GiB of them): a longer file, or a
/// hostile one that says it is, is refused; `audio.stream` plays it.
const MOST_SAMPLES: usize = 1 << 28;

/// The kind of file `head`, a file's first bytes, starts, by name: Ogg
/// (Vorbis or Opus),
/// FLAC, MP4 (AAC in an `ftyp` box), MP3 (an ID3 tag or an MPEG Layer
/// III frame) or AAC (an ADTS frame); `None` for none of them.
pub(crate) fn sniff(head: &[u8]) -> Option<&'static str> {
    let second = head.get(1).copied().filter(|_| head[0] == 0xFF);
    if head.starts_with(b"OggS") {
        Some("Ogg")
    } else if head.starts_with(b"fLaC") {
        Some("FLAC")
    } else if head.get(4..8) == Some(&b"ftyp"[..]) {
        Some("MP4")
    } else if head.starts_with(b"ID3") || second.is_some_and(|b| (b & 0xE6) == 0xE2) {
        Some("MP3")
    } else if second.is_some_and(|b| (b & 0xF6) == 0xF0) {
        Some("AAC")
    } else {
        None
    }
}

/// A track's decoder: Symphonia's, or libopus for Opus.
enum Decoder {
    Symphonia(Box<dyn AudioDecoder>),
    Opus(Box<Unpacker>),
}

/// A file being decoded: its reader and decoder, and its sound's track.
pub(crate) struct Coded<'s> {
    format: Box<dyn FormatReader + 's>,
    decoder: Decoder,
    track: u32,
    time_base: Option<TimeBase>,
    pub(crate) rate: u32,
    pub(crate) channels: u16,
    /// The frames the file says it has, where it says so exactly (FLAC,
    /// and MP3 with an encoder's tag): fewer decoded means it is cut.
    stated: Option<u64>,
    /// The frames its sound has, known before it is read: `stated`, or
    /// where an Ogg file's last page says its sound ends.
    pub(crate) length: Option<u64>,
    /// The frames an Opus file's timestamps count before its sound starts
    /// (its pre-skip); 0 for the others.
    skip: u64,
    /// After a seek, the frame asked for: what a packet decodes before it
    /// is dropped, by the packet's timestamp.
    target: Option<u64>,
    samples: Vec<f32>,
}

/// Opens the file `source` holds, or says why it can't be read.
pub(crate) fn open<'s>(source: Box<dyn MediaSource + 's>) -> Result<Coded<'s>, String> {
    let stream = MediaSourceStream::new(source, Default::default());
    let format = symphonia::default::get_probe()
        .probe(
            &Hint::new(),
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| e.to_string())?;
    let track = (format.default_track(TrackType::Audio)).ok_or("it holds no sound")?;
    let params = (track.codec_params.as_ref())
        .and_then(|p| p.audio())
        .ok_or("its kind of sound is unknown")?;
    let (decoder, channels) = if params.codec == CODEC_ID_OPUS {
        let head = params.extra_data.as_deref().unwrap_or_default();
        let opus = Unpacker::from_head(head)?;
        let channels = opus.channels;
        (Decoder::Opus(Box::new(opus)), channels)
    } else {
        let made = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|e| e.to_string())?;
        let channels = (made.codec_params().channels.as_ref()).map_or(0, |c| c.count());
        (Decoder::Symphonia(made), channels)
    };
    let rate = (params.sample_rate)
        .filter(|r| (1_000..=384_000).contains(r))
        .ok_or("its rate is wrong")?;
    if channels == 0 {
        return Err("it says no channels".into());
    }
    let kind = format.format_info().format;
    let stated = match track.num_frames {
        Some(n) if kind == FORMAT_ID_FLAC && n > 0 => Some(n),
        Some(n) if kind == FORMAT_ID_MP3 && track.delay.is_some() => Some(n),
        _ => None,
    };
    let skip = match decoder {
        Decoder::Opus(_) => u64::from(track.delay.unwrap_or(0)),
        Decoder::Symphonia(_) => 0,
    };
    let length = match track.num_frames {
        Some(n) if kind == FORMAT_ID_OGG => Some(n.saturating_sub(skip)),
        _ => stated,
    };
    let (track, time_base) = (track.id, track.time_base);
    Ok(Coded {
        format,
        decoder,
        track,
        time_base,
        rate,
        channels: u16::try_from(channels).unwrap_or(u16::MAX),
        stated,
        length,
        skip,
        target: None,
        samples: Vec::new(),
    })
}

impl Coded<'_> {
    /// The next piece, its samples interleaved in `channels`; `None` at
    /// the end; or why the file can't be read on.
    pub(crate) fn piece(&mut self) -> Result<Option<Vec<f32>>, String> {
        let n = usize::from(self.channels);
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => return Ok(None),
                Err(e) => return Err(e.to_string()),
            };
            if packet.track_id != self.track {
                continue;
            }
            let mut first = self.frames(packet.pts.get());
            match &mut self.decoder {
                Decoder::Symphonia(d) => {
                    let decoded = d.decode(&packet).map_err(|e| e.to_string())?;
                    if decoded.spec().channels().count() != n {
                        return Err("its channels change".into());
                    }
                    decoded.copy_to_vec_interleaved(&mut self.samples);
                }
                Decoder::Opus(d) => {
                    // A lost packet is a damaged file, not one to guess.
                    if packet.data.is_empty() {
                        return Err("an Opus packet is empty".into());
                    }
                    let mut all = d.unpack(&packet.data)?;
                    // Opus's time base is 1/48,000: the trims are frames.
                    let frames = all.len() / n;
                    let start = (packet.trim_start.get() as usize).min(frames);
                    let end = frames
                        .saturating_sub(packet.trim_end.get() as usize)
                        .max(start);
                    all.truncate(end * n);
                    all.drain(..start * n);
                    self.samples = all;
                    // Its timestamps count the pre-skip too.
                    first = (first + start as u64).saturating_sub(self.skip);
                }
            }
            let early = self.target.map_or(0, |t| t.saturating_sub(first));
            let dropped = usize::try_from(early)
                .unwrap_or(usize::MAX)
                .min(self.samples.len() / n);
            if self.samples.len() > dropped * n {
                self.target = None;
                return Ok(Some(self.samples[dropped * n..].to_vec()));
            }
        }
    }

    /// Goes to frame `frame` from the start, exactly: the reader goes to
    /// a packet at or before it, and the frames before it are dropped as
    /// they are decoded (a decoder may give nothing for the first packet
    /// after a seek, so each packet's own timestamp says where its frames
    /// are). `false` when it can't (past the end, say).
    pub(crate) fn seek(&mut self, frame: u64) -> bool {
        // The frame in the track's time base: its timestamp.
        let ts = match self.time_base {
            Some(tb) => {
                i128::from(frame) * i128::from(tb.denom.get())
                    / (i128::from(tb.numer.get()) * i128::from(self.rate))
            }
            None => i128::from(frame),
        };
        let Ok(ts) = i64::try_from(ts) else {
            return false;
        };
        let to = SeekTo::Timestamp {
            ts: Timestamp::new(ts),
            track_id: self.track,
        };
        if self.format.seek(SeekMode::Accurate, to).is_err() {
            return false;
        }
        match &mut self.decoder {
            Decoder::Symphonia(d) => d.reset(),
            Decoder::Opus(d) => d.reset(),
        }
        self.target = Some(frame);
        true
    }

    /// Timestamp `ts` of the track as frames from its start; a timestamp
    /// before the start (an encoder's delay) is 0.
    fn frames(&self, ts: i64) -> u64 {
        let ts = i128::from(ts.max(0));
        let frames = match self.time_base {
            Some(tb) => {
                ts * i128::from(tb.numer.get()) * i128::from(self.rate) / i128::from(tb.denom.get())
            }
            None => ts,
        };
        u64::try_from(frames).unwrap_or(u64::MAX)
    }
}

/// The samples of a whole file of `kind` (as `sniff` names it), or why it
/// can't be read: damaged, cut short, or longer than `decode` holds.
pub(crate) fn decode(bytes: &[u8], kind: &str) -> Result<SoundData, String> {
    let bad = |why: String| format!("this {kind} file can't be read: {why}");
    let mut file = open(Box::new(std::io::Cursor::new(bytes))).map_err(bad)?;
    let mut all = Vec::new();
    while let Some(piece) = file.piece().map_err(bad)? {
        all.extend(piece);
        if all.len() > MOST_SAMPLES {
            return Err(bad(
                "it is longer than decode holds: play it with audio.stream".into(),
            ));
        }
    }
    let frames = (all.len() / usize::from(file.channels)) as u64;
    if let Some(stated) = file.stated
        && frames < stated
    {
        return Err(bad(format!(
            "it is cut short: it says {stated} frames and has {frames}"
        )));
    }
    Ok(crate::decode::at_most_eight(all, file.channels, file.rate))
}
