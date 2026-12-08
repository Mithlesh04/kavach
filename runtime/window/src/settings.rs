// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a program says about its window (spec 14.22.3): the settings
//! `window.open` gives, as numbers, and the changes `set_id` makes later.

use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::window::{
    CursorIcon, ResizeDirection, UserAttentionType, Window, WindowAttributes, WindowLevel,
};

/// The bits of the settings' flags, as `std.window` gives them.
pub const RESIZABLE: i64 = 1;
pub const DECORATED: i64 = 2;
pub const TRANSPARENT: i64 = 4;
pub const ON_TOP: i64 = 8;
/// The settings hold a position.
pub const PLACED: i64 = 16;
/// A menu, list or tooltip; a window its owner waits for (spec 14.22.3).
pub const POPUP: i64 = 32;
pub const MODAL: i64 = 64;

/// What `set` changes, as `std.window`'s `set_id` numbers it.
pub const POSITION: i64 = 0;
pub const SIZE: i64 = 1;
pub const MIN_SIZE: i64 = 2;
pub const MAX_SIZE: i64 = 3;
pub const SET_RESIZABLE: i64 = 4;
pub const SET_DECORATED: i64 = 5;
pub const SET_ON_TOP: i64 = 6;
/// The pointer's shape, numbered as `std.window`'s `Cursor` is.
pub const CURSOR: i64 = 7;
/// The system moves the window, or resizes it from an edge, with the
/// pointer (spec 14.22.3).
pub const DRAG: i64 = 8;
pub const RESIZE: i64 = 9;
/// The window's state (spec 14.22.6): minimized, maximized, back to its
/// own size and place; shown or hidden (`values[0]`); and a request for
/// the person's attention.
pub const MINIMIZE: i64 = 10;
pub const MAXIMIZE: i64 = 11;
pub const RESTORE: i64 = 12;
pub const VISIBLE: i64 = 13;
pub const ATTENTION: i64 = 14;

/// The largest side of a window, in pixels: also a side with no limit.
const MOST: i64 = 16_384;
/// The farthest a position may be from the desktop's corner.
const FAR: i64 = 1_000_000;

/// A window's settings at `open`.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub size: (u32, u32),
    pub flags: i64,
    pub position: Option<(i32, i32)>,
    pub min: Option<PhysicalSize<u32>>,
    pub max: Option<PhysicalSize<u32>>,
    /// The number of the window that owns it; 0 for none.
    pub owner: i64,
}

impl Settings {
    /// A window of `width` × `height` with every other setting left at
    /// its default.
    pub fn plain(width: i64, height: i64) -> Settings {
        Settings::from_numbers(&[width, height, RESIZABLE | DECORATED])
    }

    /// The settings from `std.window`'s numbers: the width, the height,
    /// the flags, the position, the least and the most size, and the
    /// owner. Numbers out
    /// of range are brought into it.
    pub fn from_numbers(n: &[i64]) -> Settings {
        let at = |i: usize| n.get(i).copied().unwrap_or(0);
        Settings {
            size: (side(at(0)).max(1), side(at(1)).max(1)),
            flags: at(2),
            position: (at(2) & PLACED != 0).then(|| (place(at(3)), place(at(4)))),
            min: limit(at(5), at(6), 0),
            max: limit(at(7), at(8), MOST),
            owner: at(9).max(0),
        }
    }

    pub fn has(&self, flag: i64) -> bool {
        self.flags & flag != 0
    }

    /// `winit`'s attributes for a window titled `title`.
    pub fn attributes(&self, title: &str) -> WindowAttributes {
        let mut a = Window::default_attributes()
            .with_title(title)
            .with_inner_size(PhysicalSize::new(self.size.0, self.size.1))
            .with_resizable(self.has(RESIZABLE))
            .with_decorations(self.has(DECORATED))
            .with_transparent(self.has(TRANSPARENT))
            .with_window_level(level(self.has(ON_TOP)));
        if let Some((x, y)) = self.position {
            a = a.with_position(PhysicalPosition::new(x, y));
        }
        if let Some(min) = self.min {
            a = a.with_min_inner_size(min);
        }
        if let Some(max) = self.max {
            a = a.with_max_inner_size(max);
        }
        a
    }
}

/// A side of a window, from 0 to the largest.
fn side(n: i64) -> u32 {
    u32::try_from(n.clamp(0, MOST)).unwrap_or(0)
}

/// A coordinate on the desktop.
fn place(n: i64) -> i32 {
    i32::try_from(n.clamp(-FAR, FAR)).unwrap_or(0)
}

/// A limit on the size of a window's inside: none when both sides are 0
/// or less; a side of 0 or less is `open` on its own.
pub fn limit(width: i64, height: i64, open: i64) -> Option<PhysicalSize<u32>> {
    let one = |n: i64| side(if n <= 0 { open } else { n });
    (width > 0 || height > 0).then(|| PhysicalSize::new(one(width), one(height)))
}

fn level(on_top: bool) -> WindowLevel {
    if on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    }
}

/// Makes the change `which` with `values` to window `w`.
pub(crate) fn apply(w: &Window, which: i64, values: &[i64]) {
    let at = |i: usize| values.get(i).copied().unwrap_or(0);
    let on = at(0) != 0;
    match which {
        POSITION => w.set_outer_position(PhysicalPosition::new(place(at(0)), place(at(1)))),
        SIZE => {
            let size = PhysicalSize::new(side(at(0)).max(1), side(at(1)).max(1));
            // `Resized` says the size given, whenever it comes.
            let _ = w.request_inner_size(size);
        }
        MIN_SIZE => w.set_min_inner_size(limit(at(0), at(1), 0)),
        MAX_SIZE => w.set_max_inner_size(limit(at(0), at(1), MOST)),
        SET_RESIZABLE => w.set_resizable(on),
        SET_DECORATED => w.set_decorations(on),
        SET_ON_TOP => w.set_window_level(level(on)),
        // Called when the left button isn't down, they may fail: as the
        // spec says, they then do nothing.
        DRAG => {
            let _ = w.drag_window();
        }
        RESIZE => {
            let _ = w.drag_resize_window(edge(at(0)));
        }
        // `maximize()` and `restore()` leave full screen and the task bar
        // too, so the state is the one asked for (spec 14.22.6).
        MINIMIZE => w.set_minimized(true),
        MAXIMIZE | RESTORE => {
            w.set_fullscreen(None);
            w.set_minimized(false);
            w.set_maximized(which == MAXIMIZE);
        }
        VISIBLE => w.set_visible(on),
        ATTENTION => w.request_user_attention(Some(UserAttentionType::Informational)),
        _ => {}
    }
}

/// Window `w`'s state, numbered as `std.window`'s `WindowState` is.
/// Wayland doesn't say whether a window is minimized: there it never is.
pub(crate) fn state_of(w: &Window) -> i64 {
    let minimized = w.is_minimized().unwrap_or(false);
    crate::events::state_number(minimized, w.fullscreen().is_some(), w.is_maximized())
}

/// Window `n`'s state now, read from `w`, with a `StateChanged` for the
/// program when it isn't the one it was last told (spec 14.22.6).
pub(crate) fn look_at_state(n: i64, w: &Window) -> i64 {
    let now = state_of(w);
    crate::inbox::hub().change(n, |inbox| crate::events::state_seen(inbox, now));
    now
}

/// The pointer shapes, in the order of `std.window`'s `Cursor`; its
/// last, `Hidden`, is none.
const CURSORS: [CursorIcon; 20] = [
    CursorIcon::Default,
    CursorIcon::Pointer,
    CursorIcon::Text,
    CursorIcon::Crosshair,
    CursorIcon::Move,
    CursorIcon::Grab,
    CursorIcon::Grabbing,
    CursorIcon::NotAllowed,
    CursorIcon::Wait,
    CursorIcon::Progress,
    CursorIcon::Help,
    CursorIcon::EwResize,
    CursorIcon::NsResize,
    CursorIcon::NeswResize,
    CursorIcon::NwseResize,
    CursorIcon::ColResize,
    CursorIcon::RowResize,
    CursorIcon::ZoomIn,
    CursorIcon::ZoomOut,
    CursorIcon::Copy,
];

/// The pointer shape numbered `n`; `None` for `Hidden`, and the usual
/// arrow for a number out of range.
pub fn cursor(n: i64) -> Option<CursorIcon> {
    match usize::try_from(n) {
        Ok(i) if i == CURSORS.len() => None,
        Ok(i) if i < CURSORS.len() => Some(CURSORS[i]),
        _ => Some(CursorIcon::Default),
    }
}

/// The edge numbered `n`, as `std.window`'s `Edge` numbers them:
/// North, South, East, West, then the corners NorthEast, NorthWest,
/// SouthEast and SouthWest. Any other number is the bottom-right corner.
pub fn edge(n: i64) -> ResizeDirection {
    match n {
        0 => ResizeDirection::North,
        1 => ResizeDirection::South,
        2 => ResizeDirection::East,
        3 => ResizeDirection::West,
        4 => ResizeDirection::NorthEast,
        5 => ResizeDirection::NorthWest,
        7 => ResizeDirection::SouthWest,
        _ => ResizeDirection::SouthEast,
    }
}

/// `a` for a window that `owner` owns, or a popup (spec 14.22.3), as
/// each system offers them: Windows keeps an owned window above its
/// owner, and X11 shows a popup as a menu, where it is asked.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn owned(a: WindowAttributes, owner: Option<&Window>, s: &Settings) -> WindowAttributes {
    let mut a = if s.has(POPUP) {
        a.with_decorations(false)
    } else {
        a
    };
    #[cfg(windows)]
    {
        use winit::platform::windows::WindowAttributesExtWindows;
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let raw = owner.map(|o| o.window_handle().map(|h| h.as_raw()));
        if let Some(Ok(RawWindowHandle::Win32(h))) = raw {
            a = a.with_owner_window(h.hwnd.get());
        }
        a = a.with_skip_taskbar(s.has(POPUP));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    if s.has(POPUP) {
        use winit::platform::x11::{WindowAttributesExtX11, WindowType};
        a = a
            .with_override_redirect(true)
            .with_x11_window_type(vec![WindowType::PopupMenu]);
    }
    a
}

/// Stops owner `w` taking input while a modal window is open, or lets it
/// take input again and gives it the keyboard: on Windows, which alone
/// can (spec 14.22.3).
pub(crate) fn block(w: &Window, on: bool) {
    #[cfg(windows)]
    winit::platform::windows::WindowExtWindows::set_enable(w, !on);
    if !on {
        w.focus_window();
    }
}

/// Where window `w`'s inside starts on the desktop: what the positions of
/// the windows it owns count from; `(0, 0)` where the system doesn't say.
pub(crate) fn origin(w: &Window) -> (i64, i64) {
    w.inner_position()
        .map_or((0, 0), |p| (i64::from(p.x), i64::from(p.y)))
}

/// What `info` asks for: a window's handle (spec 14.22.3), and its
/// state (spec 14.22.6).
pub const HANDLE: i64 = 1;
pub const STATE: i64 = 2;

/// Window `w`'s handle: its windowing system (1 Win32, 2 X11, 3 Wayland,
/// 4 AppKit, 0 another), the window, and the connection to the system,
/// as `std.window`'s `NativeHandle` holds them.
pub(crate) fn handle_of(w: &Window) -> Vec<i64> {
    use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
    use winit::raw_window_handle::{RawDisplayHandle as D, RawWindowHandle as H};
    let display = match w.display_handle().map(|d| d.as_raw()) {
        Ok(D::Xlib(d)) => d.display.map_or(0, |p| p.as_ptr() as i64),
        Ok(D::Xcb(d)) => d.connection.map_or(0, |p| p.as_ptr() as i64),
        Ok(D::Wayland(d)) => d.display.as_ptr() as i64,
        _ => 0,
    };
    let (system, window) = match w.window_handle().map(|h| h.as_raw()) {
        Ok(H::Win32(h)) => (1, h.hwnd.get() as i64),
        Ok(H::Xlib(h)) => (2, h.window as i64),
        Ok(H::Xcb(h)) => (2, i64::from(h.window.get())),
        Ok(H::Wayland(h)) => (3, h.surface.as_ptr() as i64),
        Ok(H::AppKit(h)) => (4, h.ns_view.as_ptr() as i64),
        _ => (0, 0),
    };
    vec![system, window, display]
}

/// Where window `w`'s outer top-left corner is; `(0, 0)` where the
/// system doesn't say.
pub(crate) fn position_of(w: &Window) -> (i64, i64) {
    w.outer_position()
        .map_or((0, 0), |p| (i64::from(p.x), i64::from(p.y)))
}
