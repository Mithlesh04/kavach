// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The speakers (decision 0114): the system's default output, opened at
//! the first `play` on a thread of its own. On Linux that thread is the
//! audio thread: it mixes a period at a time and writes it to ALSA, which
//! is loaded only then (`alsa.rs`, decision 0151). Elsewhere it keeps the
//! `cpal` stream, whose callback mixes on the real-time thread. Either
//! way, new voices reach the mixer through a bounded channel it only
//! polls, and finished ones go back through another, so the audio thread
//! never allocates, locks or waits on the program. Any number of voices
//! play: before the mixer's list of voices would fill, the program's
//! side hands it a longer one, made there, and the old one comes back to
//! be freed (spec 14.27).

use crate::mixer::Voice;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The voices the mixer's first list has room for.
pub(crate) const FIRST_ROOM: usize = 256;

/// What may wait in the channel to the mixer at once; past that, handing
/// waits for the mixer's next period.
const WAITING: usize = 1024;

/// How long handing waits for a mixer that takes nothing, before saying
/// the output stopped.
const PATIENCE: Duration = Duration::from_secs(2);

/// What goes to the mixer and back: a voice, or a list of voices (a
/// longer one to the mixer, its old one back).
pub(crate) enum Handed {
    Voice(Voice),
    List(Vec<Voice>),
}

/// The open output: where new voices go, where finished ones come back
/// to be freed off the real-time thread, its rate, and the mixer's clock:
/// the frame it makes next.
pub(crate) struct Output {
    add: SyncSender<Handed>,
    pub(crate) freed: Mutex<Receiver<Handed>>,
    pub(crate) rate: u32,
    clock: Arc<AtomicU64>,
}

impl Output {
    /// Gives `what` to the mixer: at once while fewer than `WAITING`
    /// things wait for it, else when it takes them; an error if it took
    /// nothing for `PATIENCE`.
    pub(crate) fn hand(&self, what: Handed) -> Result<(), String> {
        let start = Instant::now();
        let mut what = what;
        loop {
            match self.add.try_send(what) {
                Ok(()) => return Ok(()),
                Err(TrySendError::Full(back)) if start.elapsed() < PATIENCE => {
                    what = back;
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(_) => return Err("the sound output stopped taking voices".into()),
            }
        }
    }

    /// The frame of the mixer's clock it makes next, at the output's rate.
    pub(crate) fn clock(&self) -> u64 {
        self.clock.load(Ordering::Acquire)
    }
}

/// The output, opened once; or why there is none.
pub(crate) fn output() -> Result<&'static Output, String> {
    static OUTPUT: OnceLock<Result<Output, String>> = OnceLock::new();
    OUTPUT.get_or_init(open).as_ref().map_err(Clone::clone)
}

fn open() -> Result<Output, String> {
    let (add, handed) = sync_channel::<Handed>(WAITING);
    let (to_free, freed) = sync_channel::<Handed>(WAITING);
    let (ready, wait) = std::sync::mpsc::channel();
    let clock = Arc::new(AtomicU64::new(0));
    let ticks = clock.clone();
    crate::resample::warm();
    std::thread::Builder::new()
        .name("kavach-audio".into())
        .spawn(move || system::play(Mixer::new(handed, to_free, ticks), ready))
        .map_err(|e| e.to_string())?;
    let rate = wait.recv().map_err(|e| e.to_string())??;
    Ok(Output {
        add,
        freed: Mutex::new(freed),
        rate,
        clock,
    })
}

/// The audio thread's side: the voices playing, what comes from the
/// program and goes back, and the clock.
pub(crate) struct Mixer {
    pub(crate) voices: Vec<Voice>,
    handed: Receiver<Handed>,
    to_free: SyncSender<Handed>,
    clock: Arc<AtomicU64>,
}

impl Mixer {
    pub(crate) fn new(
        handed: Receiver<Handed>,
        to_free: SyncSender<Handed>,
        clock: Arc<AtomicU64>,
    ) -> Mixer {
        Mixer {
            voices: Vec::with_capacity(FIRST_ROOM),
            handed,
            to_free,
            clock,
        }
    }

    /// Takes what the program handed: new voices, into the list's room,
    /// and a longer list, which the voices move into. Never waits.
    pub(crate) fn take_new(&mut self) {
        while let Ok(what) = self.handed.try_recv() {
            match what {
                Handed::List(mut longer) => {
                    longer.append(&mut self.voices);
                    let old = std::mem::replace(&mut self.voices, longer);
                    // Freed on the program's side; if that is full, here.
                    let _ = self.to_free.try_send(Handed::List(old));
                }
                // The program hands a longer list first, so there is room.
                Handed::Voice(v) => self.voices.push(v),
            }
        }
    }

    /// Takes what was handed, mixes the next `out.len() / channels`
    /// frames into `out`, and moves the clock past them.
    pub(crate) fn period(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        self.take_new();
        let from = self.clock.load(Ordering::Relaxed);
        let to_free = &self.to_free;
        crate::mixer::mix(out, channels, rate, from, &mut self.voices, &mut |v| {
            // Freed on the program's side; if that is full, here.
            let _ = to_free.try_send(Handed::Voice(v));
        });
        let frames = (out.len() / channels.max(1)) as u64;
        self.clock.store(from + frames, Ordering::Release);
    }
}

/// The default output through ALSA, on this thread: says on `ready`
/// whether it opened, then mixes and writes a period at a time for good.
#[cfg(target_os = "linux")]
mod system {
    use super::{Mixer, Sender};
    use crate::alsa::{Format, Pcm, Sample};

    /// The rate the mixer asks for.
    const RATE: u32 = 48_000;

    pub(super) fn play(mut mixer: Mixer, ready: Sender<Result<u32, String>>) {
        let pcm = match Pcm::open(false, RATE, 2) {
            Ok(pcm) => pcm,
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        };
        let (channels, rate) = (pcm.channels, pcm.rate);
        // Every buffer is made before the first period.
        let mut mixed = vec![0.0f32; pcm.period * channels];
        let mut ints = match pcm.format {
            Format::I16 => vec![0i16; mixed.len()],
            Format::F32 => Vec::new(),
        };
        let period = std::time::Duration::from_secs_f64(pcm.period as f64 / f64::from(rate));
        let _ = ready.send(Ok(rate));
        loop {
            mixer.period(&mut mixed, channels, rate);
            let written = match pcm.format {
                Format::F32 => pcm.write(&mixed),
                Format::I16 => {
                    for (d, s) in ints.iter_mut().zip(mixed.iter()) {
                        *d = i16::from_f32(*s);
                    }
                    pcm.write(&ints)
                }
            };
            if written.is_err() {
                // The device is gone: voices still end on time, unheard.
                std::thread::sleep(period);
            }
        }
    }
}

/// The default output through `cpal`: says on `ready` whether it opened,
/// then keeps the stream, which plays while this thread lives.
#[cfg(not(target_os = "linux"))]
mod system {
    use super::{Mixer, Sender};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

    /// The samples mixed at a time, at most: the callback's buffer goes
    /// through a scratch buffer of this size, made before it starts.
    const SCRATCH: usize = 16_384;

    pub(super) fn play(mixer: Mixer, ready: Sender<Result<u32, String>>) {
        match start(mixer) {
            Ok((stream, rate)) => {
                let _ = ready.send(Ok(rate));
                // The stream plays while this thread keeps it.
                let _keep = stream;
                loop {
                    std::thread::park();
                }
            }
            Err(why) => {
                let _ = ready.send(Err(why));
            }
        }
    }

    /// Opens the default output and starts its stream: it, and its rate.
    fn start(mixer: Mixer) -> Result<(cpal::Stream, u32), String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("this machine has no sound output")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let rate = config.sample_rate;
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, mixer),
            SampleFormat::I16 => build::<i16>(&device, config, mixer),
            SampleFormat::U16 => build::<u16>(&device, config, mixer),
            SampleFormat::I32 => build::<i32>(&device, config, mixer),
            other => {
                return Err(format!(
                    "the sound output's samples ({other}) aren't supported"
                ));
            }
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, rate))
    }

    /// A stream of samples of type `T`, mixed as floats.
    fn build<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: StreamConfig,
        mut mixer: Mixer,
    ) -> Result<cpal::Stream, String> {
        let channels = usize::from(config.channels.max(1));
        let rate = config.sample_rate;
        let mut scratch = vec![0.0f32; SCRATCH - SCRATCH % channels];
        let callback = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            for chunk in data.chunks_mut(scratch.len()) {
                let mixed = &mut scratch[..chunk.len()];
                mixer.period(mixed, channels, rate);
                for (d, s) in chunk.iter_mut().zip(mixed.iter()) {
                    *d = T::from_sample(*s);
                }
            }
        };
        device
            .build_output_stream(config, callback, |_| {}, None)
            .map_err(|e| e.to_string())
    }
}
