// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fake windows of `kavach test` (spec 11.5, 11.8): windows that live
//! in memory and show nothing. What a setter sets, a getter reads back;
//! their events are generated from the case, and end in `Closed`, or are
//! the ones a `test` block scripts. Events are kept as the runtime gives
//! them (`kavach_runtime_window`): a kind and four numbers, and a text,
//! which `std.window` turns into `Event`s.

// A build without windows (decision 0170) keeps the fakes `kavach test`
// is given, but has no `std.window` to read them.
#![cfg_attr(not(feature = "system"), allow(dead_code))]

use std::collections::{BTreeMap, VecDeque};

/// Fake screens and frames of `std.gpu` are numbered from here, apart
/// from the real ones (a canvas's) that the same case may have.
pub(crate) const FAKE_BASE: i64 = 1 << 40;

/// The one fake monitor: where it is, its size, its scale, and that it
/// is the main one.
pub(crate) const MONITOR: [f64; 6] = [0.0, 0.0, 1920.0, 1080.0, 1.0, 1.0];

/// The preferences a `test` block's fake gives (spec 11.5): light,
/// Windows' default blue, no high contrast, no reduced motion, text at
/// scale 1, as `kavach_runtime_process::desktop` numbers them.
pub(crate) const PREFERENCES: [f64; 7] = [0.0, 0.0, 0.47, 0.84, 0.0, 0.0, 1.0];

/// At most this many generated events come before `Closed`.
const MOST_EVENTS: u64 = 24;

/// One event, as the runtime numbers it (`event_of` in `std.window`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Raw {
    pub(crate) numbers: [f64; 5],
    pub(crate) text: String,
}

impl Raw {
    pub(crate) fn new(kind: u8, a: f64, b: f64, more: [f64; 2], text: &str) -> Raw {
        let numbers = [f64::from(kind), a, b, more[0], more[1]];
        let text = text.to_string();
        Raw { numbers, text }
    }

    fn of(kind: u8) -> Raw {
        Raw::new(kind, 0.0, 0.0, [0.0, 0.0], "")
    }

    fn kind(&self) -> u8 {
        self.numbers[0] as u8
    }

    /// Keys, the mouse, text and pads: they come only after
    /// `listen_input()` (spec 14.22).
    fn is_input(&self) -> bool {
        matches!(self.kind(), KEY..=TOUCH | ENTERED..=COMPOSING)
    }
}

const CLOSED: u8 = 0;
const RESIZED: u8 = 1;
const FOCUSED: u8 = 3;
const KEY: u8 = 4;
const TEXT: u8 = 5;
const MOUSE_MOVED: u8 = 6;
const BUTTON: u8 = 7;
const WHEEL: u8 = 8;
const MOTION: u8 = 9;
const PAD_BUTTON: u8 = 12;
const TOUCH: u8 = 14;
const REDRAW: u8 = 15;
const WOKEN: u8 = 16;
const ENTERED: u8 = 17;
const LEFT: u8 = 18;
const COMPOSING: u8 = 19;
const MOVED: u8 = 20;
const DROPPED: u8 = 22;
const PREFERENCES_CHANGED: u8 = 24;

#[derive(Debug, Default)]
struct FakeWindow {
    size: (i64, i64),
    before_fullscreen: Option<(i64, i64)>,
    position: (i64, i64),
    least: (i64, i64),
    most: (i64, i64),
    resizable: bool,
    owner: i64,
    listening: bool,
    closed: bool,
    /// `Closed` was given: no generated event comes after it.
    ended: bool,
    /// Generated events still to come before `Closed`.
    left: u64,
    /// What the window's own changes give, before anything else.
    own: VecDeque<Raw>,
    /// The texts of the events taken last (`texts_id`).
    texts: Vec<String>,
    /// Whether it got a GPU screen, or pixels (spec 14.22.5).
    screen: bool,
    pixels: bool,
}

impl FakeWindow {
    /// `size` kept within the smallest and largest size (0: no limit).
    fn fit(&self, size: (i64, i64)) -> (i64, i64) {
        let side = |v: i64, least: i64, most: i64| {
            let v = v.max(least).max(1);
            if most > 0 { v.min(most) } else { v }
        };
        (
            side(size.0, self.least.0, self.most.0),
            side(size.1, self.least.1, self.most.1),
        )
    }

    /// Sets the size, with the `Resized` that follows when it changed.
    fn resize(&mut self, size: (i64, i64)) {
        let size = self.fit(size);
        if size != self.size {
            self.size = size;
            let r = Raw::new(RESIZED, size.0 as f64, size.1 as f64, [0.0, 0.0], "");
            self.own.push_back(r);
        }
    }

    /// What an event given to the program says about the window now.
    fn follow(&mut self, e: &Raw) {
        match e.kind() {
            RESIZED => self.size = (e.numbers[1] as i64, e.numbers[2] as i64),
            MOVED => self.position = (e.numbers[1] as i64, e.numbers[2] as i64),
            CLOSED => self.ended = true,
            _ => {}
        }
    }
}

/// The case's windows.
#[derive(Debug)]
pub(crate) struct Windows {
    rng: u64,
    windows: BTreeMap<i64, FakeWindow>,
    /// A `test` block's events (11.8): `None` generates them.
    script: Option<VecDeque<Raw>>,
    /// The window the script goes to: the first one opened.
    scripted: Option<i64>,
    /// Fake screens and frames made so far.
    made: i64,
    /// The case's gamepads, decided at the first look: twelve numbers and
    /// a name each.
    pads: Option<(Vec<f64>, Vec<String>)>,
    /// The case's desktop preferences, decided at the first look and
    /// again at each generated `PreferencesChanged` (spec 14.22.4).
    preferences: Option<[f64; 7]>,
}

impl Windows {
    /// A generated test's windows, their events from `seed`.
    pub(crate) fn generated(seed: u64) -> Windows {
        Windows {
            rng: seed ^ 0x57_1D_0F_FA_CE,
            windows: BTreeMap::new(),
            script: None,
            scripted: None,
            made: 0,
            pads: None,
            preferences: None,
        }
    }

    /// A `test` block's windows: `events` to the first one, and no pad.
    pub(crate) fn scripted(events: Vec<Raw>) -> Windows {
        Windows {
            script: Some(events.into()),
            pads: Some((Vec::new(), Vec::new())),
            preferences: Some(PREFERENCES),
            ..Windows::generated(1)
        }
    }

    /// `window.open_id`: `ints` are the width, height, flags, position,
    /// smallest and largest size, and owner, as `std.window` gives them.
    pub(crate) fn open(&mut self, ints: &[i64]) -> i64 {
        let at = |k: usize| ints.get(k).copied().unwrap_or(0);
        let n = self.windows.keys().last().copied().unwrap_or(0) + 1;
        let left = self.pick(MOST_EVENTS + 1);
        let mut w = FakeWindow {
            position: if at(2) & 16 != 0 {
                (at(3), at(4))
            } else {
                (0, 0)
            },
            least: (at(5), at(6)),
            most: (at(7), at(8)),
            resizable: at(2) & 1 != 0,
            owner: at(9),
            left,
            ..FakeWindow::default()
        };
        w.size = w.fit((at(0), at(1)));
        self.windows.insert(n, w);
        self.scripted.get_or_insert(n);
        n
    }

    /// The events that came to window `n`: at least one when `wait`,
    /// until `Closed` came; none once it is closed.
    pub(crate) fn events(&mut self, n: i64, wait: bool) -> Vec<Raw> {
        let mut out = Vec::new();
        let Some(w) = self.windows.get_mut(&n) else {
            return out;
        };
        if w.closed {
            w.texts.clear();
            return out;
        }
        out.extend(w.own.drain(..));
        if let Some(script) = self.script.as_mut() {
            if self.scripted == Some(n) {
                // Input before `listen_input()` is lost, as on a system.
                while let Some(e) = script.pop_front() {
                    if w.listening || !e.is_input() {
                        out.push(e);
                        break;
                    }
                }
            }
        } else {
            let count = if wait { 1 + self.pick(3) } else { self.pick(4) };
            for _ in 0..count {
                let w = &self.windows[&n];
                if w.ended {
                    break;
                }
                if w.left == 0 {
                    out.push(Raw::of(CLOSED));
                    break;
                }
                let e = self.generate(n);
                let w = self.windows.get_mut(&n).expect("open");
                w.left -= 1;
                out.push(e);
            }
        }
        let w = self.windows.get_mut(&n).expect("open");
        for e in &out {
            w.follow(e);
        }
        w.texts = out.iter().map(|e| e.text.clone()).collect();
        out
    }

    /// The texts of the events window `n` gave last.
    pub(crate) fn texts(&self, n: i64) -> Vec<String> {
        self.windows
            .get(&n)
            .map(|w| w.texts.clone())
            .unwrap_or_default()
    }

    /// The inside of window `n`; `(0, 0)` once it is closed.
    pub(crate) fn size(&self, n: i64) -> (i64, i64) {
        match self.windows.get(&n) {
            Some(w) if !w.closed => w.size,
            _ => (0, 0),
        }
    }

    /// Whether window `n` is open.
    pub(crate) fn is_open(&self, n: i64) -> bool {
        self.windows.get(&n).is_some_and(|w| !w.closed)
    }

    /// `window.set_id`: setting `what` (as `std.window` numbers them).
    pub(crate) fn set(&mut self, n: i64, what: i64, ints: &[i64]) {
        let at = |k: usize| ints.get(k).copied().unwrap_or(0);
        let Some(w) = self.windows.get_mut(&n).filter(|w| !w.closed) else {
            return;
        };
        match what {
            0 => {
                w.position = (at(0), at(1));
                let m = Raw::new(MOVED, at(0) as f64, at(1) as f64, [0.0, 0.0], "");
                w.own.push_back(m);
            }
            1 => w.resize((at(0), at(1))),
            2 | 3 => {
                if what == 2 {
                    w.least = (at(0), at(1));
                } else {
                    w.most = (at(0), at(1));
                }
                w.resize(w.size);
            }
            4 => w.resizable = at(0) != 0,
            // Its border, the pointer's shape and its place above others
            // show nothing here; a drag or resize by the system follows no
            // real pointer.
            _ => {}
        }
    }

    /// `window.info_id`: where it is (0), or its native handle (1),
    /// which a fake window has none of.
    pub(crate) fn info(&self, n: i64, what: i64) -> Vec<i64> {
        match (what, self.windows.get(&n)) {
            (0, Some(w)) if !w.closed => vec![w.position.0, w.position.1],
            (0, _) => vec![0, 0],
            _ => vec![0, 0, 0],
        }
    }

    /// Fills the fake monitor, or gives back the size before.
    pub(crate) fn set_fullscreen(&mut self, n: i64, on: bool) {
        let Some(w) = self.windows.get_mut(&n).filter(|w| !w.closed) else {
            return;
        };
        match (on, w.before_fullscreen) {
            (true, None) => {
                w.before_fullscreen = Some(w.size);
                w.resize((MONITOR[2] as i64, MONITOR[3] as i64));
            }
            (false, Some(size)) => {
                w.before_fullscreen = None;
                w.resize(size);
            }
            _ => {}
        }
    }

    /// From now on, input events come to window `n`.
    pub(crate) fn listen(&mut self, n: i64) {
        if let Some(w) = self.windows.get_mut(&n) {
            w.listening = true;
        }
    }

    /// A `Woken` comes next; several wakes before it give one.
    pub(crate) fn wake(&mut self, n: i64) {
        if let Some(w) = self.windows.get_mut(&n).filter(|w| !w.closed)
            && !w.own.iter().any(|e| e.kind() == WOKEN)
        {
            w.own.push_back(Raw::of(WOKEN));
        }
    }

    /// Closes window `n`, and the windows it owns.
    pub(crate) fn close(&mut self, n: i64) {
        if let Some(w) = self.windows.get_mut(&n) {
            w.closed = true;
        }
        let owned: Vec<i64> = (self.windows.iter())
            .filter(|(_, w)| w.owner == n && !w.closed)
            .map(|(k, _)| *k)
            .collect();
        owned.into_iter().for_each(|k| self.close(k));
    }

    /// Window `n` is drawn with `pixels`, or by a GPU screen: `false`
    /// when it was drawn the other way, which is a panic (spec 14.22.5).
    pub(crate) fn draw_by(&mut self, n: i64, pixels: bool) -> bool {
        let Some(w) = self.windows.get_mut(&n) else {
            return true;
        };
        if (pixels && w.screen) || (!pixels && w.pixels) {
            return false;
        }
        if pixels {
            w.pixels = true;
        } else {
            w.screen = true;
        }
        true
    }

    /// The number of a new fake screen or frame.
    pub(crate) fn made(&mut self) -> i64 {
        self.made += 1;
        FAKE_BASE + self.made
    }
}

#[path = "fake_events.rs"]
mod fake_events;

#[cfg(test)]
#[path = "fake_window_tests.rs"]
mod tests;
