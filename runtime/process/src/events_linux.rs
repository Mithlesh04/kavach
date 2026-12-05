// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The machine's events on Linux (spec 14.25): a thread of its own reads
//! the kernel's device messages (a netlink socket of `uevent`s, which any
//! user may read), and is woken when the mounts change
//! (`/proc/self/mounts`, which the kernel marks at each change). The
//! battery is read again at a power supply's message, or every 30
//! seconds, as some machines tell no message at each percent. Nothing
//! is changed. Each `unsafe` call has its `SAFETY:` comment.
#![allow(unsafe_code)]

use super::{Change, Power, tell, uevent, volume_changes, volume_paths};
use std::os::fd::AsRawFd;

/// How long to wait before reading the battery again, in milliseconds.
const BATTERY_EVERY_MS: i32 = 30_000;

/// Starts the listening thread; `false` when the kernel's messages can't
/// be read (a sandbox without netlink).
pub(super) fn start() -> bool {
    // SAFETY: a plain call that makes a socket; its result is checked.
    let socket = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            libc::NETLINK_KOBJECT_UEVENT,
        )
    };
    if socket < 0 {
        return false;
    }
    // SAFETY: an all-zero `sockaddr_nl` is a valid one, filled in below.
    let mut address: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    address.nl_family = libc::AF_NETLINK as libc::sa_family_t;
    // Group 1: the kernel's own messages.
    address.nl_groups = 1;
    let size = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
    // SAFETY: `address` is a whole `sockaddr_nl` of `size` bytes.
    let bound = unsafe { libc::bind(socket, (&raw const address).cast(), size) };
    let mounts = std::fs::File::open("/proc/self/mounts");
    let (0, Ok(mounts)) = (bound, mounts) else {
        // SAFETY: `socket` is ours, and closed once.
        unsafe { libc::close(socket) };
        return false;
    };
    let started = std::thread::Builder::new()
        .name("kavach-system-events".into())
        .spawn(move || listen(socket, &mounts));
    started.is_ok()
}

/// Reads the battery: each change from the last reading told.
fn battery(power: &mut Power) {
    // Percent, charging, on power, minutes left; nothing without one.
    let row = crate::parts::rows(8);
    if let [percent, _, on_power, ..] = &row[..] {
        let changes = [
            power.source(on_power == "true"),
            power.level(percent.parse().unwrap_or(0)),
        ];
        changes.into_iter().flatten().for_each(tell);
    }
}

/// Listens until the program ends.
fn listen(socket: libc::c_int, mounts: &std::fs::File) {
    let mut power = Power::new();
    battery(&mut power);
    let mut volumes = volume_paths();
    let mut message = vec![0u8; 16 * 1024];
    loop {
        let mut fds = [
            libc::pollfd {
                fd: socket,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: mounts.as_raw_fd(),
                events: libc::POLLPRI,
                revents: 0,
            },
        ];
        // SAFETY: `fds` is an array of two whole `pollfd`s.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), 2, BATTERY_EVERY_MS) };
        if ready < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return;
        }
        let mut read_battery = ready == 0;
        if fds[0].revents & libc::POLLIN != 0 {
            // SAFETY: `message` is writable for its whole length.
            let got = unsafe { libc::recv(socket, message.as_mut_ptr().cast(), message.len(), 0) };
            if let Ok(n @ 1..) = usize::try_from(got) {
                let m = &message[..n];
                if let Some(c) = uevent(m) {
                    tell(c);
                }
                read_battery |= (m.split(|&b| b == 0)).any(|f| f == b"SUBSYSTEM=power_supply");
            }
        }
        // The kernel marks the mounts' file at each change.
        if fds[1].revents & (libc::POLLPRI | libc::POLLERR) != 0 {
            let now = volume_paths();
            volume_changes(&volumes, &now).into_iter().for_each(tell);
            volumes = now;
        }
        if read_battery {
            battery(&mut power);
        }
    }
}
