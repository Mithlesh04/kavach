// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system's menus on Windows (spec 14.22.9, decision 0207), called by
//! hand: `CreateMenu`, `AppendMenuW` and `SetMenu` for a window's menu
//! bar, `TrackPopupMenu` for a menu at a place. A pick from the bar is a
//! `WM_COMMAND` to the window, and a shortcut a key going down in it, so
//! each window with a bar is subclassed to see both and give
//! `MenuChosen`.
//!
//! This file is the only place in `runtime/window`, with
//! `drag_windows.rs`, where `unsafe` is allowed. Every `unsafe` block has
//! a `SAFETY:` comment. All of it runs on the event loop's thread, which
//! owns the windows. Never called by a test: it would show a real menu.

#![allow(unsafe_code)]

use crate::menu_keys::{Shortcut, commands, shortcut_of, shortcuts};
use crate::menus::{MenuItem, menu_chosen};
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateMenu, CreatePopupMenu, DestroyMenu, GetMenu, HMENU, MENU_ITEM_FLAGS,
    MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, SetMenu, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, WM_COMMAND, WM_KEYDOWN, WM_NCDESTROY, WM_SYSKEYDOWN,
};
use windows::core::PCWSTR;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

/// The number this file's subclass is known by on each window.
const SUBCLASS: usize = 0x4B4D; // "KM"

/// What a window's menu bar picks: the ids by command number, and the
/// shortcuts.
struct Bar {
    ids: Vec<String>,
    keys: Vec<(Shortcut, String)>,
}

thread_local! {
    /// Each window's bar, by its handle; only the event loop's thread
    /// touches it.
    static BARS: RefCell<HashMap<isize, Bar>> = RefCell::new(HashMap::new());
}

/// Window `w`'s handle.
fn hwnd_of(w: &Window) -> Option<HWND> {
    match w.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Gives window `n` (`w`) a menu bar of `items`, or none for `[]`.
pub(crate) fn set_bar(n: i64, w: &Window, items: &[MenuItem]) -> Result<(), String> {
    let hwnd = hwnd_of(w).ok_or("the window has no handle")?;
    let bar = if items.is_empty() {
        None
    } else {
        Some(build(items, false)?)
    };
    // SAFETY: `hwnd` is a live window of this thread; GetMenu only reads.
    let old = unsafe { GetMenu(hwnd) };
    // SAFETY: `hwnd` is a live window of this thread, and `bar` a menu
    // made here and owned by no window: the window takes it.
    if let Err(e) = unsafe { SetMenu(hwnd, bar) } {
        destroy(bar);
        return Err(e.message());
    }
    if !old.is_invalid() {
        destroy(Some(old));
    }
    let entry = Bar {
        ids: commands(items),
        keys: shortcuts(items),
    };
    BARS.with_borrow_mut(|bars| bars.insert(hwnd.0 as isize, entry));
    // SAFETY: `hwnd` is a live window of this thread, and `heard` lives
    // as long as the program; setting it again on a window that has it
    // only changes its number, which is the same.
    let _ = unsafe { SetWindowSubclass(hwnd, Some(heard), SUBCLASS, n as usize) };
    Ok(())
}

/// Opens a menu of `items` at `x`, `y` from window `n`'s (`w`'s) inside,
/// and gives `MenuChosen` for the item picked. Waits on this thread until
/// the menu closes.
pub(crate) fn show(n: i64, w: &Window, items: &[MenuItem], (x, y): (f64, f64)) {
    let Some(hwnd) = hwnd_of(w) else { return };
    let Ok(menu) = build(items, true) else { return };
    let mut at = POINT {
        x: x as i32,
        y: y as i32,
    };
    // SAFETY: `hwnd` is a live window of this thread; `at` outlives the
    // call, which changes it in place.
    let _ = unsafe { ClientToScreen(hwnd, &mut at) };
    let how = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
    // SAFETY: `menu` was made here, `hwnd` owns it while it shows, and
    // the call waits until it closes; with TPM_RETURNCMD it gives the
    // command picked, or 0, and sends no message.
    let picked = unsafe { TrackPopupMenu(menu, how, at.x, at.y, None, hwnd, None) }.0;
    destroy(Some(menu));
    let ids = commands(items);
    if let Some(id) = usize::try_from(picked)
        .ok()
        .and_then(|c| ids.get(c.wrapping_sub(1)))
    {
        menu_chosen(n, id);
    }
}

/// A menu of `items`, as a menu at a place (`popup`) or a bar. Commands
/// are numbered as `commands` numbers them.
fn build(items: &[MenuItem], popup: bool) -> Result<HMENU, String> {
    // SAFETY: either call only makes a new, empty menu.
    let menu = unsafe {
        if popup {
            CreatePopupMenu()
        } else {
            CreateMenu()
        }
    };
    let menu = menu.map_err(|e| e.message())?;
    let mut next = 1;
    if let Err(e) = fill(menu, items, &mut next) {
        destroy(Some(menu));
        return Err(e);
    }
    Ok(menu)
}

/// Adds `items` to `menu`, numbering commands from `next` on.
fn fill(menu: HMENU, items: &[MenuItem], next: &mut usize) -> Result<(), String> {
    for item in items {
        let (flags, id, text) = match item {
            MenuItem::Item {
                label,
                shortcut,
                enabled,
                checked,
                ..
            } => {
                let command = *next;
                *next += 1;
                let text = match shortcut_of(shortcut) {
                    Some((_, shown)) => format!("{label}\t{shown}"),
                    None => label.clone(),
                };
                let flags =
                    MF_STRING | grayed(*enabled) | if *checked { MF_CHECKED } else { MF_STRING };
                (flags, command, text)
            }
            MenuItem::Submenu {
                label,
                enabled,
                items,
            } => {
                // SAFETY: only makes a new, empty menu.
                let sub = unsafe { CreatePopupMenu() }.map_err(|e| e.message())?;
                if let Err(e) = fill(sub, items, next) {
                    destroy(Some(sub));
                    return Err(e);
                }
                (MF_POPUP | grayed(*enabled), sub.0 as usize, label.clone())
            }
            MenuItem::Separator => (MF_SEPARATOR, 0, String::new()),
        };
        // A command number past what Windows holds is left out.
        if id > usize::from(u16::MAX) && !matches!(item, MenuItem::Submenu { .. }) {
            continue;
        }
        let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
        // SAFETY: `menu` was made here; `wide` is a whole text ending in a
        // NUL, read during the call; a submenu's handle given with MF_POPUP
        // is owned by `menu` from now on.
        unsafe { AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr())) }.map_err(|e| e.message())?;
    }
    Ok(())
}

/// The flag of an item that can't be picked.
fn grayed(enabled: bool) -> MENU_ITEM_FLAGS {
    if enabled { MF_STRING } else { MF_GRAYED }
}

/// Destroys `menu` and the submenus it holds.
fn destroy(menu: Option<HMENU>) {
    if let Some(m) = menu {
        // SAFETY: `m` was made here, or was the window's bar until
        // SetMenu took it away; no window holds it now.
        let _ = unsafe { DestroyMenu(m) };
    }
}

/// Whether key `vk` is held.
fn held(vk: VIRTUAL_KEY) -> bool {
    // SAFETY: only reads this thread's keyboard state.
    let state = unsafe { GetKeyState(i32::from(vk.0)) };
    state < 0
}

/// The modifiers held now, as `events` numbers them.
fn modifiers() -> u8 {
    use crate::events::{ALT, CTRL, META, SHIFT};
    let bit = |on: bool, b: u8| if on { b } else { 0 };
    bit(held(VK_SHIFT), SHIFT)
        | bit(held(VK_CONTROL), CTRL)
        | bit(held(VK_MENU), ALT)
        | bit(held(VK_LWIN) || held(VK_RWIN), META)
}

/// The id a message to window `hwnd` picks, if it picks one: a command
/// from its bar, or a key going down that is one of its shortcuts.
fn picked(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<String> {
    BARS.with_borrow(|bars| {
        let bar = bars.get(&(hwnd.0 as isize))?;
        match msg {
            // A menu's command: the high word 0, no control.
            WM_COMMAND if wparam.0 >> 16 == 0 && lparam.0 == 0 => {
                let command = wparam.0 & 0xFFFF;
                bar.ids.get(command.wrapping_sub(1)).cloned()
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let scan = (lparam.0 >> 16) as u16 & 0xFF;
                let extended = if lparam.0 >> 24 & 1 == 1 { 0xE000 } else { 0 };
                let now = Shortcut {
                    place: scan | extended,
                    modifiers: modifiers(),
                };
                (bar.keys.iter())
                    .find(|(s, _)| *s == now)
                    .map(|(_, id)| id.clone())
            }
            _ => None,
        }
    })
}

/// The subclass of each window with a bar: picks become `MenuChosen` for
/// window `n`, and are not handed on; every other message is.
unsafe extern "system" fn heard(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    n: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        BARS.with_borrow_mut(|bars| bars.remove(&(hwnd.0 as isize)));
        // SAFETY: the window is still live while it gets WM_NCDESTROY;
        // this takes off the subclass `set_bar` put on it.
        let _ = unsafe { RemoveWindowSubclass(hwnd, Some(heard), SUBCLASS) };
    } else if let Some(id) = picked(hwnd, msg, wparam, lparam) {
        menu_chosen(n as i64, &id);
        return LRESULT(0);
    }
    // SAFETY: hands the message to the window's next procedure, from
    // within its subclass, with what Windows gave.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
