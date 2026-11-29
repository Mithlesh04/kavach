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
//! never allocates, locks or waits on the program.

use crate::mixer::Voice;
use std::sync::mpsc::{Receiver, Sender, SyncSender, sync_channel};
use std::sync::{Mutex, OnceLock};

/// The most voices playing at once; more are not played.
pub(crate) const MOST_VOICES: usize = 256;

/// The open output: where new voices go, and where finished ones come
/// back to be freed off the real-time thread.
pub(crate) struct Output {
    pub(crate) add: SyncSender<Voice>,
    pub(crate) freed: Mutex<Receiver<Voice>>,
}

/// The output, opened once; or why there is none.
pub(crate) fn output() -> Result<&'static Output, String> {
    static OUTPUT: OnceLock<Result<Output, String>> = OnceLock::new();
    OUTPUT.get_or_init(open).as_ref().map_err(Clone::clone)
}

fn open() -> Result<Output, String> {
    let (add, voices_in) = sync_channel::<Voice>(MOST_VOICES);
    let (to_free, freed) = sync_channel::<Voice>(MOST_VOICES * 4);
    let (ready, wait) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("kavach-audio".into())
        .spawn(move || system::play(voices_in, to_free, ready))
        .map_err(|e| e.to_string())?;
    wait.recv().map_err(|e| e.to_string())??;
    Ok(Output {
        add,
        freed: Mutex::new(freed),
    })
}

/// Takes the voices waiting, while there is room (the audio thread's
/// side: it never waits).
fn take_new(voices: &mut Vec<Voice>, voices_in: &Receiver<Voice>) {
    while voices.len() < MOST_VOICES {
        match voices_in.try_recv() {
            Ok(v) => voices.push(v),
            Err(_) => break,
        }
    }
}

/// The default output through ALSA, on this thread: says on `ready`
/// whether it opened, then mixes and writes a period at a time for good.
#[cfg(target_os = "linux")]
mod system {
    use super::{MOST_VOICES, Receiver, Sender, SyncSender, Voice, take_new};
    use crate::alsa::{Format, Pcm, Sample};
    use crate::mixer::mix;

    /// The rate the mixer asks for.
    const RATE: u32 = 48_000;

    pub(super) fn play(
        voices_in: Receiver<Voice>,
        to_free: SyncSender<Voice>,
        ready: Sender<Result<(), String>>,
    ) {
        let pcm = match Pcm::open(false, RATE, 2) {
            Ok(pcm) => pcm,
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        };
        let (channels, rate) = (pcm.channels, pcm.rate);
        // Every buffer is made before the first period.
        let mut voices: Vec<Voice> = Vec::with_capacity(MOST_VOICES);
        let mut mixed = vec![0.0f32; pcm.period * channels];
        let mut ints = match pcm.format {
            Format::I16 => vec![0i16; mixed.len()],
            Format::F32 => Vec::new(),
        };
        let period = std::time::Duration::from_secs_f64(pcm.period as f64 / f64::from(rate));
        let _ = ready.send(Ok(()));
        loop {
            take_new(&mut voices, &voices_in);
            mix(&mut mixed, channels, rate, &mut voices, &mut |v| {
                // Freed on the program's side; if that is full, here.
                let _ = to_free.try_send(v);
            });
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
    use super::{MOST_VOICES, Receiver, Sender, SyncSender, Voice, take_new};
    use crate::mixer::mix;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};

    /// The samples mixed at a time, at most: the callback's buffer goes
    /// through a scratch buffer of this size, made before it starts.
    const SCRATCH: usize = 16_384;

    pub(super) fn play(
        voices_in: Receiver<Voice>,
        to_free: SyncSender<Voice>,
        ready: Sender<Result<(), String>>,
    ) {
        match start(voices_in, to_free) {
            Ok(stream) => {
                let _ = ready.send(Ok(()));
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

    /// Opens the default output and starts its stream.
    fn start(
        voices_in: Receiver<Voice>,
        to_free: SyncSender<Voice>,
    ) -> Result<cpal::Stream, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("this machine has no sound output")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, voices_in, to_free),
            SampleFormat::I16 => build::<i16>(&device, config, voices_in, to_free),
            SampleFormat::U16 => build::<u16>(&device, config, voices_in, to_free),
            SampleFormat::I32 => build::<i32>(&device, config, voices_in, to_free),
            other => {
                return Err(format!(
                    "the sound output's samples ({other}) aren't supported"
                ));
            }
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(stream)
    }

    /// A stream of samples of type `T`, mixed as floats.
    fn build<T: SizedSample + FromSample<f32>>(
        device: &cpal::Device,
        config: StreamConfig,
        voices_in: Receiver<Voice>,
        to_free: SyncSender<Voice>,
    ) -> Result<cpal::Stream, String> {
        let channels = usize::from(config.channels.max(1));
        let rate = config.sample_rate;
        let mut voices: Vec<Voice> = Vec::with_capacity(MOST_VOICES);
        let mut scratch = vec![0.0f32; SCRATCH - SCRATCH % channels];
        let callback = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
            take_new(&mut voices, &voices_in);
            for chunk in data.chunks_mut(scratch.len()) {
                let mixed = &mut scratch[..chunk.len()];
                mix(mixed, channels, rate, &mut voices, &mut |v| {
                    // Freed on the program's side; if that is full, here.
                    let _ = to_free.try_send(v);
                });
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
