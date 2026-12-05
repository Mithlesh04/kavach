// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Colors in the Windows console (spec 14.13): it turns escape codes into
//! colors only in its virtual terminal mode, which it leaves off for
//! older programs. `kavach` and every built program turn the mode on when
//! they start; where the console can't (its legacy mode), `io.colors()`
//! is `false`. Other systems' terminals need nothing.

/// Turns on the virtual terminal mode of standard output and standard
/// error, when they are a Windows console.
pub fn show_colors() {
    #[cfg(windows)]
    os::show_colors();
}

#[cfg(windows)]
mod os {
    use windows_sys::Win32::System::Console::{
        CONSOLE_MODE, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetStdHandle,
        STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode,
    };

    pub(super) fn show_colors() {
        if !turn_on(STD_OUTPUT_HANDLE) {
            kavach_runtime_core::log::no_colors_in_console();
        }
        let _ = turn_on(STD_ERROR_HANDLE);
    }

    /// Whether `which` shows escape codes as colors now: `true` when it
    /// isn't a console, as a file or a pipe never shows colors anyway.
    fn turn_on(which: STD_HANDLE) -> bool {
        // SAFETY: `GetStdHandle` takes any of the standard handles' numbers.
        let handle = unsafe { GetStdHandle(which) };
        let mut mode: CONSOLE_MODE = 0;
        // SAFETY: `mode` is a place for the answer; a handle that isn't a
        // console's, or none, makes the call fail, changing nothing.
        if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
            return true;
        }
        if mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0 {
            return true;
        }
        // SAFETY: `handle` is a console's, as `GetConsoleMode` said; a
        // console that can't take the mode makes the call fail.
        unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0 }
    }
}
