// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The speakers (decision 0114): one output for the whole program,
//! opened at the first `play` on a thread of its own, the system's
//! default until `use_output` moves it (spec 14.27). On Linux that
//! thread is the audio thread: it mixes a period at a time and writes it
//! to ALSA, which is loaded only then (`out_alsa.rs`, decision 0151).
//! Elsewhere it keeps the `cpal` stream, whose callback mixes on the
//! real-time thread (`out_cpal.rs`). Either way, new voices reach the
//! mixer through a bounded channel it only polls, and finished ones go
//! back through another, so the audio thread never allocates, locks or
//! waits on the program. Any number of voices play: before the mixer's
//! list of voices would fill, the program's side hands it a longer one,
//! made there, and the old one comes back to be freed (spec 14.27).
//!
//! Moving to another output, asked for or because the one in use went
//! away, keeps the mixer: its voices, and its clock, rescaled when the
//! new output's rate is another.

use crate::devices::SoundDevice;
use crate::mixer::Voice;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, TrySendError, channel, sync_channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
#[path = "out_alsa.rs"]
pub(crate) mod system;
#[cfg(not(target_os = "linux"))]
#[path = "out_cpal.rs"]
pub(crate) mod system;

/// The voices the mixer's first list has room for.
pub(crate) const FIRST_ROOM: usize = 256;

/// What may wait in the channel to the mixer at once; past that, handing
/// waits for the mixer's next period.
const WAITING: usize = 1024;

/// How long handing waits for a mixer that takes nothing, before saying
/// the output stopped.
const PATIENCE: Duration = Duration::from_secs(2);

/// How long `use_output` waits for the output thread's answer.
const ANSWER: Duration = Duration::from_secs(10);

/// What goes to the mixer and back: a voice, or a list of voices (a
/// longer one to the mixer, its old one back).
pub(crate) enum Handed {
    Voice(Voice),
    List(Vec<Voice>),
}

/// The mixer's clock: the frame it makes next, at the output's `rate`,
/// which is 0 while a move to another output rescales the frame.
#[derive(Default)]
pub(crate) struct Clock {
    pub(crate) frame: AtomicU64,
    pub(crate) rate: AtomicU32,
}

impl Clock {
    /// The frame and the rate, read together.
    fn read(&self) -> (u64, u32) {
        loop {
            let rate = self.rate.load(Ordering::Acquire);
            let frame = self.frame.load(Ordering::Acquire);
            if rate != 0 && self.rate.load(Ordering::Acquire) == rate {
                return (frame, rate);
            }
            std::thread::yield_now();
        }
    }
}

/// A move to another output: where to (`None`, the system's default),
/// and where the answer goes.
pub(crate) struct Ask {
    pub(crate) to: Option<SoundDevice>,
    pub(crate) answer: Sender<Result<(), String>>,
}

/// The open output: where new voices go, where finished ones come back
/// to be freed off the real-time thread, the mixer's clock, and where
/// moves to another output are asked for.
pub(crate) struct Output {
    add: SyncSender<Handed>,
    pub(crate) freed: Mutex<Receiver<Handed>>,
    clock: Arc<Clock>,
    asks: Mutex<Sender<Ask>>,
    thread: std::thread::Thread,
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

    /// The frame of the mixer's clock it makes next, and the output's
    /// rate it counts at.
    pub(crate) fn clock(&self) -> (u64, u32) {
        self.clock.read()
    }

    /// Moves all sound to `to` (`None`: the system's default), waiting
    /// until it plays there; or why it can't, the sound staying where it
    /// was.
    pub(crate) fn switch(&self, to: Option<SoundDevice>) -> Result<(), String> {
        let (answer, wait) = channel();
        let asks = self.asks.lock().map_err(|e| e.to_string())?;
        asks.send(Ask { to, answer })
            .map_err(|_| "the sound output stopped".to_string())?;
        drop(asks);
        self.thread.unpark();
        wait.recv_timeout(ANSWER)
            .map_err(|_| "the sound output didn't answer".to_string())?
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
    let (asks, asked) = channel::<Ask>();
    let (ready, wait) = channel();
    let clock = Arc::new(Clock::default());
    let ticks = clock.clone();
    crate::resample::warm();
    let thread = std::thread::Builder::new()
        .name("kavach-audio".into())
        .spawn(move || system::play(Mixer::new(handed, to_free, ticks), asked, ready))
        .map_err(|e| e.to_string())?;
    wait.recv().map_err(|e| e.to_string())??;
    Ok(Output {
        add,
        freed: Mutex::new(freed),
        clock,
        asks: Mutex::new(asks),
        thread: thread.thread().clone(),
    })
}

/// The audio thread's side: the voices playing, what comes from the
/// program and goes back, and the clock.
pub(crate) struct Mixer {
    pub(crate) voices: Vec<Voice>,
    handed: Receiver<Handed>,
    to_free: SyncSender<Handed>,
    clock: Arc<Clock>,
}

impl Mixer {
    pub(crate) fn new(
        handed: Receiver<Handed>,
        to_free: SyncSender<Handed>,
        clock: Arc<Clock>,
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
        let from = self.clock.frame.load(Ordering::Relaxed);
        let to_free = &self.to_free;
        crate::mixer::mix(out, channels, rate, from, &mut self.voices, &mut |v| {
            // Freed on the program's side; if that is full, here.
            let _ = to_free.try_send(Handed::Voice(v));
        });
        let frames = (out.len() / channels.max(1)) as u64;
        self.clock.frame.store(from + frames, Ordering::Release);
    }

    /// Readies the mixer for an output of `rate`, off the real-time
    /// thread: the clock and the frames voices start at count the old
    /// output's frames, so they are rescaled, never back, and the sound
    /// clock (spec 14.27) goes on. A voice handed while this runs may
    /// start a little off its frame.
    pub(crate) fn rerate(&mut self, rate: u32) {
        let old = self.clock.rate.load(Ordering::Acquire);
        if old == rate || old == 0 {
            self.clock.rate.store(rate, Ordering::Release);
            return;
        }
        self.take_new();
        let scale = |f: u64| {
            let f = (u128::from(f) * u128::from(rate)).div_ceil(u128::from(old));
            f.min(u128::from(u64::MAX)) as u64
        };
        self.clock.rate.store(0, Ordering::Release);
        for v in &mut self.voices {
            v.start = scale(v.start);
        }
        let frame = self.clock.frame.load(Ordering::Acquire);
        self.clock.frame.store(scale(frame), Ordering::Release);
        self.clock.rate.store(rate, Ordering::Release);
    }
}
