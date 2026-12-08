// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dragging files and text out of a window to another program (spec
//! 14.22.7): the checks made before the system is asked, and the
//! system's drag where it is built.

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

/// The system's drag. Windows' waits for decision 0200 (by hand through
/// OLE's `DoDragDrop`, or the `drag` crate); Linux and macOS have none
/// yet (spec 14.22.7).
fn system_drag(_n: i64, _files: &[String], _text: &str) -> i64 {
    DRAG_UNAVAILABLE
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
}
