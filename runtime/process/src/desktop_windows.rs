// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop's preferences on Windows (spec 14.22.4, decision 0155):
//! the theme, the accent and the text scale from the current user's
//! registry, read with `KEY_READ`; high contrast, reduced motion, the
//! wheel's step and the message boxes' font (spec 14.31.2) from
//! `SystemParametersInfoW` and `SystemParametersInfoForDpi`, with `GET`
//! actions only; the caret's blink and the double click from calls that
//! only give a number. Nothing is written. Each `unsafe` call has its
//! `SAFETY:` comment.
#![allow(unsafe_code)]

use super::{Preferences, from_abgr, text_scale, windows_input};
use crate::registry::{HKEY_CURRENT_USER, number};
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::HiDpi::SystemParametersInfoForDpi;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCaretBlinkTime, GetSystemMetrics, NONCLIENTMETRICSW, SM_CXDOUBLECLK,
    SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SPI_GETNONCLIENTMETRICS,
    SPI_GETWHEELSCROLLLINES, SystemParametersInfoW,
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
    let [
        caret_blink_ms,
        wheel_lines,
        double_click_ms,
        double_click_distance,
    ] = input();
    Preferences {
        // 0 is dark; missing is light, as before Windows had a dark mode.
        dark: user(PERSONALIZE, "AppsUseLightTheme") == Some(0),
        accent,
        high_contrast: high_contrast(),
        reduced_motion: !animations_on(),
        text_scale: text_scale(user(ACCESSIBILITY, "TextScaleFactor")),
        caret_blink_ms,
        wheel_lines,
        double_click_ms,
        double_click_distance,
    }
}

/// The caret's blink, the wheel's step, and the double click's time and
/// distance, as `windows_input` reads them.
fn input() -> [u32; 4] {
    // SAFETY: takes nothing and only gives a number: the caret's blink in
    // milliseconds, `INFINITE` when it doesn't blink, 0 when it failed.
    let blink = unsafe { GetCaretBlinkTime() };
    let mut lines: u32 = 3;
    // SAFETY: a `GET` action, which only writes one `UINT` into `lines`.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            (&mut lines as *mut u32).cast(),
            0,
        )
    };
    // SAFETY: takes nothing and only gives a number, in milliseconds.
    let click_ms = unsafe { GetDoubleClickTime() };
    // SAFETY: only gives a number: the double-click rectangle's width in
    // pixels, 0 when it failed.
    let width = unsafe { GetSystemMetrics(SM_CXDOUBLECLK) };
    windows_input(blink, (ok != 0).then_some(lines), click_ms, width)
}

/// The message boxes' font (spec 14.31.2): its height and its face name,
/// read at 96 dots per inch, so the height is in pixels of a screen at
/// scale 1, whatever this process's own DPI awareness; `None` when the
/// call failed.
pub(crate) fn message_font() -> Option<(i32, [u16; 32])> {
    let size = std::mem::size_of::<NONCLIENTMETRICSW>() as u32;
    let mut m = NONCLIENTMETRICSW {
        cbSize: size,
        ..NONCLIENTMETRICSW::default()
    };
    // SAFETY: a `GET` action, which only fills `m`: a `NONCLIENTMETRICSW`
    // of `size` bytes, its size written in `cbSize` as the call asks. It
    // holds no pointers.
    let ok = unsafe {
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS,
            size,
            (&mut m as *mut NONCLIENTMETRICSW).cast(),
            0,
            96,
        )
    };
    let font = m.lfMessageFont;
    (ok != 0).then_some((font.lfHeight, font.lfFaceName))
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
