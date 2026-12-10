// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tray icons on Windows (spec 14.30, decision 0205): each one added to
//! the notification area with `Shell_NotifyIconW`, its picture made with
//! `CreateIcon`. Windows tells clicks on an icon to a window, so one
//! thread of its own holds a window that is never shown, for every tray,
//! and turns its messages into clicks. A top-level window, as Explorer
//! tells only those that the tray started again (`TaskbarCreated`), after
//! which every icon is added again. Each `unsafe` call has its `SAFETY:`
//! comment. No test adds an icon, which would show; one test posts a
//! click to the window, which is never shown.
#![allow(unsafe_code)]

use super::{Click, click_of, show_again, tell};
use std::cell::Cell;
use std::mem::size_of;
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION,
    NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIcon, DefWindowProcW, DestroyIcon, HICON, RegisterWindowMessageW, WM_APP,
};

/// The message a tray's clicks come as.
const CALLBACK: u32 = WM_APP + 1;

/// The message Explorer sends every top-level window when the tray
/// starts again; 0 until the window's thread asked for its number.
static RESTARTED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    /// The main button's release after a double click is no click.
    static AFTER_DOUBLE: Cell<bool> = const { Cell::new(false) };
}

/// The window that hears every tray, made by the first; `None` when it
/// couldn't be.
fn window() -> Option<HWND> {
    static WINDOW: OnceLock<usize> = OnceLock::new();
    let hwnd = *WINDOW.get_or_init(start);
    (hwnd != 0).then_some(hwnd as HWND)
}

/// Starts the window's thread: the window's handle, or 0.
fn start() -> usize {
    let (told, answer) = std::sync::mpsc::channel();
    let started = std::thread::Builder::new()
        .name("kavach-tray".into())
        .spawn(move || {
            let name: Vec<u16> = "TaskbarCreated".encode_utf16().chain([0]).collect();
            // SAFETY: `name` is a whole text ending in a NUL, read during
            // the call.
            RESTARTED.store(
                unsafe { RegisterWindowMessageW(name.as_ptr()) },
                Ordering::Relaxed,
            );
            let made = crate::events::hidden_window("KavachTray", Some(heard));
            let _ = told.send(made.map_or(0, |h| h as usize));
            if made.is_some() {
                crate::events::pump();
            }
        });
    match started {
        Ok(_) => answer.recv().unwrap_or(0),
        Err(_) => 0,
    }
}

/// What `Shell_NotifyIconW` is told of tray `id`: its window, picture,
/// tooltip, and the clicks as `CALLBACK` messages, the newest way.
fn data(hwnd: HWND, id: u16, icon: usize, tip: &[u16]) -> NOTIFYICONDATAW {
    let mut d = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: u32::from(id),
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
        uCallbackMessage: CALLBACK,
        hIcon: icon as HICON,
        ..Default::default()
    };
    let n = tip.len().min(d.szTip.len());
    d.szTip[..n].copy_from_slice(&tip[..n]);
    d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    d
}

/// Tells the tray `what` of `d`; whether it took it.
fn notify(what: NOTIFY_ICON_MESSAGE, d: &NOTIFYICONDATAW) -> bool {
    // SAFETY: `d` is a whole NOTIFYICONDATAW of the size it says, read
    // during the call; its window and icon are this program's.
    unsafe { Shell_NotifyIconW(what, d) != 0 }
}

/// Adds tray `id`: a picture of `width` by `height` pixels (at most
/// 256 each) from `bgra` and `mask`, and `tip`, ending in a NUL. Gives
/// the picture's handle, which `remove` lets go.
pub(super) fn add(
    id: u16,
    width: usize,
    height: usize,
    bgra: &[u8],
    mask: &[u8],
    tip: &[u16],
) -> Result<usize, String> {
    let hwnd = window().ok_or("the tray's window couldn't be made")?;
    assert!(bgra.len() == width * height * 4 && mask.len() >= width.div_ceil(16) * 2 * height);
    // SAFETY: `bgra` holds 32 bits for each of the `width` by `height`
    // pixels, and `mask` a bit each in rows of whole 16-bit words (both
    // checked above), read during the call; both sizes are at most 256.
    let icon = unsafe {
        CreateIcon(
            null_mut(),
            width as i32,
            height as i32,
            1,
            32,
            mask.as_ptr(),
            bgra.as_ptr(),
        )
    };
    if icon.is_null() {
        return Err("the tray icon's picture couldn't be made".into());
    }
    let d = data(hwnd, id, icon as usize, tip);
    if !notify(NIM_ADD, &d) {
        // SAFETY: the icon was made just above and is held by nothing else.
        unsafe { DestroyIcon(icon) };
        return Err("the system's tray didn't take the icon".into());
    }
    notify(NIM_SETVERSION, &d);
    Ok(icon as usize)
}

/// Takes tray `id` out of the tray, and lets its picture go.
pub(super) fn remove(id: u16, icon: usize) {
    if let Some(hwnd) = window() {
        notify(NIM_DELETE, &data(hwnd, id, 0, &[0]));
    }
    if icon != 0 {
        // SAFETY: `icon` came from `CreateIcon` in `add`, and the tray
        // that showed it is gone.
        unsafe { DestroyIcon(icon as HICON) };
    }
}

/// Adds tray `id` again, as the tray started again without it.
pub(super) fn add_again(id: u16, icon: usize, tip: &[u16]) {
    if let (Some(hwnd), true) = (window(), icon != 0) {
        let d = data(hwnd, id, icon, tip);
        if notify(NIM_ADD, &d) {
            notify(NIM_SETVERSION, &d);
        }
    }
}

/// The window's messages: clicks told to their tray, the tray started
/// again, the rest as any window answers them.
unsafe extern "system" fn heard(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == CALLBACK {
        // The event in the low word, the tray's number in the high one.
        let (event, id) = (lparam as u32 & 0xffff, (lparam as u32 >> 16) as u16);
        let click: Option<Click> = AFTER_DOUBLE.with(|after| {
            let mut a = after.get();
            let click = click_of(event, &mut a);
            after.set(a);
            click
        });
        if let Some(c) = click {
            tell(id, c);
        }
        return 0;
    }
    let restarted = RESTARTED.load(Ordering::Relaxed);
    if restarted != 0 && msg == restarted {
        show_again();
        return 0;
    }
    // SAFETY: the window's own message, passed on as it came.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    /// The messages `tray.rs` turns into clicks are Windows' own.
    #[test]
    fn the_messages_are_windows_own() {
        use windows_sys::Win32::UI::Shell::{NIN_SELECT, NINF_KEY};
        use windows_sys::Win32::UI::WindowsAndMessaging as w;
        let ours = [
            super::super::SELECT,
            super::super::LEFT_DOUBLE,
            super::super::MENU,
        ];
        assert_eq!(ours, [NIN_SELECT, w::WM_LBUTTONDBLCLK, w::WM_CONTEXTMENU]);
        // `NIN_KEYSELECT` is `NIN_SELECT | NINF_KEY`.
        assert_eq!(super::super::KEY_SELECT, NIN_SELECT | NINF_KEY);
    }

    /// A selection posted to the trays' window, as Windows posts a left
    /// click, reaches the tray's inbox as a click. No icon is added: the
    /// tray is only noted, so nothing shows.
    #[test]
    fn a_selection_posted_to_the_window_is_a_click() {
        use super::super::{Click, Shown, count, next, trays};
        use windows_sys::Win32::UI::Shell::NIN_SELECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;
        let hwnd = super::window().expect("the trays' window");
        let id = u16::MAX - 7;
        let shown = Shown {
            inbox: Default::default(),
            icon: 0,
            tip: vec![0],
        };
        trays().insert(id, shown);
        let lparam = (u32::from(id) << 16 | NIN_SELECT) as isize;
        // SAFETY: `hwnd` is this program's own window, alive for as long
        // as the program; a posted message carries only numbers.
        let posted = unsafe { PostMessageW(hwnd, super::CALLBACK, 0, lparam) };
        assert_ne!(posted, 0);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while count(i64::from(id)) == 0 && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let got = next(i64::from(id));
        trays().remove(&id);
        assert_eq!(got, Some(Click::Clicked));
    }
}
