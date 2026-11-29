// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The screens connected to the machine (spec 14.22.3), read on the
//! event loop's thread when `window.monitors()` asks.

use std::sync::{Mutex, MutexGuard};
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;

/// A screen: its name, and as numbers its position, its size, its scale
/// and 1 when it is the main one.
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub numbers: [f64; 6],
}

/// The screens, the main one first.
pub(crate) fn read(el: &ActiveEventLoop) -> Vec<Monitor> {
    let main = el.primary_monitor();
    let mut all: Vec<Monitor> = (el.available_monitors())
        .map(|m| described(&m, main.as_ref() == Some(&m)))
        .collect();
    main_first(&mut all);
    all
}

fn described(m: &MonitorHandle, main: bool) -> Monitor {
    let (at, size) = (m.position(), m.size());
    Monitor {
        name: m.name().unwrap_or_default(),
        numbers: [
            f64::from(at.x),
            f64::from(at.y),
            f64::from(size.width),
            f64::from(size.height),
            m.scale_factor(),
            if main { 1.0 } else { 0.0 },
        ],
    }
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
