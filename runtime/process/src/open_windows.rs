// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.open` on Windows (spec 14.30): the shell's `ShellExecuteW` with
//! the default verb, as Explorer opens a file or link. It starts the
//! program the person chose; the call is in `unsafe`, with its `SAFETY:`
//! comment. Never called by a test: it would open a real program.
#![allow(unsafe_code)]

use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Hands `target` (a link, or a full path) to the shell.
pub(super) fn open(target: &str) -> Result<(), String> {
    let wide: Vec<u16> = target.encode_utf16().chain([0]).collect();
    let null = std::ptr::null();
    // SAFETY: `wide` is UTF-16 ended by a 0 (`refused` turned away a NUL
    // inside), and lives across the call, which only reads it. The null
    // pointers are what the call takes as no owner window, the default
    // verb, no parameters and the current folder.
    let got = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            null,
            wide.as_ptr(),
            null,
            null,
            SW_SHOWNORMAL,
        )
    };
    // More than 32 is success; less is one of the call's own errors.
    match got as isize {
        33.. => Ok(()),
        2 | 3 => Err("there is no such file".to_string()),
        5 => Err("Windows refused to open it".to_string()),
        31 => Err("no program opens this kind of file".to_string()),
        code => Err(format!("Windows couldn't open it (error {code})")),
    }
}
