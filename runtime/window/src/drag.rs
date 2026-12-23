// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dragging files and text out of a window to another program (spec
//! 14.22.7): the checks made before the system is asked, what is handed
//! to it, and the system's drag where it is built. And where a file
//! dragged in is (spec 14.22.3, decision 0315).

use std::path::Path;

/// How a drag out ended, numbered as `DragOutcome`'s variants: dropped
/// and copied, dropped and moved, given up, or not made here.
pub const DRAG_COPIED: i64 = 0;
pub const DRAG_MOVED: i64 = 1;
pub const DRAG_CANCELLED: i64 = 2;
pub const DRAG_UNAVAILABLE: i64 = 3;

/// Drags `files` and `text` out of window `n`, and waits until the
/// drag ends: how it ended, as `DRAG_COPIED` and the rest. With nothing
/// to drag, or on a closed window, nothing starts.
pub fn drag_out(n: i64, files: &[String], text: &str) -> i64 {
    if files.is_empty() && text.is_empty() || !crate::inbox::is_open(n) {
        return DRAG_CANCELLED;
    }
    let here = std::env::current_dir().unwrap_or_default();
    system_drag(n, &full_paths(files, &here), text)
}

/// `files` with each relative one taken from folder `here`, as the
/// system's drag needs full paths.
pub fn full_paths(files: &[String], here: &Path) -> Vec<String> {
    (files.iter())
        .map(|f| {
            let p = Path::new(f);
            if p.is_absolute() {
                f.clone()
            } else {
                here.join(p).to_string_lossy().into_owned()
            }
        })
        .collect()
}

/// The system's drag on Windows: OLE's `DoDragDrop` (decision 0203), on
/// the event loop's thread, which owns the window. That thread's own
/// events wait until the drag ends; `winit` keeps them till then.
#[cfg(windows)]
fn system_drag(n: i64, files: &[String], text: &str) -> i64 {
    let (files, text) = (files.to_vec(), text.to_string());
    let drag = move |_| crate::drag_windows::drag(&files, &text);
    crate::calls::with_window(n, drag).unwrap_or(DRAG_CANCELLED)
}

/// Linux and macOS have no drag out yet (spec 14.22.7).
#[cfg(not(windows))]
fn system_drag(_n: i64, _files: &[String], _text: &str) -> i64 {
    DRAG_UNAVAILABLE
}

/// `text` in UTF-16 with a 0 after it, as `CF_UNICODETEXT` holds it.
/// Where a file dragged over window `w` is, in pixels from its inside's
/// top left, asked of the system, as `winit` doesn't say.
#[cfg(windows)]
pub(crate) fn drop_place(w: &winit::window::Window) -> Option<(f64, f64)> {
    crate::drag_windows::pointer_in(w)
}

/// X11's answer, through a short connection of its own: drops are rare.
/// `None` on Wayland, which gives no drops.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn drop_place(w: &winit::window::Window) -> Option<(f64, f64)> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use x11rb::protocol::xproto::ConnectionExt;
    let id = match w.window_handle().ok()?.as_raw() {
        RawWindowHandle::Xlib(h) => u32::try_from(h.window).ok()?,
        RawWindowHandle::Xcb(h) => h.window.get(),
        _ => return None,
    };
    let (conn, _) = x11rb::connect(None).ok()?;
    let at = conn.query_pointer(id).ok()?.reply().ok()?;
    Some((f64::from(at.win_x), f64::from(at.win_y)))
}

/// macOS gives no place yet.
#[cfg(target_os = "macos")]
pub(crate) fn drop_place(_: &winit::window::Window) -> Option<(f64, f64)> {
    None
}

#[cfg(any(windows, test))]
pub(crate) fn utf16_bytes(text: &str) -> Vec<u8> {
    (text.encode_utf16().chain([0]))
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// `files` as `CF_HDROP` holds them: a `DROPFILES` head of five 32-bit
/// numbers (where the names start, 20; a point, 0 and 0; not in the
/// frame, 0; wide characters, 1), then each path as `utf16_bytes` gives
/// it, then one more 0.
#[cfg(any(windows, test))]
pub(crate) fn file_list_bytes(files: &[String]) -> Vec<u8> {
    let mut b: Vec<u8> = [20u32, 0, 0, 0, 1]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    for f in files {
        b.extend(utf16_bytes(f));
    }
    b.extend([0, 0]);
    b
}

/// How the drag ended, from what `DoDragDrop` gives: whether it was
/// dropped (`DRAGDROP_S_DROP`), and the effect the program dropped on
/// chose (`DROPEFFECT_MOVE` is 2, `DROPEFFECT_COPY` 1). A drop that took
/// nothing, an error or a cancel is `DRAG_CANCELLED`.
#[cfg(any(windows, test))]
pub(crate) fn outcome(dropped: bool, effect: u32) -> i64 {
    match (dropped, effect) {
        (true, e) if e & 2 != 0 => DRAG_MOVED,
        (true, e) if e & 1 != 0 => DRAG_COPIED,
        _ => DRAG_CANCELLED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths_are_taken_from_the_folder() {
        let here = std::env::temp_dir();
        let full = here.join("a.txt").to_string_lossy().into_owned();
        let given = [String::from("a.txt"), full.clone()];
        assert_eq!(full_paths(&given, &here), vec![full.clone(), full]);
    }

    #[test]
    fn nothing_to_drag_or_no_window_starts_nothing() {
        assert_eq!(drag_out(1, &[], ""), DRAG_CANCELLED);
        // No window numbered -7 is open.
        assert_eq!(drag_out(-7, &["a.txt".into()], "hi"), DRAG_CANCELLED);
    }

    #[test]
    fn text_is_utf16_with_a_zero_after_it() {
        assert_eq!(utf16_bytes("hé"), vec![b'h', 0, 0xe9, 0, 0, 0]);
        assert_eq!(utf16_bytes(""), vec![0, 0]);
    }

    #[test]
    fn a_file_list_is_a_head_then_each_name_then_a_zero() {
        let b = file_list_bytes(&["a".into(), "bc".into()]);
        let head: Vec<u8> = [20u32, 0, 0, 0, 1]
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        assert_eq!(b[..20], head[..]);
        assert_eq!(b[20..], [b'a', 0, 0, 0, b'b', 0, b'c', 0, 0, 0, 0, 0]);
    }

    #[test]
    fn the_effect_says_copied_moved_or_cancelled() {
        let table = [
            (true, 1, DRAG_COPIED),
            (true, 2, DRAG_MOVED),
            (true, 3, DRAG_MOVED),
            (true, 0, DRAG_CANCELLED),
            (true, 4, DRAG_CANCELLED),
            (false, 1, DRAG_CANCELLED),
            (false, 0, DRAG_CANCELLED),
        ];
        for (dropped, effect, want) in table {
            assert_eq!(outcome(dropped, effect), want, "{dropped} {effect}");
        }
    }
}
