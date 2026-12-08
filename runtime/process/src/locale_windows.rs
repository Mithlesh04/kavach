// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The machine's zone and the person's languages and region on Windows
//! (spec 14.4, 14.30): the zone from the system's setting, through
//! `jiff` (`kavach_runtime_core::zones::system_name`); the display
//! languages from `GetUserPreferredUILanguages`; the region from the
//! "Regional format", `GetUserDefaultLocaleName`. Each call only reads.
//! Each `unsafe` call has its `SAFETY:` comment.
#![allow(unsafe_code)]

use windows_sys::Win32::Globalization::{
    GetUserDefaultLocaleName, GetUserPreferredUILanguages, MUI_LANGUAGE_NAME,
};

/// The longest locale name, with its ending 0 (`LOCALE_NAME_MAX_LENGTH`).
const LOCALE_NAME_MAX: usize = 85;

/// The zones the system names: its own zone, by its IANA name.
pub fn zones() -> Vec<String> {
    kavach_runtime_core::zones::system_name()
        .into_iter()
        .collect()
}

/// The display languages the person chose, most preferred first, as
/// BCP 47 tags (`en-US`); none where the system doesn't say.
pub fn languages() -> Vec<String> {
    let (mut count, mut len) = (0u32, 0u32);
    // SAFETY: with no buffer, the call only writes how many languages
    // there are into `count`, and the buffer's length they need, in
    // UTF-16 units, into `len`.
    let ok = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut len,
        )
    };
    if ok == 0 || len == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u16; len as usize];
    // SAFETY: `buf` holds `len` UTF-16 units, the length given; the call
    // writes at most that many (each name ended by a 0, the list by
    // another), and fails instead when the list grew meanwhile.
    let ok = unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buf.as_mut_ptr(), &mut len)
    };
    if ok == 0 {
        return Vec::new();
    }
    super::split_names(&buf[..(len as usize).min(buf.len())])
}

/// The region of the person's "Regional format" (`IN` of `en-IN`), or
/// `""`.
pub fn region() -> String {
    let mut buf = [0u16; LOCALE_NAME_MAX];
    // SAFETY: `buf` holds `LOCALE_NAME_MAX` UTF-16 units, the length
    // given; the call writes the name and its ending 0 within them, and
    // gives how many it wrote, or 0 when it fails.
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), LOCALE_NAME_MAX as i32) };
    if n <= 0 {
        return String::new();
    }
    let name = super::split_names(&buf[..(n as usize).min(LOCALE_NAME_MAX)]);
    let name = name.first().map_or("", String::as_str);
    super::region_of(name).unwrap_or_default()
}
