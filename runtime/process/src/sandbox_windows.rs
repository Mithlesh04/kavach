// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The plugin host's sandbox on Windows (decision 0219): the game starts
//! it inside one (`plugins_windows.rs`), so the host only makes sure it
//! is in an AppContainer, and refuses to run a plugin anywhere else.
#![allow(unsafe_code)]

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenIsAppContainer};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Whether this process runs in an AppContainer.
pub(super) fn process(_: u64) -> Result<(), String> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: the current process's pseudo handle needs no closing; the
    // token is ours, closed below.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(format!("its token: {}", std::io::Error::last_os_error()));
    }
    let (mut inside, mut size) = (0u32, 0u32);
    // SAFETY: `inside` is the 4-byte value this class fills; the token is
    // open, and closed once after.
    let ok = unsafe {
        let ok = GetTokenInformation(
            token,
            TokenIsAppContainer,
            std::ptr::from_mut(&mut inside).cast(),
            4,
            &mut size,
        );
        CloseHandle(token);
        ok
    };
    if ok == 0 || inside == 0 {
        return Err("it runs a plugin only in the sandbox its game starts it in".into());
    }
    Ok(())
}

/// Nothing more: the job and the AppContainer hold every thread.
pub(super) fn thread() -> Result<(), String> {
    Ok(())
}
