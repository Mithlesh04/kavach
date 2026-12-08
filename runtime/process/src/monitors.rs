// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Each monitor's work area for `window.monitors()` (spec 14.22.3): the
//! part the task bar and docks leave free. Only read, as the machine's
//! other facts are (decision 0110). Windows lists it
//! (`monitors_windows.rs`); elsewhere the list is empty for now, and
//! `std.window` takes the whole monitor.

#[cfg(windows)]
#[path = "monitors_windows.rs"]
mod system;

/// A monitor as the system lists it: its rectangle and its work area,
/// each as x, y, width and height in pixels on the desktop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Screen {
    pub bounds: [i32; 4],
    pub work: [i32; 4],
}

/// The monitors the system lists with their work areas, in its order;
/// none where it doesn't say.
pub fn work_areas() -> Vec<Screen> {
    #[cfg(windows)]
    {
        system::read()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the machine has, each work area lies inside its monitor,
    /// and has some room left.
    #[test]
    fn work_areas_lie_inside_their_monitors() {
        for s in work_areas() {
            let ([x, y, w, h], [wx, wy, ww, wh]) = (s.bounds, s.work);
            assert!(ww > 0 && wh > 0, "{s:?}");
            assert!(wx >= x && wy >= y, "{s:?}");
            assert!(wx + ww <= x + w && wy + wh <= y + h, "{s:?}");
        }
    }
}
