// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop portal's appearance settings on Linux, for
//! `window.preferences()` (spec 14.22.4, decision 0198): one `ReadAll` call
//! to `org.freedesktop.portal.Settings` on the session bus, through `zbus`'s
//! blocking API, for the `org.freedesktop.appearance` namespace. What the
//! portal says comes before GTK's settings; what it doesn't say, or says as
//! "no preference", is left to them. With no bus, no portal, or no answer
//! within half a second, it says nothing.

use std::collections::HashMap;
use std::time::Duration;

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::{OwnedValue, Value};

use crate::desktop::Preferences;

/// The portal's well-known name, its object and its interface.
pub(crate) const PORTAL: &str = "org.freedesktop.portal.Desktop";
pub(crate) const PATH: &str = "/org/freedesktop/portal/desktop";
pub(crate) const SETTINGS: &str = "org.freedesktop.portal.Settings";
/// The namespace whose keys are read.
pub(crate) const APPEARANCE: &str = "org.freedesktop.appearance";

/// How long to wait for the portal before going on without it.
const WAIT: Duration = Duration::from_millis(500);

/// What the portal said: `None` for each setting it didn't.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Appearance {
    pub dark: Option<bool>,
    pub accent: Option<[f64; 3]>,
    pub high_contrast: Option<bool>,
    pub reduced_motion: Option<bool>,
}

impl Appearance {
    /// `prefs` with each setting the portal gave put in its place.
    pub fn over(self, prefs: Preferences) -> Preferences {
        Preferences {
            dark: self.dark.unwrap_or(prefs.dark),
            accent: self.accent.unwrap_or(prefs.accent),
            high_contrast: self.high_contrast.unwrap_or(prefs.high_contrast),
            reduced_motion: self.reduced_motion.unwrap_or(prefs.reduced_motion),
            ..prefs
        }
    }

    /// The settings from the `org.freedesktop.appearance` keys and values:
    /// `color-scheme` 1 is dark and 2 light; `contrast` 1 is high and
    /// `reduced-motion` 1 is reduced; `accent-color` is three numbers from 0
    /// to 1. Any other value, or another type, says nothing.
    pub fn from_keys<'a>(keys: impl IntoIterator<Item = (&'a str, &'a Value<'a>)>) -> Appearance {
        let mut out = Appearance::default();
        for (key, value) in keys {
            match (key, number(value)) {
                ("color-scheme", Some(1)) => out.dark = Some(true),
                ("color-scheme", Some(2)) => out.dark = Some(false),
                ("contrast", Some(1)) => out.high_contrast = Some(true),
                ("reduced-motion", Some(1)) => out.reduced_motion = Some(true),
                ("accent-color", _) => out.accent = colour(value),
                _ => {}
            }
        }
        out
    }
}

/// A value without the variants around it, as some portals wrap each value
/// once more.
fn inner<'v>(value: &'v Value<'v>) -> &'v Value<'v> {
    match value {
        Value::Value(v) => inner(v),
        v => v,
    }
}

/// A `u32` setting's number.
fn number(value: &Value) -> Option<u32> {
    match inner(value) {
        Value::U32(n) => Some(*n),
        _ => None,
    }
}

/// An `(ddd)` colour, each part from 0 to 1.
fn colour(value: &Value) -> Option<[f64; 3]> {
    let Value::Structure(s) = inner(value) else {
        return None;
    };
    let parts: Vec<f64> = (s.fields().iter())
        .map_while(|f| match inner(f) {
            Value::F64(x) if (0.0..=1.0).contains(x) => Some(*x),
            _ => None,
        })
        .collect();
    <[f64; 3]>::try_from(parts).ok()
}

/// What the portal says on the session bus; nothing with no bus.
pub fn read() -> Appearance {
    read_bus(Builder::session())
}

/// What the portal says on `bus`; nothing where it can't be reached.
pub fn read_bus(bus: zbus::Result<Builder>) -> Appearance {
    (bus.and_then(|b| b.method_timeout(WAIT).build()))
        .map(|conn| read_from(&conn))
        .unwrap_or_default()
}

/// What the portal on `conn`'s bus says; nothing with no portal.
pub fn read_from(conn: &Connection) -> Appearance {
    let reply = conn.call_method(
        Some(PORTAL),
        PATH,
        Some(SETTINGS),
        "ReadAll",
        &(vec![APPEARANCE],),
    );
    let body = reply.map(|m| m.body());
    let all = body.and_then(|b| b.deserialize::<HashMap<String, HashMap<String, OwnedValue>>>());
    match all.ok().and_then(|mut all| all.remove(APPEARANCE)) {
        Some(keys) => Appearance::from_keys(keys.iter().map(|(k, v)| (k.as_str(), &**v))),
        None => Appearance::default(),
    }
}

#[cfg(test)]
#[path = "portal_tests.rs"]
mod tests;
