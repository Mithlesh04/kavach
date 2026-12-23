// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An error nobody reads is not lost (spec 9.1, decision 0075): when the
//! last holder of a task that failed lets it go and no `.wait()` read its
//! error, the error is printed to standard error, with where the task was
//! spawned. The program goes on. An event run again after a restart was
//! spawned by no line of the program: its error says which event it is
//! (spec 8.6). On a stop (Ctrl+C), the stop's hooks print the errors
//! nobody read, as native code does: the text each had when its task
//! failed, kept then, in the order the tasks failed.

use crate::baton::Baton;
use crate::tasks::TaskHandle;
use crate::value::Flow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// What a task's handle needs to tell of an error nobody read.
#[derive(Default)]
pub(crate) struct Unread {
    /// A `.wait()` got the result.
    pub(crate) read: AtomicBool,
    /// The task was cancelled: its "error" is no error (spec 9.6).
    pub(crate) cancelled: AtomicBool,
    /// `cancel()` was called on it before it ended: `.wait()` then fails
    /// with "the task was cancelled", even if it ended before it stopped
    /// (spec 9.6).
    pub(crate) called_off: AtomicBool,
    /// Set when the function that spawned it returns: a `Task` handed out
    /// of it was cancelled then, so `.wait()` fails, unless a `.wait()`
    /// had already got its result (spec 9.2, 9.6).
    pub(crate) returned: Option<Arc<AtomicBool>>,
    /// Whether the first `.wait()` after it ended failed for that reason:
    /// every later one, in any task, does as the first did.
    pub(crate) refused: OnceLock<bool>,
    /// A `Tasks` took it over (spec 9.2): the function that spawned it
    /// returning doesn't cancel it.
    pub(crate) adopted: AtomicBool,
    /// Where it was spawned: `main.kav:6`.
    pub(crate) at: String,
    /// The event it runs again after a restart: `event #17 of request`.
    pub(crate) event: Option<String>,
    /// Where the program's standard error goes, and whether it is shown
    /// as it comes; none without tasks (then straight to the terminal).
    pub(crate) sink: Option<(Arc<Mutex<String>>, bool)>,
    /// The error's text, kept on the task's thread when it failed: a
    /// stop's hooks show it, as the error's values can't leave that
    /// thread (`note_failed`).
    pub(crate) text: OnceLock<String>,
}

/// The tasks that failed, in the order they failed, for a stop's hooks.
static FAILED: Mutex<Vec<Weak<Unread>>> = Mutex::new(Vec::new());

/// Task `u` failed with error `e`, its result for good: its text is kept
/// for a stop's hooks (`show_on_stop`).
pub(crate) fn note_failed(u: &Arc<Unread>, e: &crate::value::Value<'_>) {
    let _ = u.text.set(e.reported());
    let mut failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
    failed.retain(|w| w.strong_count() > 0);
    failed.push(Arc::downgrade(u));
}

/// A stop (Ctrl+C) ends the program: each error nobody read is printed
/// to standard error, with the text kept when its task failed. The
/// tasks' threads may still run, so this reads none of their values.
pub(crate) fn show_on_stop() {
    let failed = std::mem::take(&mut *FAILED.lock().unwrap_or_else(|e| e.into_inner()));
    for u in failed.iter().filter_map(Weak::upgrade) {
        let Some(text) = u.text.get() else { continue };
        if u.cancelled.load(Ordering::Relaxed) || u.read.swap(true, Ordering::Relaxed) {
            continue;
        }
        eprint!("{}", line(&u, text));
    }
}

/// The line for error `error` of task `u`, which nobody read.
fn line(u: &Unread, error: &str) -> String {
    match &u.event {
        Some(event) => replay_error(event, error),
        None => format!(
            "error in a task nobody waited for: {error} (spawned at {})\n",
            u.at
        ),
    }
}

/// The line for an error nobody read of an event run again after a restart.
pub(crate) fn replay_error(event: &str, error: &str) -> String {
    format!("error in an event run again after a restart: {event}: {error}\n")
}

impl Drop for TaskHandle<'_> {
    fn drop(&mut self) {
        // Its result holds values: only a thread holding the turn may
        // let them go (`Baton`).
        debug_assert!(
            !crate::baton::turn_given_up(),
            "a task's handle was let go of after its thread gave up the turn"
        );
        let u = &self.unread;
        // `swap`: a stop's hooks may print it at the same time.
        if u.cancelled.load(Ordering::Relaxed) || u.read.swap(true, Ordering::Relaxed) {
            return;
        }
        let result = self.result.lock().unwrap_or_else(|e| e.into_inner());
        let Some(Baton(Err(Flow::Fail(e)))) = result.as_ref() else {
            return;
        };
        let line = line(u, &e.reported());
        match &u.sink {
            Some((err, false)) => err
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push_str(&line),
            _ => eprint!("{line}"),
        }
    }
}
