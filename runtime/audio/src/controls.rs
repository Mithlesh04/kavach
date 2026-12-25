// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A voice's controls (spec 14.27): what the program changes while it
//! plays, as atomics the mixer reads without waiting, and its volume as
//! the mixer plays it, moving frame by frame on a ramp.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// No seek asked for (`Controls::seek`).
const NO_SEEK: u64 = u64::MAX;

/// No jump asked for (`Controls::jump`): a float that isn't a number.
const NO_JUMP: u32 = 0x7FC0_0000;

/// What the program changes in a playing voice, whether it is done, and
/// where it is.
#[derive(Debug)]
pub struct Controls {
    /// The volume asked for, reached over `ramp` seconds; `changes`
    /// counts each ask, so the mixer takes each once. `jump` is a volume
    /// `set_volume` asked for, from which a ramp asked after it starts.
    volume: AtomicU32,
    ramp: AtomicU64,
    changes: AtomicU32,
    jump: AtomicU32,
    pan: AtomicU32,
    pub(crate) stop: AtomicBool,
    pub(crate) done: AtomicBool,
    /// Milliseconds from the sound's start to move to, or `NO_SEEK`: the
    /// mixer takes it for a sound, a stream's decoder thread for a stream.
    seek: AtomicU64,
    /// Milliseconds from the sound's start, as a float's bits.
    position: AtomicU64,
    /// Where the sound ends, in milliseconds from its start, and whether
    /// it is looped; unset for a stream whose file doesn't say its length.
    end: OnceLock<(f64, bool)>,
}

impl Controls {
    pub(crate) fn new(volume: f32, pan: f32) -> Self {
        Controls {
            volume: AtomicU32::new(volume.to_bits()),
            ramp: AtomicU64::new(0),
            changes: AtomicU32::new(0),
            jump: AtomicU32::new(NO_JUMP),
            pan: AtomicU32::new(pan.to_bits()),
            stop: AtomicBool::new(false),
            done: AtomicBool::new(false),
            seek: AtomicU64::new(NO_SEEK),
            position: AtomicU64::new(0),
            end: OnceLock::new(),
        }
    }

    /// Says the sound has `frames` frames at `rate` a second, set once
    /// before it plays, so a seek past its end is known at once.
    pub(crate) fn set_length(&self, frames: u64, rate: u32, looped: bool) {
        let end = frames as f64 * 1000.0 / f64::from(rate.max(1));
        let _ = self.end.set((end, looped));
    }

    /// Asks to move to `ms` milliseconds from the sound's start;
    /// `position_ms` says so at once. Past its end, a looped sound starts
    /// again and another ends, at once too (spec 14.27).
    pub(crate) fn seek_to(&self, ms: u64) {
        let ms = match self.end.get() {
            Some((end, true)) if ms as f64 >= *end => 0,
            Some((end, false)) if ms as f64 >= *end => {
                self.stop.store(true, Ordering::Relaxed);
                return;
            }
            _ => ms,
        };
        self.seek.store(ms.min(NO_SEEK - 1), Ordering::Release);
    }

    /// The move asked for, taken once. The position is there before the
    /// move is let go, so `position_ms` never shows the place left.
    pub(crate) fn take_seek(&self) -> Option<u64> {
        let mut ms = self.seek.load(Ordering::Acquire);
        while ms != NO_SEEK {
            self.set_position(ms as f64);
            let (taken, newer) = (Ordering::AcqRel, Ordering::Acquire);
            match self.seek.compare_exchange(ms, NO_SEEK, taken, newer) {
                Ok(_) => return Some(ms),
                Err(now) => ms = now,
            }
        }
        None
    }

    /// Where the voice is, in milliseconds from its sound's start: where
    /// it was asked to move, until that is taken. The mixer may be making
    /// a period from before the move, and say where that one ends.
    pub(crate) fn position_ms(&self) -> f64 {
        match self.seek.load(Ordering::Acquire) {
            NO_SEEK => f64::from_bits(self.position.load(Ordering::Relaxed)),
            ms => ms as f64,
        }
    }

    /// Whether the voice still plays: not ended, and not stopped or moved
    /// past its end, which are at once (spec 14.27), before the mixer lets
    /// it go.
    pub(crate) fn playing(&self) -> bool {
        !self.done.load(Ordering::Acquire) && !self.stop.load(Ordering::Relaxed)
    }

    /// Whether a seek is asked for and not yet taken.
    pub(crate) fn seeking(&self) -> bool {
        self.seek.load(Ordering::Relaxed) != NO_SEEK
    }

    pub(crate) fn set_position(&self, ms: f64) {
        self.position
            .store(ms.max(0.0).to_bits(), Ordering::Relaxed);
    }

    /// The volume from the next frame mixed on.
    pub(crate) fn set_volume(&self, v: f32) {
        self.jump
            .store(v.clamp(0.0, 4.0).to_bits(), Ordering::Relaxed);
        self.ramp_to(v, 0.0);
    }

    /// The volume moving in a straight line to `v` over `seconds`, from
    /// the next frame mixed (spec 14.27).
    pub(crate) fn ramp_to(&self, v: f32, seconds: f64) {
        self.volume
            .store(v.clamp(0.0, 4.0).to_bits(), Ordering::Relaxed);
        self.ramp
            .store(seconds.max(0.0).to_bits(), Ordering::Relaxed);
        self.changes.fetch_add(1, Ordering::Release);
    }

    pub(crate) fn set_pan(&self, p: f32) {
        self.pan
            .store(p.clamp(-1.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// What the volume is multiplied by on the left and the right: the
    /// far side lowered by pan.
    pub(crate) fn sides(&self) -> (f32, f32) {
        let p = f32::from_bits(self.pan.load(Ordering::Relaxed));
        ((1.0 - p).min(1.0), (1.0 + p).min(1.0))
    }
}

/// A voice's volume as the mixer plays it: where it is, and the ramp it
/// is on. Frame `i` of a ramp of `len` frames (from 1) is `from + (to -
/// from) * i / len`, so its last frame is `to` exactly.
#[derive(Debug)]
pub(crate) struct Gain {
    now: f32,
    from: f32,
    to: f32,
    len: u32,
    done: u32,
    /// The program's asks taken so far (`Controls::changes`).
    seen: u32,
}

impl Gain {
    /// At the volume `c` asks for, every ask so far taken.
    pub(crate) fn of(c: &Controls) -> Gain {
        let seen = c.changes.load(Ordering::Acquire);
        c.jump.store(NO_JUMP, Ordering::Relaxed);
        let now = f32::from_bits(c.volume.load(Ordering::Relaxed));
        Gain {
            now,
            from: now,
            to: now,
            len: 0,
            done: 0,
            seen,
        }
    }

    /// Takes a volume or ramp the program asked for since, if any: from
    /// where the volume is now, at `rate` frames a second.
    pub(crate) fn take(&mut self, c: &Controls, rate: u32) {
        let changes = c.changes.load(Ordering::Acquire);
        if changes == self.seen {
            return;
        }
        self.seen = changes;
        let jump = f32::from_bits(c.jump.swap(NO_JUMP, Ordering::Relaxed));
        if !jump.is_nan() {
            self.now = jump;
        }
        self.to = f32::from_bits(c.volume.load(Ordering::Relaxed));
        let seconds = f64::from_bits(c.ramp.load(Ordering::Relaxed));
        self.len = (seconds * f64::from(rate)).round().min(f64::from(u32::MAX)) as u32;
        (self.from, self.done) = (self.now, 0);
        if self.len == 0 {
            self.now = self.to;
        }
    }

    /// The volume of the next frame.
    #[inline]
    pub(crate) fn next(&mut self) -> f32 {
        if self.done < self.len {
            self.done += 1;
            self.now = if self.done == self.len {
                self.to
            } else {
                let part = f64::from(self.done) / f64::from(self.len);
                self.from + (self.to - self.from) * part as f32
            };
        }
        self.now
    }
}
