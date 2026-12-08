// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Each monitor's work area on Windows (spec 14.22.3, decision 0110):
//! `EnumDisplayMonitors` lists the monitors and `GetMonitorInfoW` reads
//! each one's rectangle and work area. Both only read. The rectangles
//! are in the same pixels as `winit`'s, as `winit` makes the program
//! aware of each monitor's scale before it lists them. Each `unsafe`
//! call has its `SAFETY:` comment.
#![allow(unsafe_code)]

use super::Screen;
use windows_sys::Win32::Foundation::{LPARAM, RECT, TRUE};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows_sys::core::BOOL;

pub(super) fn read() -> Vec<Screen> {
    let mut all: Vec<Screen> = Vec::new();
    let data = (&mut all as *mut Vec<Screen>) as LPARAM;
    // SAFETY: no device context and no clip rectangle, so every monitor
    // is listed. `each` is called only during this call, with `data`,
    // the address of `all`, which lives until the call returns and is
    // used by nothing else meanwhile.
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(each), data) };
    all
}

/// One monitor of the list: its rectangles added to `read`'s list.
unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    // SAFETY: `monitor` is the handle the system passes to this call;
    // `info` is a `MONITORINFO` with its size in `cbSize`, which the call
    // only fills.
    if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
        // SAFETY: `data` is the address of `read`'s list, alive and used
        // by nothing else until `EnumDisplayMonitors` returns.
        let all = unsafe { &mut *(data as *mut Vec<Screen>) };
        all.push(Screen {
            bounds: rect(info.rcMonitor),
            work: rect(info.rcWork),
        });
    }
    // Go on to the next monitor.
    TRUE
}

/// A rectangle's corner and size.
fn rect(r: RECT) -> [i32; 4] {
    [r.left, r.top, r.right - r.left, r.bottom - r.top]
}
