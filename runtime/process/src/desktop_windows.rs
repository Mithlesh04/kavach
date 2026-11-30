// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop's preferences on Windows (spec 14.22.4, decision 0155):
//! the theme, the accent and the text scale from the current user's
//! registry, read with `KEY_READ`; high contrast and reduced motion from
//! `SystemParametersInfoW`, with `GET` actions only. Nothing is written.
//! Each `unsafe` call has its `SAFETY:` comment.
#![allow(unsafe_code)]

use super::{Preferences, from_abgr, text_scale};
use crate::registry::{HKEY_CURRENT_USER, number};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SystemParametersInfoW,
};

const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ACCENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const DWM: &str = r"Software\Microsoft\Windows\DWM";
const ACCESSIBILITY: &str = r"Software\Microsoft\Accessibility";

pub(super) fn read() -> Preferences {
    let user = |key: &str, name: &str| number(HKEY_CURRENT_USER, key, name);
    let defaults = Preferences::default();
    let accent = (user(ACCENT, "AccentColorMenu"))
        .or_else(|| user(DWM, "AccentColor"))
        .map_or(defaults.accent, from_abgr);
    Preferences {
        // 0 is dark; missing is light, as before Windows had a dark mode.
        dark: user(PERSONALIZE, "AppsUseLightTheme") == Some(0),
        accent,
        high_contrast: high_contrast(),
        reduced_motion: !animations_on(),
        text_scale: text_scale(user(ACCESSIBILITY, "TextScaleFactor")),
    }
}

/// Whether a high-contrast look is on.
fn high_contrast() -> bool {
    let size = std::mem::size_of::<HIGHCONTRASTW>() as u32;
    let mut hc = HIGHCONTRASTW {
        cbSize: size,
        dwFlags: 0,
        lpszDefaultScheme: std::ptr::null_mut(),
    };
    // SAFETY: a `GET` action, which only fills `hc`: a `HIGHCONTRASTW` of
    // `size` bytes, its size written in `cbSize` as the call asks. The
    // scheme's name it points to belongs to the system and is not read.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            size,
            (&mut hc as *mut HIGHCONTRASTW).cast(),
            0,
        )
    };
    ok != 0 && hc.dwFlags & HCF_HIGHCONTRASTON != 0
}

/// Whether the system shows animations in windows: off is the person's
/// "animation effects" turned off. On where it can't be read.
fn animations_on() -> bool {
    let mut on: i32 = 1;
    // SAFETY: a `GET` action, which only writes one `BOOL` into `on`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut on as *mut i32).cast(),
            0,
        )
    };
    ok == 0 || on != 0
}
