// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The machine's events (spec 14.25): what the system says, read as
//! changes. Nothing here plugs, unplugs or mounts anything: the tests
//! read made-up messages, and a listener only listens.

use super::*;

#[test]
fn a_device_interface_path_is_its_device_instance() {
    let table = [
        (
            r"\\?\USB#VID_0781&PID_5567#4C530001#{a5dcbf10-6530-11d2-901f-00c04fb951ed}",
            r"USB\VID_0781&PID_5567\4C530001",
        ),
        (
            r"\\?\usbstor#disk&ven_sandisk&prod_cruzer#4c53&0#{53f56307-b6bf-11d0-94f2-00a0c91efb8b}",
            r"USBSTOR\DISK&VEN_SANDISK&PROD_CRUZER\4C53&0",
        ),
        (
            r"\??\HID#VID_046D&PID_C52B&MI_00#7&1",
            r"HID\VID_046D&PID_C52B&MI_00\7&1",
        ),
        ("", ""),
    ];
    for (path, id) in table {
        assert_eq!(device_id(path), id, "{path}");
    }
}

#[test]
fn a_unit_mask_names_its_drives() {
    assert_eq!(drives(0), Vec::<String>::new());
    assert_eq!(drives(1), [r"A:\"]);
    assert_eq!(drives(1 << 4 | 1 << 25), [r"E:\", r"Z:\"]);
    // Bits past Z name no drive.
    assert_eq!(drives(1 << 26 | 1 << 31), Vec::<String>::new());
}

#[test]
fn a_kernel_uevent_of_a_usb_device_or_disk_is_a_change() {
    let message = |head: &str, fields: &[&str]| {
        let mut m = head.as_bytes().to_vec();
        for f in fields {
            m.push(0);
            m.extend_from_slice(f.as_bytes());
        }
        m.push(0);
        m
    };
    let usb = "/devices/pci0000:00/0000:00:14.0/usb1/1-2";
    let added = message(
        &format!("add@{usb}"),
        &[
            "ACTION=add",
            &format!("DEVPATH={usb}"),
            "SUBSYSTEM=usb",
            "DEVTYPE=usb_device",
            "SEQNUM=4211",
        ],
    );
    assert_eq!(uevent(&added), Some(Change::DeviceAdded(usb.to_string())));
    let disk =
        "/devices/pci0000:00/0000:00:14.0/usb1/1-2/1-2:1.0/host6/target6:0:0/6:0:0:0/block/sdb";
    let removed = message(
        &format!("remove@{disk}"),
        &[
            "ACTION=remove",
            &format!("DEVPATH={disk}"),
            "SUBSYSTEM=block",
            "DEVTYPE=disk",
        ],
    );
    assert_eq!(
        uevent(&removed),
        Some(Change::DeviceRemoved(disk.to_string()))
    );
    // A USB interface, a partition, a power supply's change, udev's own
    // message and noise: no device change.
    for m in [
        message(
            "add@/x",
            &[
                "ACTION=add",
                "DEVPATH=/x",
                "SUBSYSTEM=usb",
                "DEVTYPE=usb_interface",
            ],
        ),
        message(
            "add@/p",
            &[
                "ACTION=add",
                "DEVPATH=/p",
                "SUBSYSTEM=block",
                "DEVTYPE=partition",
            ],
        ),
        message(
            "change@/b",
            &[
                "ACTION=change",
                "SUBSYSTEM=power_supply",
                "POWER_SUPPLY_CAPACITY=41",
            ],
        ),
        message(
            "libudev",
            &[
                "ACTION=add",
                "DEVPATH=/u",
                "SUBSYSTEM=usb",
                "DEVTYPE=usb_device",
            ],
        ),
        b"\xff\xfe".to_vec(),
        Vec::new(),
    ] {
        assert_eq!(uevent(&m), None);
    }
}

#[test]
fn only_a_change_of_power_is_told() {
    let mut power = Power::new();
    // The first reading is how the machine is.
    assert_eq!(power.source(true), None);
    assert_eq!(power.level(80), None);
    assert_eq!(power.source(true), None);
    assert_eq!(power.source(false), Some(Change::OnBattery));
    assert_eq!(power.source(true), Some(Change::PluggedIn));
    assert_eq!(power.level(80), None);
    assert_eq!(power.level(79), Some(Change::BatteryLevel(79)));
    assert_eq!(power.level(255), Some(Change::BatteryLevel(100)));
}

#[test]
fn volumes_that_came_and_went_are_told() {
    let list = |p: &[&str]| p.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let changes = volume_changes(&list(&["/", "/media/a"]), &list(&["/", "/media/b"]));
    assert_eq!(
        changes,
        [
            Change::VolumeUnmounted("/media/a".to_string()),
            Change::VolumeMounted("/media/b".to_string()),
        ]
    );
    assert!(volume_changes(&list(&["/"]), &list(&["/"])).is_empty());
}

#[test]
fn each_change_has_its_row() {
    assert_eq!(Change::DeviceAdded("X".into()).row(), ["DeviceAdded", "X"]);
    assert_eq!(
        Change::VolumeUnmounted(r"E:\".into()).row(),
        ["VolumeUnmounted", r"E:\"]
    );
    assert_eq!(Change::OnBattery.row(), ["OnBattery", ""]);
    assert_eq!(Change::BatteryLevel(41).row(), ["BatteryLevel", "41"]);
    assert_eq!(Change::Sleeping.row(), ["Sleeping", ""]);
    assert_eq!(Change::Woke.row(), ["Woke", ""]);
    assert_eq!(Change::EndingSession(true).row(), ["EndingSession", "true"]);
    assert_eq!(
        Change::EndingSession(false).row(),
        ["EndingSession", "false"]
    );
}

/// Each window message Windows sends for sleep, waking and the session
/// ending, as its change: made-up messages, so nothing sleeps or ends.
#[test]
fn sleep_wake_and_the_sessions_end_are_changes() {
    use session::*;
    let (power, ask) = (WM_POWERBROADCAST, WM_QUERYENDSESSION);
    let (sleep, wake) = (PBT_APMSUSPEND as usize, PBT_APMRESUMEAUTOMATIC as usize);
    let logoff = ENDSESSION_LOGOFF as isize;
    let ending = |by_user| Some(Change::EndingSession(by_user));
    let table = [
        (power, sleep, 0, Some(Change::Sleeping)),
        (power, wake, 0, Some(Change::Woke)),
        (ask, 0, 0, ending(false)),
        (ask, 0, logoff, ending(true)),
        // `ENDSESSION_CLOSEAPP`: Windows closes the program to update it.
        (ask, 0, 1, ending(false)),
        (ask, 0, logoff | 1, ending(true)),
        // The resume told only when a user is there, a power setting's
        // change, `WM_ENDSESSION` and `WM_DEVICECHANGE`: no change here.
        (power, 0x0007, 0, None),
        (power, 0x8013, 1, None),
        (0x0016, 1, logoff, None),
        (0x0219, sleep, 0, None),
    ];
    for (msg, wparam, lparam, change) in table {
        assert_eq!(
            session_change(msg, wparam, lparam),
            change,
            "{msg:#x} {wparam:#x}"
        );
    }
}

/// The values `session_change` reads are Windows' own.
#[cfg(windows)]
#[test]
fn the_session_messages_are_windows_own() {
    use windows_sys::Win32::UI::WindowsAndMessaging as w;
    assert_eq!(session::WM_QUERYENDSESSION, w::WM_QUERYENDSESSION);
    assert_eq!(session::WM_POWERBROADCAST, w::WM_POWERBROADCAST);
    assert_eq!(session::PBT_APMSUSPEND, w::PBT_APMSUSPEND);
    assert_eq!(session::PBT_APMRESUMEAUTOMATIC, w::PBT_APMRESUMEAUTOMATIC);
    assert_eq!(session::ENDSESSION_LOGOFF, w::ENDSESSION_LOGOFF);
}

/// A listener opened here hears what the system's listener tells, in
/// order, a device's repeat once but the session's end each time;
/// closed, it hears nothing more. Only made-up changes are told, and
/// only to this program's listeners.
#[test]
fn every_listener_hears_each_change_in_order() {
    let (a, b) = (open(), open());
    if cfg!(any(windows, target_os = "linux")) {
        assert!(a > 0 && b > a, "{a} {b}");
    } else {
        assert_eq!((a, b), (0, 0));
        return;
    }
    let told = [
        Change::DeviceAdded("TEST\\KAVACH\\1".into()),
        Change::DeviceAdded("TEST\\KAVACH\\1".into()),
        Change::BatteryLevel(-7),
        Change::EndingSession(true),
        Change::EndingSession(true),
    ];
    for c in told {
        tell(c);
    }
    for id in [a, b] {
        let heard: Vec<Change> = std::iter::from_fn(|| next(id)).collect();
        // A real change the machine told meanwhile may come between.
        let ours: Vec<&Change> = (heard.iter())
            .filter(|c| {
                matches!(c, Change::DeviceAdded(t) if t.starts_with("TEST"))
                    || **c == Change::BatteryLevel(-7)
                    || **c == Change::EndingSession(true)
            })
            .collect();
        assert_eq!(
            ours,
            [
                &Change::DeviceAdded("TEST\\KAVACH\\1".into()),
                &Change::BatteryLevel(-7),
                &Change::EndingSession(true),
                &Change::EndingSession(true),
            ]
        );
    }
    close(a);
    assert!(!is_open(a) && is_open(b));
    tell(Change::DeviceRemoved("TEST\\KAVACH\\1".into()));
    assert_eq!(next(a), None);
    close(b);
}
