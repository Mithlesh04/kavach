// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Keeping the screen awake (spec 14.30, `app.keep_awake`): while on, the
//! screen stays lit and the machine awake; the last call wins.
//!
//! On Windows a request belongs to the thread that made it, and a task
//! may move between threads, so one thread of its own, started at the
//! first `keep(true)`, makes every request, in the order asked. Linux
//! (the desktop portal's `Inhibit`, after D-Bus) and macOS do nothing
//! yet. The one `unsafe` call has its `SAFETY:` comment.

use std::sync::OnceLock;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

/// The thread that holds the request, once started.
static HOLDER: OnceLock<Option<Sender<bool>>> = OnceLock::new();

/// Keeps the screen awake while `on`; `false` lets the system's own
/// timers apply again. The program's end lets go of it too.
pub fn keep(on: bool) {
    if !cfg!(windows) || (!on && HOLDER.get().is_none()) {
        return;
    }
    let holder = HOLDER.get_or_init(|| start(system::request).ok().map(|(tx, _)| tx));
    if let Some(tx) = holder {
        let _ = tx.send(on);
    }
}

/// Starts a thread that passes each `on` sent to it to `request`, in
/// order, until every sender is gone.
fn start(
    mut request: impl FnMut(bool) + Send + 'static,
) -> std::io::Result<(Sender<bool>, JoinHandle<()>)> {
    let (tx, rx) = channel::<bool>();
    let thread = std::thread::Builder::new()
        .name("kavach-keep-awake".into())
        .spawn(move || {
            for on in rx {
                request(on);
            }
        })?;
    Ok((tx, thread))
}

#[cfg(windows)]
mod system {
    #![allow(unsafe_code)]

    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, EXECUTION_STATE,
        SetThreadExecutionState,
    };

    /// The flags of a request: while on, the display and the system are
    /// required until the next request (`ES_CONTINUOUS`); off, only
    /// `ES_CONTINUOUS`, which clears them.
    pub(super) fn flags(on: bool) -> EXECUTION_STATE {
        match on {
            true => ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED,
            false => ES_CONTINUOUS,
        }
    }

    /// Makes this thread's request.
    pub(super) fn request(on: bool) {
        // SAFETY: the call takes its flags by value and touches no memory
        // of ours; it only changes this thread's request.
        unsafe {
            SetThreadExecutionState(flags(on));
        }
    }
}

#[cfg(not(windows))]
mod system {
    /// Nothing yet on Linux and macOS (spec 14.30).
    pub(super) fn request(_on: bool) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// The thread makes each request, in the order asked, and ends once
    /// its sender is gone. A fake request: no test changes the machine.
    #[test]
    fn each_request_is_made_in_order_on_one_thread() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&seen);
        let (tx, thread) = start(move |on| {
            let name = std::thread::current().name().map(str::to_string);
            kept.lock().unwrap().push((on, name));
        })
        .unwrap();
        for on in [true, true, false, true, false] {
            tx.send(on).unwrap();
        }
        drop(tx);
        thread.join().unwrap();
        let seen = seen.lock().unwrap();
        let ons: Vec<bool> = seen.iter().map(|(on, _)| *on).collect();
        assert_eq!(ons, [true, true, false, true, false]);
        let holder = Some("kavach-keep-awake".to_string());
        assert!(seen.iter().all(|(_, name)| *name == holder));
    }

    /// On Windows, on sets the display and the system required, and off
    /// clears both, keeping only `ES_CONTINUOUS`, so the request lasts
    /// until the next one either way. The flags only: the real call is
    /// in `tools/cli/tests/app.rs`, run by hand.
    #[cfg(windows)]
    #[test]
    fn on_sets_the_display_and_system_flags_and_off_clears_them() {
        use windows_sys::Win32::System::Power::{
            ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
        };
        let on = system::flags(true);
        assert_eq!(on & ES_CONTINUOUS, ES_CONTINUOUS);
        assert_eq!(on & ES_DISPLAY_REQUIRED, ES_DISPLAY_REQUIRED);
        assert_eq!(on & ES_SYSTEM_REQUIRED, ES_SYSTEM_REQUIRED);
        assert_eq!(system::flags(false), ES_CONTINUOUS);
    }

    /// Turning it off before it was ever on starts no thread.
    #[test]
    fn off_first_starts_nothing() {
        keep(false);
        assert!(HOLDER.get().is_none());
    }
}
