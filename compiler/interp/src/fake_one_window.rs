// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One fake window of `kavach test` (spec 11.5): what the program set,
//! and the events its own changes give, as a system gives them.

use super::*;

#[derive(Debug, Default)]
pub(super) struct FakeWindow {
    pub(super) size: (i64, i64),
    pub(super) before_fullscreen: Option<(i64, i64)>,
    pub(super) position: (i64, i64),
    pub(super) least: (i64, i64),
    pub(super) most: (i64, i64),
    pub(super) resizable: bool,
    /// Whether it is minimized, and whether maximized, which full screen
    /// and minimizing hide (spec 14.22.6).
    pub(super) minimized: bool,
    pub(super) maximized: bool,
    pub(super) owner: i64,
    pub(super) listening: bool,
    pub(super) closed: bool,
    /// `Closed` was given: no generated event comes after it.
    pub(super) ended: bool,
    /// Generated events still to come before `Closed`.
    pub(super) left: u64,
    /// What the window's own changes give, before anything else.
    pub(super) own: VecDeque<Raw>,
    /// The texts of the events taken last (`texts_id`).
    pub(super) texts: Vec<String>,
    /// Whether it got a GPU screen, or pixels (spec 14.22.5).
    pub(super) screen: bool,
    pub(super) pixels: bool,
    /// The tree screen readers would be told of, checked as a real
    /// window's is (spec 14.22.8).
    #[cfg(feature = "system")]
    pub(super) access: kavach_runtime_window::AccessTree,
}

impl FakeWindow {
    /// `size` kept within the smallest and largest size (0: no limit).
    pub(super) fn fit(&self, size: (i64, i64)) -> (i64, i64) {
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
    pub(super) fn resize(&mut self, size: (i64, i64)) {
        let size = self.fit(size);
        if size != self.size {
            self.size = size;
            let r = Raw::new(RESIZED, size.0 as f64, size.1 as f64, [0.0, 0.0], "");
            self.own.push_back(r);
        }
    }

    /// Fills the fake monitor, or gives back the size before.
    pub(super) fn fullscreen(&mut self, on: bool) {
        match (on, self.before_fullscreen) {
            (true, None) => {
                self.before_fullscreen = Some(self.size);
                self.resize((MONITOR[2] as i64, MONITOR[3] as i64));
            }
            (false, Some(size)) => {
                self.before_fullscreen = None;
                self.resize(size);
            }
            _ => {}
        }
    }

    /// Its state, numbered as `std.window`'s `WindowState` is: minimized
    /// first, then full screen, as `runtime/window` reads a system's.
    pub(super) fn state(&self) -> i64 {
        if self.minimized {
            1
        } else if self.before_fullscreen.is_some() {
            3
        } else if self.maximized {
            2
        } else {
            0
        }
    }

    /// Makes a change with `f`, at once, as Windows does, with the
    /// `StateChanged` that follows when the state changed (spec 14.22.6).
    pub(super) fn changing(&mut self, f: impl FnOnce(&mut FakeWindow)) {
        let before = self.state();
        f(self);
        let now = self.state();
        if now != before {
            let e = Raw::new(STATE_CHANGED, now as f64, 0.0, [0.0, 0.0], "");
            self.own.push_back(e);
        }
    }

    /// What an event from the case or the script says about the window
    /// now: a person resized, moved or minimized it.
    pub(super) fn follow(&mut self, e: &Raw) {
        match e.kind() {
            RESIZED => self.size = (e.numbers[1] as i64, e.numbers[2] as i64),
            MOVED => self.position = (e.numbers[1] as i64, e.numbers[2] as i64),
            STATE_CHANGED => {
                let state = e.numbers[1] as i64;
                (self.minimized, self.maximized) = (state == 1, state == 2);
                let before = self.before_fullscreen.unwrap_or(self.size);
                self.before_fullscreen = (state == 3).then_some(before);
            }
            CLOSED => self.ended = true,
            _ => {}
        }
    }
}
