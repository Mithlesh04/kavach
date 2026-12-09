// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The microphone (spec 14.27): the system's default input, or the one a
//! `listen` names, opened by each `listen` on a thread of its own until
//! the recording stops. On Linux
//! that thread reads ALSA a period at a time (`alsa.rs`, decision 0151);
//! elsewhere it keeps the `cpal` stream, whose callback does the reading.
//! What is read goes into a ring made before it starts (`Ring`), so the
//! reader never allocates, locks or waits on the program; `take` empties
//! the ring on the program's side.

use crate::devices::SoundDevice;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;

/// The most seconds kept between takes; later samples are dropped.
pub(crate) const KEPT_SECONDS: usize = 60;

/// Samples from one writer (the callback) to one reader (`take`), in a
/// buffer of fixed size: what doesn't fit is dropped.
pub(crate) struct Ring {
    samples: Vec<AtomicU32>,
    /// How many samples were written, and read, in all.
    written: AtomicUsize,
    read: AtomicUsize,
}

impl Ring {
    pub(crate) fn new(size: usize) -> Ring {
        Ring {
            samples: (0..size.max(1)).map(|_| AtomicU32::new(0)).collect(),
            written: AtomicUsize::new(0),
            read: AtomicUsize::new(0),
        }
    }

    /// Adds `samples` while there is room (the callback's side).
    pub(crate) fn write(&self, samples: impl Iterator<Item = f32>) {
        let size = self.samples.len();
        let read = self.read.load(Ordering::Acquire);
        let mut at = self.written.load(Ordering::Relaxed);
        for s in samples {
            if at - read >= size {
                break;
            }
            self.samples[at % size].store(s.to_bits(), Ordering::Relaxed);
            at += 1;
        }
        self.written.store(at, Ordering::Release);
    }

    /// How many samples it holds when full.
    pub(crate) fn capacity(&self) -> usize {
        self.samples.len()
    }

    /// How many more samples fit now (the writer's side).
    pub(crate) fn room(&self) -> usize {
        let written = self.written.load(Ordering::Relaxed);
        let read = self.read.load(Ordering::Acquire);
        self.samples.len() - (written - read)
    }

    /// The next sample, if one was written: for a reader that must never
    /// allocate or wait (the mixer, `stream.rs`).
    pub(crate) fn pop(&self) -> Option<f32> {
        let read = self.read.load(Ordering::Relaxed);
        if read >= self.written.load(Ordering::Acquire) {
            return None;
        }
        let s = f32::from_bits(self.samples[read % self.samples.len()].load(Ordering::Relaxed));
        self.read.store(read + 1, Ordering::Release);
        Some(s)
    }

    /// How many samples were written in all (the writer's side).
    pub(crate) fn written_at(&self) -> usize {
        self.written.load(Ordering::Relaxed)
    }

    /// How many samples were read in all (the reader's side).
    pub(crate) fn read_at(&self) -> usize {
        self.read.load(Ordering::Relaxed)
    }

    /// Drops what is left before sample `n` of all written (the reader's
    /// side, never waiting): what a seek left behind.
    pub(crate) fn skip_to(&self, n: usize) {
        let n = n.min(self.written.load(Ordering::Acquire));
        if self.read.load(Ordering::Relaxed) < n {
            self.read.store(n, Ordering::Release);
        }
    }

    /// Every sample written and not yet read (the program's side).
    pub(crate) fn take(&self) -> Vec<f32> {
        let size = self.samples.len();
        let written = self.written.load(Ordering::Acquire);
        let read = self.read.load(Ordering::Relaxed);
        let out = (read..written)
            .map(|i| f32::from_bits(self.samples[i % size].load(Ordering::Relaxed)))
            .collect();
        self.read.store(written, Ordering::Release);
        out
    }
}

/// A recording: its ring, rate and channels, and how to stop it.
pub(crate) struct Listening {
    pub(crate) ring: Arc<Ring>,
    pub(crate) rate: u32,
    pub(crate) channels: u16,
    stop: Arc<AtomicBool>,
    thread: std::thread::Thread,
}

impl Listening {
    /// Stops the stream; what it heard stays to be taken.
    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.thread.unpark();
    }
}

/// A recording's ring, rate and kept channels, or why it can't start.
type Ready = Sender<Result<(Arc<Ring>, u32, u16), String>>;

/// Starts recording from `from` (`None`, the system's default input), or
/// says why it can't.
pub(crate) fn listen(from: Option<SoundDevice>) -> Result<Listening, String> {
    let (ready, wait) = std::sync::mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let handle = std::thread::Builder::new()
        .name("kavach-microphone".into())
        .spawn(move || system::record(from.as_ref(), ready, &stopped))
        .map_err(|e| e.to_string())?;
    let (ring, rate, channels) = wait.recv().map_err(|e| e.to_string())??;
    Ok(Listening {
        ring,
        rate,
        channels,
        stop,
        thread: handle.thread().clone(),
    })
}

/// A ring for `KEPT_SECONDS` of `channels` (at most two) at `rate`.
fn ring_for(rate: u32, channels: u16) -> Arc<Ring> {
    Arc::new(Ring::new(
        rate as usize * usize::from(channels) * KEPT_SECONDS,
    ))
}

/// An input through ALSA, read on this thread a period at a time until
/// `stopped`.
#[cfg(target_os = "linux")]
mod system {
    use super::{AtomicBool, Ordering, Ready, SoundDevice, first_two, ring_for};
    use crate::alsa::{Format, Pcm, Sample};

    pub(super) fn record(from: Option<&SoundDevice>, ready: Ready, stopped: &AtomicBool) {
        let name = from.map_or("default", |d| d.name.as_str());
        let pcm = match Pcm::open(true, name, 48_000, 2) {
            Ok(pcm) => pcm,
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        };
        let rate = pcm.rate.clamp(1_000, 384_000);
        let channels = pcm.channels;
        let kept = channels.min(2) as u16;
        let ring = ring_for(rate, kept);
        let _ = ready.send(Ok((ring.clone(), rate, kept)));
        let len = pcm.period * channels;
        match pcm.format {
            Format::F32 => read(&pcm, &mut vec![0.0f32; len], &ring, stopped),
            Format::I16 => read(&pcm, &mut vec![0i16; len], &ring, stopped),
        }
    }

    /// Reads into `buffer`, made before, and on into `ring`, until
    /// `stopped` or the device fails.
    fn read<T: Sample>(pcm: &Pcm, buffer: &mut [T], ring: &super::Ring, stopped: &AtomicBool) {
        while !stopped.load(Ordering::Acquire) {
            let Ok(frames) = pcm.read(buffer) else {
                // The device is gone: what was heard stays to be taken.
                return;
            };
            let data = &buffer[..frames * pcm.channels];
            ring.write(first_two(data, pcm.channels).map(T::to_f32));
        }
    }
}

/// An input through `cpal`, whose stream this thread keeps until
/// `stopped`.
#[cfg(not(target_os = "linux"))]
mod system {
    use super::{AtomicBool, Ordering, Ready, Ring, SoundDevice, first_two, ring_for};
    use cpal::traits::{DeviceTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
    use std::sync::Arc;

    pub(super) fn record(from: Option<&SoundDevice>, ready: Ready, stopped: &AtomicBool) {
        match start(from) {
            Ok((stream, ring, rate, channels)) => {
                let _ = ready.send(Ok((ring, rate, channels)));
                // The stream records while this thread keeps it.
                while !stopped.load(Ordering::Acquire) {
                    std::thread::park();
                }
                drop(stream);
            }
            Err(why) => {
                let _ = ready.send(Err(why));
            }
        }
    }

    /// Opens `from` (`None`, the default input) and starts its stream,
    /// keeping at most two channels and `KEPT_SECONDS` seconds.
    fn start(from: Option<&SoundDevice>) -> Result<(cpal::Stream, Arc<Ring>, u32, u16), String> {
        let device = crate::devices::device(from.map(|d| d.name.as_str()), true)?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let rate = config.sample_rate.clamp(1_000, 384_000);
        let channels = config.channels.clamp(1, 2);
        let ring = ring_for(rate, channels);
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, ring.clone()),
            SampleFormat::I16 => build::<i16>(&device, config, ring.clone()),
            SampleFormat::U16 => build::<u16>(&device, config, ring.clone()),
            SampleFormat::I32 => build::<i32>(&device, config, ring.clone()),
            other => {
                return Err(format!(
                    "the microphone's samples ({other}) aren't supported"
                ));
            }
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, ring, rate, channels))
    }

    /// A stream of samples of type `T`, kept as floats.
    fn build<T: SizedSample>(
        device: &cpal::Device,
        config: StreamConfig,
        ring: Arc<Ring>,
    ) -> Result<cpal::Stream, String>
    where
        f32: FromSample<T>,
    {
        let channels = usize::from(config.channels.max(1));
        let callback = move |data: &[T], _: &cpal::InputCallbackInfo| {
            ring.write(first_two(data, channels).map(|s| s.to_sample::<f32>()));
        };
        device
            .build_input_stream(config, callback, |_| {}, None)
            .map_err(|e| e.to_string())
    }
}

/// The samples of the first two channels of `data`, which has `channels`
/// interleaved.
pub(crate) fn first_two<T: Copy>(data: &[T], channels: usize) -> impl Iterator<Item = T> + '_ {
    let kept = channels.min(2);
    data.chunks(channels.max(1))
        .flat_map(move |frame| frame.iter().take(kept).copied())
}
