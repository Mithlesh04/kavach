// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The screens connected to the machine (spec 14.22.3), read on the
//! event loop's thread when `window.monitors()` asks.

use kavach_runtime_process::monitors::{Screen, work_areas};
use std::sync::{Mutex, MutexGuard};
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;

/// How many numbers describe one screen.
pub const NUMBERS: usize = 11;

/// A screen: its name, and as numbers its position, its size, its scale,
/// 1 when it is the main one, its work area's position and size, and
/// its refresh rate in hertz (0 where the system doesn't say).
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub numbers: [f64; NUMBERS],
}

/// The screens, the main one first.
pub(crate) fn read(el: &ActiveEventLoop) -> Vec<Monitor> {
    let main = el.primary_monitor();
    let areas = work_areas();
    let mut all: Vec<Monitor> = (el.available_monitors())
        .map(|m| described(&m, main.as_ref() == Some(&m), &areas))
        .collect();
    main_first(&mut all);
    all
}

fn described(m: &MonitorHandle, main: bool, areas: &[Screen]) -> Monitor {
    let (at, size) = (m.position(), m.size());
    let own = [
        f64::from(at.x),
        f64::from(at.y),
        f64::from(size.width),
        f64::from(size.height),
    ];
    let work = work_area((at.x, at.y), areas).map_or(own, |w| w.map(f64::from));
    let hertz = m
        .refresh_rate_millihertz()
        .map_or(0.0, |mhz| f64::from(mhz) / 1000.0);
    Monitor {
        name: m.name().unwrap_or_default(),
        numbers: [
            own[0],
            own[1],
            own[2],
            own[3],
            m.scale_factor(),
            if main { 1.0 } else { 0.0 },
            work[0],
            work[1],
            work[2],
            work[3],
            hertz,
        ],
    }
}

/// The work area of the monitor whose top-left corner is `at`, from the
/// system's list: `winit` and the system name the same monitor by where
/// it is. None when the list has no monitor there, as where the system
/// doesn't say; the whole monitor is taken then.
pub fn work_area(at: (i32, i32), areas: &[Screen]) -> Option<[i32; 4]> {
    (areas.iter())
        .find(|s| (s.bounds[0], s.bounds[1]) == at)
        .map(|s| s.work)
}

/// Puts the main screen first, keeping the others in the system's order.
pub fn main_first(all: &mut [Monitor]) {
    all.sort_by_key(|m| m.numbers[5] == 0.0);
}

/// The names of the screens last read, which `window.monitor_names_id`
/// gives after `monitors_id`, so the two always agree.
pub(crate) fn names() -> MutexGuard<'static, Vec<String>> {
    static NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
    NAMES.lock().unwrap_or_else(|e| e.into_inner())
}
