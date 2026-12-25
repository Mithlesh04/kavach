// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The controls of a running agent at each of its calls (spec 8.11,
//! decision 0321): the orders kept in its folder go to its audit log; a
//! stopped handle or a cancelled event refuses the call; a pause makes it
//! wait. The files are `journal/controls.rs`'s.

use super::approvals::Step;
use super::{Check, Guard};
use crate::journal::controls;
use std::sync::atomic::{AtomicBool, Ordering};

/// A handle's own controls: stopped, and paused when the agent has no
/// folder to keep a pause in.
#[derive(Debug, Default)]
pub struct Control {
    stopped: AtomicBool,
    paused: AtomicBool,
}

impl Guard {
    /// The agent's journal, whose folder keeps the controls.
    fn control_journal(&self) -> Option<std::path::PathBuf> {
        self.folder().map(|f| f.join("journal"))
    }

    /// Writes the orders given since, to the audit log (8.11).
    pub fn note_orders(&self) {
        if let Some(dir) = self.folder() {
            for line in controls::take_orders(&dir) {
                let _ = self.note(&line);
            }
        }
    }

    /// Before step 4 of call `c`, whose key is `key`: what the controls
    /// decide, if anything.
    pub(super) fn controlled(&self, c: &mut Check, key: Option<&str>) -> Option<Step> {
        // Read before the orders are noted: a resume is an order first,
        // so a call that finds no pause has noted who lifted it.
        let paused = self.control.paused.load(Ordering::Relaxed)
            || (self.control_journal()).is_some_and(|j| controls::paused(&j).is_some());
        self.note_orders();
        let name = &self.settings.name;
        let cancelled = (self.folder().zip(key))
            .and_then(|(dir, key)| controls::cancelled(&dir, controls::number_of(name, key)?));
        let stopped =
            (self.control.stopped.load(Ordering::Relaxed)).then(|| format!("{name} was stopped"));
        if let Some(why) = stopped.or(cancelled) {
            c.needed = None;
            c.later.clear();
            c.notes.push(why.clone());
            c.refused = Some(why);
            return Some(Step::Done(true));
        }
        paused.then_some(Step::Wait)
    }

    /// `bot.pause()` (`on`) or `bot.resume()`, by `by`.
    pub fn pause(&self, on: bool, by: &str) {
        match self.control_journal() {
            Some(j) => {
                let _ = controls::pause(&j, on, by, "");
                self.note_orders();
            }
            None => {
                self.control.paused.store(on, Ordering::Relaxed);
                let done = if on { "paused" } else { "resumed" };
                let _ = self.note(&format!("control: {done} by {by}"));
            }
        }
    }

    /// `bot.stop()`: this handle's events stop at their next call.
    pub fn stop(&self, by: &str) {
        self.control.stopped.store(true, Ordering::Relaxed);
        let _ = self.note(&format!("control: stopped by {by}"));
    }

    /// Whether `bot.stop()` was called on this handle.
    pub fn is_stopped(&self) -> bool {
        self.control.stopped.load(Ordering::Relaxed)
    }
}
