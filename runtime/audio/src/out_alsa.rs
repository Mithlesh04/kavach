// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The output on Linux (spec 14.27, decision 0151): this thread is the
//! audio thread. It mixes a period at a time and writes it to ALSA;
//! between periods it takes asks to move to another output, and when the
//! output in use goes away it moves to the system's default, tried once
//! a second, while voices go on and end on time, unheard.

use super::{Ask, Mixer};
use crate::alsa::{Format, Pcm, Sample};
use crate::devices::SoundDevice;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

/// The rate the mixer asks for.
const RATE: u32 = 48_000;

/// How often a lost output tries the system's default again.
const RETRY: Duration = Duration::from_secs(1);

/// An open output and the buffers its periods go through, all made
/// before its first period.
struct Open {
    pcm: Pcm,
    mixed: Vec<f32>,
    ints: Vec<i16>,
}

impl Open {
    /// Opens `to`, or the system's default for `None`, with its channels.
    fn new(to: Option<&SoundDevice>) -> Result<Open, String> {
        let (name, channels) = to.map_or(("default", 2), |d| (d.name.as_str(), d.channels));
        let pcm = Pcm::open(false, name, RATE, u32::from(channels))?;
        let mixed = vec![0.0f32; pcm.period * pcm.channels];
        let ints = match pcm.format {
            Format::I16 => vec![0i16; mixed.len()],
            Format::F32 => Vec::new(),
        };
        Ok(Open { pcm, mixed, ints })
    }

    /// Mixes the next period and writes it; an error once the device is
    /// gone.
    fn period(&mut self, mixer: &mut Mixer) -> Result<(), String> {
        let (channels, rate) = (self.pcm.channels, self.pcm.rate);
        mixer.period(&mut self.mixed, channels, rate);
        if matches!(channels, 6 | 8) {
            alsa_order(&mut self.mixed, channels);
        }
        match self.pcm.format {
            Format::F32 => self.pcm.write(&self.mixed),
            Format::I16 => {
                for (d, s) in self.ints.iter_mut().zip(self.mixed.iter()) {
                    *d = i16::from_f32(*s);
                }
                self.pcm.write(&self.ints)
            }
        }
    }

    /// How long one period plays.
    fn period_time(&self) -> Duration {
        Duration::from_secs_f64(self.pcm.period as f64 / f64::from(self.pcm.rate.max(1)))
    }
}

/// Frames of 5.1 or 7.1 in the mixer's order (front left and right,
/// centre, low-frequency, back left and right, sides) put in ALSA's
/// (front, back, centre, low-frequency, sides).
pub(crate) fn alsa_order(samples: &mut [f32], channels: usize) {
    for frame in samples.chunks_exact_mut(channels) {
        frame.swap(2, 4);
        frame.swap(3, 5);
    }
}

pub(super) fn play(mut mixer: Mixer, asks: Receiver<Ask>, ready: Sender<Result<u32, String>>) {
    let mut out = match Open::new(None) {
        Ok(out) => out,
        Err(why) => {
            let _ = ready.send(Err(why));
            return;
        }
    };
    mixer.rerate(out.pcm.rate);
    let _ = ready.send(Ok(out.pcm.rate));
    let (mut lost, mut tried) = (false, Instant::now());
    loop {
        while let Ok(ask) = asks.try_recv() {
            let answer = Open::new(ask.to.as_ref()).map(|new| {
                out = new;
                mixer.rerate(out.pcm.rate);
                lost = false;
            });
            let _ = ask.answer.send(answer);
        }
        if !lost {
            if out.period(&mut mixer).is_ok() {
                continue;
            }
            lost = true;
        } else {
            // Gone: the voices go on, unheard, while the system's
            // default is tried once a second.
            let (channels, rate) = (out.pcm.channels, out.pcm.rate);
            mixer.period(&mut out.mixed, channels, rate);
        }
        std::thread::sleep(out.period_time());
        if tried.elapsed() >= RETRY {
            tried = Instant::now();
            if let Ok(new) = Open::new(None) {
                out = new;
                mixer.rerate(out.pcm.rate);
                lost = false;
            }
        }
    }
}
