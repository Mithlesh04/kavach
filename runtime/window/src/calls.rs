// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The calls the interpreter and native code make (spec 14.22): each
//! sends a command to the event loop, and some wait for its answer.

use crate::{Command, Settings, hub, monitors, proxy, unknown};
use std::sync::{Arc, mpsc};
use winit::window::Window;

/// Calls `f` with window `n` on the event loop's thread, where every
/// system gives its handle, and gives back what `f` gives; `None` when
/// the window is closed or there is no event loop. `std.gpu` makes its
/// surface on the window here (spec 14.24); `f` must be quick, as the
/// window's events wait meanwhile.
pub fn with_window<R: Send + 'static>(
    n: i64,
    f: impl FnOnce(Arc<Window>) -> R + Send + 'static,
) -> Option<R> {
    let (reply, answer) = mpsc::channel();
    let run = Box::new(move |w: Option<Arc<Window>>| {
        let _ = reply.send(w.map(f));
    });
    proxy().ok()?.send_event(Command::Run(n, run)).ok()?;
    answer.recv().ok().flatten()
}

/// Runs `f` with window `n` on the event loop's thread, without waiting
/// for it; nothing once the window is closed. A menu at a place waits
/// there until it closes (spec 14.22.9).
#[cfg(windows)]
pub(crate) fn on_window(n: i64, f: impl FnOnce(Arc<Window>) + Send + 'static) {
    let run = Box::new(move |w: Option<Arc<Window>>| {
        if let Some(w) = w {
            f(w);
        }
    });
    if let Ok(p) = proxy() {
        let _ = p.send_event(Command::Run(n, run));
    }
}

/// Opens a window titled `title` with `settings`, as `std.window` gives
/// them (spec 14.22.3): its number, or why the system shows no windows
/// here.
pub fn open(title: &str, settings: &[i64]) -> Result<i64, String> {
    let (reply, answer) = mpsc::channel();
    let settings = Settings::from_numbers(settings);
    let command = Command::Open(title.to_string(), settings, reply);
    proxy()?
        .send_event(command)
        .map_err(|_| "the window event loop has stopped".to_string())?;
    answer.recv().map_err(|e| e.to_string())?
}

fn tell(command: Command) {
    if let Ok(p) = proxy() {
        let _ = p.send_event(command);
    }
}

pub fn set_title(n: i64, title: &str) {
    tell(Command::Title(n, title.to_string()));
}

pub fn set_fullscreen(n: i64, on: bool) {
    tell(Command::Fullscreen(n, on));
}

/// Makes change `which` to window `n`, with `values` (spec 14.22.3,
/// 14.22.6).
pub fn set(n: i64, which: i64, values: Vec<i64>) {
    tell(Command::Set(n, which, values));
}

/// What `info_id` asks of window `n` (spec 14.22.3): its position
/// (`which` 0), `(0, 0)` once it is closed; its handle (1), all 0 once
/// it is closed; or its state (2, spec 14.22.6), `Normal` once it is
/// closed.
pub fn info(n: i64, which: i64) -> Vec<i64> {
    let (reply, answer) = mpsc::channel();
    let asked = proxy().is_ok_and(|p| p.send_event(Command::Ask(n, which, reply)).is_ok());
    if asked {
        answer.recv().unwrap_or_else(|_| unknown(which))
    } else {
        unknown(which)
    }
}

/// The screens connected, the main one first, as `monitors::NUMBERS`
/// numbers each: the position, the size, the scale, 1 for the main one,
/// the work area and the refresh rate (spec 14.22.3). None where the
/// system shows no windows. Their names wait for `monitor_names`.
pub fn monitor_numbers() -> Vec<f64> {
    let (reply, answer) = mpsc::channel();
    let sent = proxy().is_ok_and(|p| p.send_event(Command::Monitors(reply)).is_ok());
    let all = if sent {
        answer.recv().unwrap_or_default()
    } else {
        Vec::new()
    };
    *monitors::names() = all.iter().map(|m| m.name.clone()).collect();
    all.iter().flat_map(|m| m.numbers).collect()
}

/// The names of the screens `monitor_numbers` read last.
pub fn monitor_names() -> Vec<String> {
    monitors::names().clone()
}

pub fn lock_cursor(n: i64, on: bool) {
    tell(Command::LockCursor(n, on));
}

/// Lets input methods compose text in window `n`, or not.
pub fn set_text_input(n: i64, on: bool) {
    tell(Command::TextInput(n, on));
}

/// The caret of window `n` is at `x`, `y`, `width` × `height` pixels.
pub fn set_caret(n: i64, area: [f64; 4]) {
    tell(Command::Caret(n, area));
}

/// Closes window `n`; closing it again does nothing. Its state goes at
/// once, before the event loop closes it, so `size()` right after is
/// `(0, 0)` and `poll()` gives nothing, in both modes (spec 14.22).
pub fn close(n: i64) {
    for k in hub().remove_with_owned(n) {
        tell(Command::Close(k));
    }
}
