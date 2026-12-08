// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests of the desktop portal's settings. The bus test starts a private
//! `dbus-daemon` of its own and serves a fake portal on it: it never talks
//! to the machine's own session bus.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use zbus::blocking::connection::Builder;
use zbus::zvariant::{OwnedValue, Value};

use super::*;

/// A value as the portal sends it.
fn owned(v: Value) -> OwnedValue {
    OwnedValue::try_from(v).expect("a value with no file descriptors")
}

#[test]
fn appearance_keys_are_read_as_the_portal_documents_them() {
    let accent = || Value::from((0.25, 0.5, 0.75));
    let table: [(&str, Value, Appearance); 12] = [
        (
            "color-scheme",
            Value::U32(1),
            Appearance {
                dark: Some(true),
                ..Default::default()
            },
        ),
        (
            "color-scheme",
            Value::U32(2),
            Appearance {
                dark: Some(false),
                ..Default::default()
            },
        ),
        // "No preference", and values not in the list, say nothing.
        ("color-scheme", Value::U32(0), Appearance::default()),
        ("color-scheme", Value::U32(7), Appearance::default()),
        ("color-scheme", Value::I32(1), Appearance::default()),
        (
            "contrast",
            Value::U32(1),
            Appearance {
                high_contrast: Some(true),
                ..Default::default()
            },
        ),
        ("contrast", Value::U32(0), Appearance::default()),
        (
            "reduced-motion",
            Value::U32(1),
            Appearance {
                reduced_motion: Some(true),
                ..Default::default()
            },
        ),
        (
            "accent-color",
            accent(),
            Appearance {
                accent: Some([0.25, 0.5, 0.75]),
                ..Default::default()
            },
        ),
        // A part outside 0 to 1 means no accent.
        (
            "accent-color",
            Value::from((0.25, 1.5, 0.75)),
            Appearance::default(),
        ),
        // A value wrapped once more is unwrapped.
        (
            "contrast",
            Value::Value(Box::new(Value::U32(1))),
            Appearance {
                high_contrast: Some(true),
                ..Default::default()
            },
        ),
        ("button-placement", Value::U32(1), Appearance::default()),
    ];
    for (key, value, want) in table {
        assert_eq!(
            Appearance::from_keys([(key, &value)]),
            want,
            "{key} {value:?}"
        );
    }
}

#[test]
fn the_portal_comes_before_gtk_where_it_says_something() {
    let gtk = Preferences {
        dark: true,
        reduced_motion: true,
        caret_blink_ms: 600,
        ..Preferences::default()
    };
    assert_eq!(Appearance::default().over(gtk), gtk);
    let portal = Appearance {
        dark: Some(false),
        accent: Some([1.0, 0.0, 0.0]),
        high_contrast: Some(true),
        reduced_motion: None,
    };
    let want = Preferences {
        dark: false,
        accent: [1.0, 0.0, 0.0],
        high_contrast: true,
        ..gtk
    };
    assert_eq!(portal.over(gtk), want);
}

#[test]
fn with_no_bus_the_portal_says_nothing() {
    let bus = Builder::address("unix:path=/no/such/kavach/bus");
    assert_eq!(read_bus(bus), Appearance::default());
}

/// A fake `org.freedesktop.portal.Settings` giving fixed values.
struct FakeSettings;

#[zbus::interface(name = "org.freedesktop.portal.Settings")]
impl FakeSettings {
    fn read_all(&self, namespaces: Vec<String>) -> HashMap<String, HashMap<String, OwnedValue>> {
        let keys = HashMap::from([
            ("color-scheme".to_string(), owned(Value::U32(1))),
            (
                "accent-color".to_string(),
                owned(Value::from((0.2, 0.4, 0.6))),
            ),
            ("contrast".to_string(), owned(Value::U32(1))),
            ("reduced-motion".to_string(), owned(Value::U32(0))),
        ]);
        let wanted = namespaces.iter().any(|n| n == APPEARANCE);
        (wanted.then(|| (APPEARANCE.to_string(), keys)))
            .into_iter()
            .collect()
    }
}

/// A private bus: `dbus-daemon` on a socket in a folder of its own, ended
/// when dropped.
struct PrivateBus {
    daemon: Child,
    dir: std::path::PathBuf,
    address: String,
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Starts a private bus; `None` where `dbus-daemon` isn't installed.
fn private_bus() -> Option<PrivateBus> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let dir = std::env::temp_dir().join(format!(
        "kavach-bus-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("bus.conf");
    let socket = dir.join("bus");
    std::fs::write(
        &config,
        format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\"\n \
             \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n\
             <busconfig>\n  <type>session</type>\n  <listen>unix:path={}</listen>\n  \
             <auth>EXTERNAL</auth>\n  <policy context=\"default\">\n    \
             <allow send_destination=\"*\" eavesdrop=\"true\"/>\n    <allow eavesdrop=\"true\"/>\n    \
             <allow own=\"*\"/>\n  </policy>\n</busconfig>\n",
            socket.display()
        ),
    )
    .unwrap();
    let started = Command::new("dbus-daemon")
        .arg(format!("--config-file={}", config.display()))
        .args(["--nofork", "--print-address"])
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut daemon) = started else {
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    };
    let mut address = String::new();
    let out = daemon.stdout.take().unwrap();
    BufReader::new(out).read_line(&mut address).unwrap();
    let address = address.trim().to_string();
    assert!(
        address.starts_with("unix:"),
        "dbus-daemon printed {address:?}"
    );
    Some(PrivateBus {
        daemon,
        dir,
        address,
    })
}

#[test]
fn the_portal_is_read_from_a_private_bus() {
    let Some(bus) = private_bus() else {
        eprintln!("skipped: no dbus-daemon on this machine");
        return;
    };
    // No portal on the bus yet: it says nothing.
    assert_eq!(
        read_bus(Builder::address(bus.address.as_str())),
        Appearance::default()
    );
    let _portal = (Builder::address(bus.address.as_str()).unwrap())
        .name(PORTAL)
        .unwrap()
        .serve_at(PATH, FakeSettings)
        .unwrap()
        .build()
        .expect("the fake portal on the private bus");
    let want = Appearance {
        dark: Some(true),
        accent: Some([0.2, 0.4, 0.6]),
        high_contrast: Some(true),
        reduced_motion: None,
    };
    assert_eq!(read_bus(Builder::address(bus.address.as_str())), want);
}
