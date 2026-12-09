// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The machine's events on Windows (spec 14.25): Windows tells device,
//! power and session changes only to windows, so a thread of its own
//! makes one that is never shown, and turns its messages into changes. A
//! top-level window, as a message-only one doesn't get the volumes' or
//! the session's broadcasts. It asks for every device interface
//! (`WM_DEVICECHANGE`), and the power source and battery level
//! (`WM_POWERBROADCAST`); sleep, waking and the session's end come to
//! every top-level window. Nothing is changed, and nothing is held up.
//! Each `unsafe` call has its `SAFETY:` comment.
#![allow(unsafe_code)]

use super::{Change, Power, device_id, drives, session_change, tell};
use std::mem::{offset_of, size_of};
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::{POWERBROADCAST_SETTING, RegisterPowerSettingNotification};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DBT_DEVICEARRIVAL, DBT_DEVICEREMOVECOMPLETE, DBT_DEVTYP_DEVICEINTERFACE,
    DBT_DEVTYP_VOLUME, DEV_BROADCAST_DEVICEINTERFACE_W, DEV_BROADCAST_HDR, DEV_BROADCAST_VOLUME,
    DEVICE_NOTIFY_ALL_INTERFACE_CLASSES, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW,
    DispatchMessageW, GetMessageW, MSG, PBT_POWERSETTINGCHANGE, RegisterClassExW,
    RegisterDeviceNotificationW, WM_DEVICECHANGE, WM_POWERBROADCAST, WNDCLASSEXW, WNDPROC,
};
use windows_sys::core::GUID;

/// `GUID_ACDC_POWER_SOURCE`: 0 on mains power, 1 on the battery, 2 on a
/// short-term source (a UPS).
const SOURCE: GUID = GUID::from_u128(0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548);
/// `GUID_BATTERY_PERCENTAGE_REMAINING`: the charge, 0 to 100.
const BATTERY: GUID = GUID::from_u128(0xa7ad8041_b45a_4cae_87a3_eecbb468a9e1);

/// The power as last heard: Windows tells each setting's value when
/// asked for it, then each change.
static POWER: Mutex<Power> = Mutex::new(Power::new());

/// Starts the listening thread; `false` when its window couldn't be made.
pub(super) fn start() -> bool {
    let (told, answer) = std::sync::mpsc::channel();
    let started = std::thread::Builder::new()
        .name("kavach-system-events".into())
        .spawn(move || {
            let made = window();
            let _ = told.send(made);
            if made {
                pump();
            }
        });
    started.is_ok() && answer.recv().unwrap_or(false)
}

/// A top-level window on this thread, never shown, of a class of its
/// own named `name`, whose messages go to `heard`; `None` when it
/// couldn't be made. Also the tray's (`tray_windows.rs`).
pub(crate) fn hidden_window(name: &str, heard: WNDPROC) -> Option<HWND> {
    let class: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a null name gives this program's own module; nothing is
    // loaded.
    let instance = unsafe { GetModuleHandleW(null()) };
    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: heard,
        hInstance: instance,
        lpszClassName: class.as_ptr(),
        ..Default::default()
    };
    // SAFETY: `wc` is filled in, and `class` outlives the call.
    if unsafe { RegisterClassExW(&wc) } == 0 {
        return None;
    }
    // SAFETY: the class was registered above; no style shows it, and it
    // has no parent, menu or creation data.
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    (!hwnd.is_null()).then_some(hwnd)
}

/// Makes the window, never shown, and asks for its notifications.
fn window() -> bool {
    let Some(hwnd) = hidden_window("KavachSystemEvents", Some(heard)) else {
        return false;
    };
    let filter = DEV_BROADCAST_DEVICEINTERFACE_W {
        dbcc_size: size_of::<DEV_BROADCAST_DEVICEINTERFACE_W>() as u32,
        dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE,
        ..Default::default()
    };
    let flags = DEVICE_NOTIFY_WINDOW_HANDLE | DEVICE_NOTIFY_ALL_INTERFACE_CLASSES;
    // SAFETY: `filter` is a whole DEV_BROADCAST_DEVICEINTERFACE_W of the
    // size it says, read during the call; with every interface class its
    // class is not read. The registration lasts as long as the window.
    unsafe { RegisterDeviceNotificationW(hwnd, (&raw const filter).cast(), flags) };
    for setting in [SOURCE, BATTERY] {
        // SAFETY: `hwnd` is this thread's window, and `setting` outlives
        // the call.
        unsafe { RegisterPowerSettingNotification(hwnd, &setting, DEVICE_NOTIFY_WINDOW_HANDLE) };
    }
    true
}

/// Hands this thread's messages to its windows until the program ends.
pub(crate) fn pump() {
    let mut msg = MSG::default();
    // SAFETY: `msg` is a whole MSG to fill; a null window takes every
    // message of this thread.
    while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
        // SAFETY: `msg` was filled by `GetMessageW` just above.
        unsafe { DispatchMessageW(&msg) };
    }
}

fn same(a: &GUID, b: &GUID) -> bool {
    (a.data1, a.data2, a.data3, a.data4) == (b.data1, b.data2, b.data3, b.data4)
}

/// The window's messages: device and power changes told, the rest as
/// any window answers them.
unsafe extern "system" fn heard(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if let Some(change) = session_change(msg, wparam, lparam) {
        tell(change);
        // `TRUE`: the machine may sleep, and the session may end.
        return 1;
    }
    let event = wparam as u32;
    if msg == WM_DEVICECHANGE
        && lparam != 0
        && matches!(event, DBT_DEVICEARRIVAL | DBT_DEVICEREMOVECOMPLETE)
    {
        // SAFETY: for these two events `lparam` points to a broadcast
        // that starts with a DEV_BROADCAST_HDR, kept for the call.
        unsafe { device(lparam as *const u8, event == DBT_DEVICEARRIVAL) };
        return 1;
    }
    if msg == WM_POWERBROADCAST && event == PBT_POWERSETTINGCHANGE && lparam != 0 {
        // SAFETY: for this event `lparam` points to a POWERBROADCAST_SETTING
        // whose `DataLength` bytes of data follow it, kept for the call.
        unsafe { power(lparam as *const u8) };
        return 1;
    }
    // SAFETY: the window's own message, passed on as it came.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// A device's interface or a volume came or went.
///
/// # Safety
/// `at` points to a whole device broadcast: its header, then the rest of
/// the `dbch_size` bytes it says.
unsafe fn device(at: *const u8, added: bool) {
    // SAFETY: every broadcast starts with its header (see above).
    let head = unsafe { at.cast::<DEV_BROADCAST_HDR>().read_unaligned() };
    let size = head.dbch_size as usize;
    match head.dbch_devicetype {
        DBT_DEVTYP_DEVICEINTERFACE => {
            let start = offset_of!(DEV_BROADCAST_DEVICEINTERFACE_W, dbcc_name);
            let n = size.saturating_sub(start) / 2;
            let units: Vec<u16> = (0..n)
                // SAFETY: the name's `n` UTF-16 units lie within the
                // `size` bytes the header gives; read one at a time.
                .map(|i| unsafe { at.add(start + 2 * i).cast::<u16>().read_unaligned() })
                .take_while(|&u| u != 0)
                .collect();
            let id = device_id(&String::from_utf16_lossy(&units));
            tell(if added {
                Change::DeviceAdded(id)
            } else {
                Change::DeviceRemoved(id)
            });
        }
        DBT_DEVTYP_VOLUME if size >= size_of::<DEV_BROADCAST_VOLUME>() => {
            // SAFETY: a volume's broadcast is a whole DEV_BROADCAST_VOLUME.
            let volume = unsafe { at.cast::<DEV_BROADCAST_VOLUME>().read_unaligned() };
            for path in drives(volume.dbcv_unitmask) {
                tell(if added {
                    Change::VolumeMounted(path)
                } else {
                    Change::VolumeUnmounted(path)
                });
            }
        }
        _ => {}
    }
}

/// A power setting's new value.
///
/// # Safety
/// `at` points to a POWERBROADCAST_SETTING followed by its data.
unsafe fn power(at: *const u8) {
    // SAFETY: the setting's fixed part is there (see above).
    let setting = unsafe { at.cast::<POWERBROADCAST_SETTING>().read_unaligned() };
    if setting.DataLength < 4 {
        return;
    }
    let start = offset_of!(POWERBROADCAST_SETTING, Data);
    // SAFETY: `DataLength` (at least 4) bytes of data follow the fixed part.
    let value = unsafe { at.add(start).cast::<u32>().read_unaligned() };
    let change = {
        let mut p = POWER.lock().unwrap_or_else(|e| e.into_inner());
        if same(&setting.PowerSetting, &SOURCE) {
            p.source(value == 0)
        } else if same(&setting.PowerSetting, &BATTERY) {
            p.level(i64::from(value))
        } else {
            None
        }
    };
    if let Some(c) = change {
        tell(c);
    }
}
