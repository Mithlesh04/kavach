// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What changes on the machine while the program runs (spec 14.25's
//! Events, decision 0112's stage 2): a device added or removed, a volume
//! mounted or unmounted, the power source and the battery's level, the
//! machine going to sleep and waking, and the session ending. It only
//! listens: nothing here changes the machine.
//!
//! One listener per program, started by the first `open`, hears the
//! system on a thread of its own (`events_windows.rs`, `events_linux.rs`)
//! and tells the inbox of every listener open, by its number, as a
//! child's lines are told (`lib.rs`).

use kavach_runtime_core::inbox::{Inbox, Waker};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

#[cfg(target_os = "linux")]
#[path = "events_linux.rs"]
mod listen;
#[cfg(windows)]
#[path = "events_windows.rs"]
mod listen;
#[cfg(windows)]
pub(crate) use listen::{hidden_window, pump};
// macOS and the others: not yet (spec 14.25's open questions).
#[cfg(not(any(target_os = "linux", windows)))]
mod listen {
    pub(super) fn start() -> bool {
        false
    }
}

/// One change on the machine, as `std.system`'s `SystemEvent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// A device plugged in, by the system's own name for it.
    DeviceAdded(String),
    DeviceRemoved(String),
    /// A volume came or went, by its path.
    VolumeMounted(String),
    VolumeUnmounted(String),
    OnBattery,
    PluggedIn,
    /// The battery's charge, 0 to 100.
    BatteryLevel(i64),
    /// The machine is going to sleep or hibernating.
    Sleeping,
    /// The machine woke from sleep or hibernation.
    Woke,
    /// The session is ending: the user logs off (`true`), or the machine
    /// shuts down or restarts.
    EndingSession(bool),
}

impl Change {
    /// The change as `system.kav` reads it: its name, then its text.
    pub fn row(&self) -> [String; 2] {
        let (name, text) = match self {
            Change::DeviceAdded(t) => ("DeviceAdded", t.clone()),
            Change::DeviceRemoved(t) => ("DeviceRemoved", t.clone()),
            Change::VolumeMounted(t) => ("VolumeMounted", t.clone()),
            Change::VolumeUnmounted(t) => ("VolumeUnmounted", t.clone()),
            Change::OnBattery => ("OnBattery", String::new()),
            Change::PluggedIn => ("PluggedIn", String::new()),
            Change::BatteryLevel(p) => ("BatteryLevel", p.to_string()),
            Change::Sleeping => ("Sleeping", String::new()),
            Change::Woke => ("Woke", String::new()),
            Change::EndingSession(logoff) => ("EndingSession", logoff.to_string()),
        };
        [name.to_string(), text]
    }

    /// Whether this change is told again right after the same one: sleep,
    /// waking and the session ending each happen anew.
    fn told_each_time(&self) -> bool {
        matches!(
            self,
            Change::Sleeping | Change::Woke | Change::EndingSession(_)
        )
    }
}

#[derive(Default)]
struct Listeners {
    inboxes: HashMap<i64, Inbox<Change>>,
    /// The last change told, so a repeat right after it is told once.
    last: Option<Change>,
    count: i64,
}

fn listeners() -> MutexGuard<'static, Listeners> {
    static LISTENERS: OnceLock<Mutex<Listeners>> = OnceLock::new();
    (LISTENERS.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner())
}

/// Starts listening: the listener's number, or 0 where this system's
/// events aren't available.
pub fn open() -> i64 {
    static STARTED: OnceLock<bool> = OnceLock::new();
    if !*STARTED.get_or_init(listen::start) {
        return 0;
    }
    let mut all = listeners();
    all.count += 1;
    let id = all.count;
    all.inboxes.insert(id, Inbox::default());
    id
}

/// Tells `change` to every listener open; the same device or volume
/// change twice in a row only once (Windows tells each of a device's
/// interfaces).
pub(crate) fn tell(change: Change) {
    let mut all = listeners();
    if all.last.as_ref() == Some(&change) && !change.told_each_time() {
        return;
    }
    all.last = Some(change.clone());
    // Told outside the lock: a waker may run a task's code.
    let inboxes: Vec<Inbox<Change>> = all.inboxes.values().cloned().collect();
    drop(all);
    for inbox in &inboxes {
        inbox.tell(change.clone());
    }
}

fn inbox(id: i64) -> Option<Inbox<Change>> {
    listeners().inboxes.get(&id).cloned()
}

/// How many changes listener `id` has had: noted before looking for one.
pub fn count(id: i64) -> u64 {
    inbox(id).map_or(0, |i| i.count())
}

/// Listener `id`'s next change, if one came.
pub fn next(id: i64) -> Option<Change> {
    inbox(id)?.next()
}

/// Calls `wake` at listener `id`'s next change after count `seen`;
/// `false` when one came already, or it is closed (look again now).
pub fn on_event(id: i64, seen: u64, wake: Waker) -> bool {
    inbox(id).is_some_and(|i| i.on_event(seen, wake))
}

/// Whether listener `id` is still open.
pub fn is_open(id: i64) -> bool {
    listeners().inboxes.contains_key(&id)
}

/// Lets listener `id` go: its changes are no longer kept. The system's
/// listener goes on for the next `open`.
pub fn close(id: i64) {
    listeners().inboxes.remove(&id);
}

/// The power as last heard, to tell only changes: the first reading of
/// each is how the machine is, not a change.
pub(crate) struct Power {
    on_power: Option<bool>,
    percent: Option<i64>,
}

impl Power {
    pub(crate) const fn new() -> Power {
        Power {
            on_power: None,
            percent: None,
        }
    }

    /// The machine runs on mains power (`true`) or its battery.
    pub(crate) fn source(&mut self, on_power: bool) -> Option<Change> {
        let was = self.on_power.replace(on_power);
        (was.is_some_and(|w| w != on_power)).then_some(if on_power {
            Change::PluggedIn
        } else {
            Change::OnBattery
        })
    }

    /// The battery's charge now.
    pub(crate) fn level(&mut self, percent: i64) -> Option<Change> {
        let percent = percent.clamp(0, 100);
        let was = self.percent.replace(percent);
        (was.is_some_and(|w| w != percent)).then_some(Change::BatteryLevel(percent))
    }
}

/// The volumes mounted and unmounted between two lists of their paths.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn volume_changes(before: &[String], after: &[String]) -> Vec<Change> {
    let gone = (before.iter())
        .filter(|p| !after.contains(p))
        .map(|p| Change::VolumeUnmounted(p.clone()));
    let came = (after.iter())
        .filter(|p| !before.contains(p))
        .map(|p| Change::VolumeMounted(p.clone()));
    gone.chain(came).collect()
}

/// The paths of the volumes mounted now, as `system.volumes()` gives them.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn volume_paths() -> Vec<String> {
    (crate::parts::rows(5).chunks(6))
        .filter_map(|r| r.first().cloned())
        .collect()
}

/// A device interface's path as its device's id, as Windows names the
/// device instance: `\\?\USB#VID_0781&PID_5567#4C53#{a5dcbf10-…}` is
/// `USB\VID_0781&PID_5567\4C53`.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn device_id(path: &str) -> String {
    let p = path.trim_start_matches(r"\\?\").trim_start_matches(r"\??\");
    let p = p.rfind("#{").map_or(p, |i| &p[..i]);
    p.replace('#', "\\").to_uppercase()
}

/// The drives a volume's unit mask names: bit 0 is `A:\`.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn drives(mask: u32) -> Vec<String> {
    (0..26u8)
        .filter(|b| mask & (1 << b) != 0)
        .map(|b| format!("{}:\\", char::from(b'A' + b)))
        .collect()
}

/// Windows' messages for sleep, waking and the session ending
/// (`windows_sys`'s values; the tests check them on Windows).
pub(crate) mod session {
    pub(crate) const WM_QUERYENDSESSION: u32 = 0x0011;
    pub(crate) const WM_POWERBROADCAST: u32 = 0x0218;
    pub(crate) const PBT_APMSUSPEND: u32 = 0x0004;
    pub(crate) const PBT_APMRESUMEAUTOMATIC: u32 = 0x0012;
    /// In `WM_QUERYENDSESSION`'s `lparam`: the user logs off.
    pub(crate) const ENDSESSION_LOGOFF: u32 = 0x8000_0000;
}

/// A window message as sleep, waking or the session ending; `None` for
/// any other. The session's end is told when Windows first asks whether
/// it may end, as the program may be ended soon after `WM_ENDSESSION`.
/// Waking is the resume Windows always sends, with or without a user.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn session_change(msg: u32, wparam: usize, lparam: isize) -> Option<Change> {
    use session::*;
    let logoff = ((lparam as u32) & ENDSESSION_LOGOFF) != 0;
    match (msg, wparam as u32) {
        (WM_POWERBROADCAST, PBT_APMSUSPEND) => Some(Change::Sleeping),
        (WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC) => Some(Change::Woke),
        (WM_QUERYENDSESSION, _) => Some(Change::EndingSession(logoff)),
        _ => None,
    }
}

/// A kernel uevent as a change: a USB device or a disk added or removed
/// (`add@/devices/…\0ACTION=add\0DEVPATH=/devices/…\0SUBSYSTEM=usb\0
/// DEVTYPE=usb_device\0…`); `None` for any other.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn uevent(message: &[u8]) -> Option<Change> {
    let text = String::from_utf8_lossy(message);
    let mut fields = text.split('\0');
    // The kernel's own messages start `action@path`; udev's, `libudev`.
    if !fields.next()?.contains('@') {
        return None;
    }
    let (mut action, mut path, mut subsystem, mut kind) = ("", "", "", "");
    for (key, value) in fields.filter_map(|f| f.split_once('=')) {
        match key {
            "ACTION" => action = value,
            "DEVPATH" => path = value,
            "SUBSYSTEM" => subsystem = value,
            "DEVTYPE" => kind = value,
            _ => {}
        }
    }
    let device = matches!((subsystem, kind), ("usb", "usb_device") | ("block", "disk"));
    match action {
        "add" if device => Some(Change::DeviceAdded(path.to_string())),
        "remove" if device => Some(Change::DeviceRemoved(path.to_string())),
        _ => None,
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
