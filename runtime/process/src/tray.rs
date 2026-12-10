// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.tray(icon, tooltip)` and `tray.events(send)` (spec 14.30,
//! decision 0205): an icon in the system's tray, and the clicks on it.
//! Each tray has a number, and an inbox its clicks are told to, as a
//! listener of the machine's events has (`events.rs`). Windows shows the
//! icon (`tray_windows.rs`); the pixels and the tooltip it is given are
//! made here, apart from the calls, so they are tested on every system
//! without showing anything.
//!
//! Linux is not built yet: it will offer a StatusNotifierItem on the
//! session's D-Bus (`portal.rs` has the bus). macOS is not built either.
//! Until then both fail with the reason `NOT_BUILT`.

use kavach_runtime_core::inbox::{Inbox, Waker};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

#[cfg(windows)]
#[path = "tray_windows.rs"]
mod system;

/// Why a tray icon fails where none is built yet.
#[cfg(not(windows))]
const NOT_BUILT: &str = "tray icons aren't built on this system yet";

/// A click on a tray icon, as `std.app`'s `TrayEvent`, by its number:
/// what `next` gives the Kavach code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Clicked = 1,
    DoubleClicked = 2,
    RightClicked = 3,
}

/// A tray shown: its inbox, and what the system needs to show it again.
struct Shown {
    inbox: Inbox<Click>,
    /// The system's handle of the icon; 0 where there is none.
    #[cfg_attr(not(windows), allow(dead_code))]
    icon: usize,
    /// The tooltip as the system takes it.
    #[cfg_attr(not(windows), allow(dead_code))]
    tip: Vec<u16>,
}

/// Every tray shown, by its number: at most 65,535, as Windows tells a
/// click's tray in 16 bits.
fn trays() -> MutexGuard<'static, BTreeMap<u16, Shown>> {
    static TRAYS: OnceLock<Mutex<BTreeMap<u16, Shown>>> = OnceLock::new();
    (TRAYS.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner())
}

/// The smallest number no tray has; `None` when all are taken.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn free_number(taken: &BTreeMap<u16, Shown>) -> Option<u16> {
    (1..=u16::MAX).find(|n| !taken.contains_key(n))
}

/// Shows an icon of `width` pixels across, its `rgba` bytes four a
/// pixel row by row from the top, with `tooltip`: the tray's number.
/// The Kavach code checked the size (at most 256 by 256).
#[cfg(windows)]
pub fn open(width: usize, rgba: &[u8], tooltip: &str) -> Result<i64, String> {
    let height = rgba.len() / 4 / width.max(1);
    if width == 0 || height == 0 || width * height * 4 != rgba.len() {
        return Err("a tray icon needs whole pixels".into());
    }
    if width > 256 || height > 256 {
        return Err("a tray icon is at most 256 by 256 pixels".into());
    }
    let tip = tip(tooltip);
    // The number is taken first, and the system called outside the lock:
    // a click it tells at once takes the lock on the system's thread.
    let id = {
        let mut all = trays();
        let id = free_number(&all).ok_or("too many tray icons")?;
        let (inbox, tip) = (Inbox::default(), tip.clone());
        all.insert(
            id,
            Shown {
                inbox,
                icon: 0,
                tip,
            },
        );
        id
    };
    match system::add(id, width, height, &bgra(rgba), &mask(width, height), &tip) {
        Ok(icon) => {
            if let Some(t) = trays().get_mut(&id) {
                t.icon = icon;
            }
            Ok(i64::from(id))
        }
        Err(why) => {
            trays().remove(&id);
            Err(why)
        }
    }
}

/// Not built yet on Linux and macOS (above).
#[cfg(not(windows))]
pub fn open(_width: usize, _rgba: &[u8], _tooltip: &str) -> Result<i64, String> {
    Err(NOT_BUILT.to_string())
}

/// Tells tray `id`'s inbox of a click; from the system's thread.
#[cfg_attr(not(windows), allow(dead_code))]
fn tell(id: u16, click: Click) {
    let inbox = trays().get(&id).map(|t| t.inbox.clone());
    // Told outside the lock: a waker may run a task's code.
    if let Some(inbox) = inbox {
        inbox.tell(click);
    }
}

/// Shows every tray again, as the system's tray started again.
#[cfg(windows)]
fn show_again() {
    let all: Vec<(u16, usize, Vec<u16>)> = (trays().iter())
        .map(|(id, t)| (*id, t.icon, t.tip.clone()))
        .collect();
    for (id, icon, tip) in all {
        system::add_again(id, icon, &tip);
    }
}

fn inbox(id: i64) -> Option<Inbox<Click>> {
    let id = u16::try_from(id).ok()?;
    trays().get(&id).map(|t| t.inbox.clone())
}

/// How many clicks tray `id` has had: noted before looking for one.
pub fn count(id: i64) -> u64 {
    inbox(id).map_or(0, |i| i.count())
}

/// Tray `id`'s next click, if one came.
pub fn next(id: i64) -> Option<Click> {
    inbox(id)?.next()
}

/// Calls `wake` at tray `id`'s next click after count `seen`; `false`
/// when one came already, or the tray is gone (look again now).
pub fn on_event(id: i64, seen: u64, wake: Waker) -> bool {
    inbox(id).is_some_and(|i| i.on_event(seen, wake))
}

/// Whether tray `id` still shows.
pub fn is_open(id: i64) -> bool {
    inbox(id).is_some()
}

/// Takes tray `id`'s icon away; its clicks are no longer kept.
pub fn close(id: i64) {
    let Ok(id) = u16::try_from(id) else {
        return;
    };
    let gone = trays().remove(&id);
    #[cfg(windows)]
    if let Some(t) = gone {
        system::remove(id, t.icon);
    }
    #[cfg(not(windows))]
    drop(gone);
}

// The messages a tray's clicks come as on Windows, in the low word of
// the message's `lparam` (`NOTIFYICON_VERSION_4`); `tray_windows.rs`
// checks them against `windows-sys`. A click with the main button is
// `NIN_SELECT`, which comes after the button's release: Windows 11 sends
// no `WM_LBUTTONUP` at all, so the release itself is no click.
#[cfg(any(windows, test))]
const SELECT: u32 = 0x0400; // NIN_SELECT: the main button
#[cfg(any(windows, test))]
const LEFT_DOUBLE: u32 = 0x0203; // WM_LBUTTONDBLCLK
#[cfg(any(windows, test))]
const MENU: u32 = 0x007b; // WM_CONTEXTMENU: the right button, or the menu key
#[cfg(any(windows, test))]
const KEY_SELECT: u32 = 0x0401; // NIN_KEYSELECT: Enter or Space

/// The click Windows' message `event` is, if any. A double click selects
/// the icon once more after it: `after_double` notes that, so that
/// selection is no click of its own.
#[cfg(any(windows, test))]
fn click_of(event: u32, after_double: &mut bool) -> Option<Click> {
    match event {
        SELECT if std::mem::take(after_double) => None,
        SELECT | KEY_SELECT => Some(Click::Clicked),
        LEFT_DOUBLE => {
            *after_double = true;
            Some(Click::DoubleClicked)
        }
        MENU => Some(Click::RightClicked),
        _ => None,
    }
}

/// The tooltip as Windows takes it: UTF-16, cut before a NUL, at most
/// 127 units and never inside a character, then a NUL.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn tip(text: &str) -> Vec<u16> {
    let mut out = Vec::with_capacity(128);
    for c in text.chars().take_while(|&c| c != '\0') {
        let mut units = [0u16; 2];
        let units = c.encode_utf16(&mut units);
        if out.len() + units.len() > 127 {
            break;
        }
        out.extend_from_slice(units);
    }
    out.push(0);
    out
}

/// RGBA pixels as Windows' 32-bit icons take them: blue, green, red,
/// then opacity, which it keeps.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn bgra(rgba: &[u8]) -> Vec<u8> {
    let mut out = rgba.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    out
}

/// The icon's mask, one bit a pixel and each row a whole number of
/// 16-bit words, all clear: with 32-bit pixels Windows takes the
/// opacity from them, and the mask hides nothing.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn mask(width: usize, height: usize) -> Vec<u8> {
    vec![0; width.div_ceil(16) * 2 * height]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tooltip is cut to 127 UTF-16 units, never inside a character,
    /// and at a NUL; it always ends with one.
    #[test]
    fn a_tooltip_is_cut_to_fit() {
        let units = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let cases: [(String, Vec<u16>); 6] = [
            ("Skyfall".into(), units("Skyfall")),
            (String::new(), vec![0]),
            ("a\0b".into(), units("a")),
            ("x".repeat(200), units(&"x".repeat(127))),
            // 126 units, then a character of two: it doesn't fit.
            (format!("{}😀", "y".repeat(126)), units(&"y".repeat(126))),
            ("नमस्ते 👋".into(), units("नमस्ते 👋")),
        ];
        for (text, want) in cases {
            assert_eq!(tip(&text), want, "{text:?}");
        }
    }

    /// A click is the icon selected, after the main button's release; a
    /// double click gives a click first, then itself, and its own
    /// selection nothing more; the menu and the keyboard are told too,
    /// and other messages, the button's release among them, not. Windows
    /// 11 sends no release at all (bug: a left click gave nothing).
    #[test]
    fn messages_become_clicks() {
        use Click::*;
        const UP: u32 = 0x0202; // WM_LBUTTONUP
        let cases: [(&[u32], &[Click]); 7] = [
            (&[0x0201, UP, SELECT], &[Clicked]),
            (&[0x0201, SELECT], &[Clicked]),
            (
                &[UP, SELECT, LEFT_DOUBLE, UP, SELECT],
                &[Clicked, DoubleClicked],
            ),
            (&[SELECT, LEFT_DOUBLE, SELECT], &[Clicked, DoubleClicked]),
            (
                &[SELECT, LEFT_DOUBLE, SELECT, UP, SELECT],
                &[Clicked, DoubleClicked, Clicked],
            ),
            (&[0x0204, 0x0205, MENU], &[RightClicked]),
            (&[0x0200, KEY_SELECT], &[Clicked]),
        ];
        for (events, want) in cases {
            let mut after_double = false;
            let got: Vec<Click> = (events.iter())
                .filter_map(|&e| click_of(e, &mut after_double))
                .collect();
            assert_eq!(got, want, "{events:x?}");
        }
    }

    /// Red and blue change places; green and the opacity stay.
    #[test]
    fn pixels_go_blue_first() {
        assert_eq!(bgra(&[1, 2, 3, 4, 5, 6, 7, 8]), [3, 2, 1, 4, 7, 6, 5, 8]);
        assert!(bgra(&[]).is_empty());
    }

    /// A mask row is a whole number of 16-bit words.
    #[test]
    fn a_mask_row_fills_whole_words() {
        for (w, h, len) in [
            (1, 1, 2),
            (16, 16, 32),
            (17, 2, 8),
            (32, 32, 128),
            (256, 256, 8192),
        ] {
            assert_eq!(mask(w, h), vec![0; len], "{w}x{h}");
        }
    }

    /// Numbers are reused from the smallest free one.
    #[test]
    fn the_smallest_free_number_is_taken() {
        let mut taken = BTreeMap::new();
        assert_eq!(free_number(&taken), Some(1));
        for n in [1, 2, 4] {
            let (inbox, tip) = (Inbox::default(), Vec::new());
            taken.insert(
                n,
                Shown {
                    inbox,
                    icon: 0,
                    tip,
                },
            );
        }
        assert_eq!(free_number(&taken), Some(3));
    }

    /// Where no tray is built, showing one fails, and a number no tray
    /// has is closed and hears nothing.
    #[test]
    fn unknown_trays_hear_nothing() {
        #[cfg(not(windows))]
        assert_eq!(open(1, &[0, 0, 0, 255], "x"), Err(NOT_BUILT.to_string()));
        for id in [0, -1, 70_000, 65_535] {
            assert!(!is_open(id));
            assert_eq!((count(id), next(id)), (0, None));
            assert!(!on_event(id, 0, Box::new(|| {})));
            close(id);
        }
    }
}
