// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The output through `cpal` (spec 14.27, decision 0114): this thread
//! keeps the stream, whose callback holds the mixer and mixes on the
//! real-time thread. Letting a stream go gives the mixer back
//! (`Holder`), so a move to another output, asked for or because the
//! system's default changed or the device in use went away, plays the
//! same voices there.

use super::{Ask, Mixer};
use crate::devices::SoundDevice;
use cpal::traits::{DeviceTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Thread;
use std::time::Duration;

/// The samples mixed at a time, at most: the callback's buffer goes
/// through a scratch buffer of this size, made before it starts.
const SCRATCH: usize = 16_384;

/// How long a stream let go takes to give the mixer back, at most.
const BACK: Duration = Duration::from_secs(2);

/// How often, with no stream, the system's default is tried again.
const RETRY: Duration = Duration::from_secs(1);

/// The mixer, in the callback of the stream that holds it; sent back
/// when the stream, and so the callback, is let go.
struct Holder {
    mixer: Option<Mixer>,
    back: Sender<Mixer>,
}

impl Drop for Holder {
    fn drop(&mut self) {
        if let Some(mixer) = self.mixer.take() {
            let _ = self.back.send(mixer);
        }
    }
}

/// This thread's side: the stream playing, or the mixer waiting for one;
/// where mixers come back; whether the stream was lost; and the output
/// chosen (`None`, the system's default).
struct Keeper {
    stream: Option<cpal::Stream>,
    idle: Option<Mixer>,
    back: Sender<Mixer>,
    mixers: Receiver<Mixer>,
    lost: Arc<AtomicBool>,
    me: Thread,
    chosen: Option<SoundDevice>,
}

impl Keeper {
    /// The mixer, waiting or from the stream let go.
    fn take_mixer(&mut self) -> Option<Mixer> {
        if let Some(mixer) = self.idle.take() {
            return Some(mixer);
        }
        drop(self.stream.take());
        self.mixers.recv_timeout(BACK).ok()
    }

    /// Plays on `to` (`None`, the system's default) from now on: its
    /// rate; or why not, the mixer waiting with no stream.
    fn open(&mut self, to: Option<&SoundDevice>) -> Result<u32, String> {
        let mixer = self.take_mixer().ok_or("the sound output stopped")?;
        let holder = Holder {
            mixer: Some(mixer),
            back: self.back.clone(),
        };
        match start(to, holder, &self.lost, &self.me) {
            Ok((stream, rate)) => {
                self.stream = Some(stream);
                Ok(rate)
            }
            Err(why) => {
                self.idle = self.mixers.recv_timeout(BACK).ok();
                Err(why)
            }
        }
    }
}

pub(super) fn play(mixer: Mixer, asks: Receiver<Ask>, ready: Sender<Result<u32, String>>) {
    let (back, mixers) = channel();
    let mut k = Keeper {
        stream: None,
        idle: Some(mixer),
        back,
        mixers,
        lost: Arc::new(AtomicBool::new(false)),
        me: std::thread::current(),
        chosen: None,
    };
    match k.open(None) {
        Ok(rate) => {
            let _ = ready.send(Ok(rate));
        }
        Err(why) => {
            let _ = ready.send(Err(why));
            return;
        }
    }
    loop {
        match k.stream {
            Some(_) => std::thread::park(),
            None => std::thread::park_timeout(RETRY),
        }
        while let Ok(ask) = asks.try_recv() {
            let answer = k.open(ask.to.as_ref()).map(|_| ());
            if answer.is_ok() {
                k.chosen = ask.to;
            } else {
                // Back where it was.
                let was = k.chosen.clone();
                if k.open(was.as_ref()).is_err() {
                    k.chosen = None;
                }
            }
            let _ = ask.answer.send(answer);
        }
        if k.lost.swap(false, Ordering::AcqRel) || k.stream.is_none() {
            // The chosen output while the system still lists it, else
            // the system's default, which a lost default stream moves to.
            let listed = crate::devices::list(false);
            let to = k.chosen.clone().filter(|d| listed.contains(d));
            if to.is_none() {
                k.chosen = None;
            }
            if k.open(to.as_ref()).is_err() && to.is_some() {
                k.chosen = None;
                let _ = k.open(None);
            }
        }
    }
}

/// Opens `to` (`None`, the system's default) and starts its stream, with
/// the mixer in `holder` readied for its rate: the stream and its rate.
/// On an error the holder is let go, so the mixer comes back.
fn start(
    to: Option<&SoundDevice>,
    mut holder: Holder,
    lost: &Arc<AtomicBool>,
    me: &Thread,
) -> Result<(cpal::Stream, u32), String> {
    let device = crate::devices::device(to.map(|d| d.name.as_str()), false)?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let rate = config.sample_rate;
    if let Some(mixer) = holder.mixer.as_mut() {
        mixer.rerate(rate);
    }
    let (lost, me) = (lost.clone(), me.clone());
    // A device gone, or the default stream no longer the default's.
    let on_error = move |e: cpal::Error| {
        if matches!(
            e.kind(),
            ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated
        ) {
            lost.store(true, Ordering::Release);
            me.unpark();
        }
    };
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config, holder, on_error),
        SampleFormat::I16 => build::<i16>(&device, config, holder, on_error),
        SampleFormat::U16 => build::<u16>(&device, config, holder, on_error),
        SampleFormat::I32 => build::<i32>(&device, config, holder, on_error),
        other => {
            return Err(format!(
                "the sound output's samples ({other}) aren't supported"
            ));
        }
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, rate))
}

/// A stream of samples of type `T`, mixed as floats by the mixer in
/// `holder`.
fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    mut holder: Holder,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream, String> {
    let channels = usize::from(config.channels.max(1));
    let rate = config.sample_rate;
    let mut scratch = vec![0.0f32; SCRATCH - SCRATCH % channels];
    let callback = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
        let Some(mixer) = holder.mixer.as_mut() else {
            return;
        };
        for chunk in data.chunks_mut(scratch.len()) {
            let mixed = &mut scratch[..chunk.len()];
            mixer.period(mixed, channels, rate);
            for (d, s) in chunk.iter_mut().zip(mixed.iter()) {
                *d = T::from_sample(*s);
            }
        }
    };
    device
        .build_output_stream(config, callback, on_error, None)
        .map_err(|e| e.to_string())
}
