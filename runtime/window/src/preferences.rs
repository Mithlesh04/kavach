// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The desktop's preferences (spec 14.22.4, decision 0155): read by
//! `kavach_runtime_process::desktop`, which only reads them. The event
//! loop looks again when the first window opens, when the system's theme
//! changes and when a window gets the keyboard; if they changed since it
//! last looked, every open window gets one `PreferencesChanged`. Clicks
//! are counted (spec 14.22.2) with the double click it last saw.

use crate::events::{PREFERENCES_CHANGED, plain};
use crate::inbox::hub;
use kavach_runtime_process::desktop::{self, Preferences};
use std::sync::Mutex;
use std::time::Duration;

/// What the event loop saw when it last looked; `None` before the first
/// window opened.
static SEEN: Mutex<Option<Preferences>> = Mutex::new(None);

/// The preferences now, as the eleven numbers `std.window` reads.
pub fn preference_numbers() -> Vec<f64> {
    desktop::read().numbers().to_vec()
}

/// The double click's time and distance, as the event loop last saw
/// them; the defaults before it first looked.
pub(crate) fn click_limits() -> (Duration, f64) {
    let p = SEEN.lock().ok().and_then(|seen| *seen).unwrap_or_default();
    let time = Duration::from_millis(u64::from(p.double_click_ms));
    (time, f64::from(p.double_click_distance))
}

/// Whether `now` differs from what was seen last, which it replaces; the
/// first look is not a change.
fn differs(seen: &mut Option<Preferences>, now: Preferences) -> bool {
    let changed = seen.is_some_and(|before| before != now);
    *seen = Some(now);
    changed
}

/// Looks again, and gives each of `windows` a `PreferencesChanged` when
/// anything changed.
pub(crate) fn look(windows: impl Iterator<Item = i64>) {
    let now = desktop::read();
    let changed = match SEEN.lock() {
        Ok(mut seen) => differs(&mut seen, now),
        Err(_) => false,
    };
    if changed {
        for n in windows {
            hub().change(n, |inbox| {
                inbox.push(plain(PREFERENCES_CHANGED, 0.0, 0.0));
                true
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_change_after_the_first_look_is_one() {
        let light = Preferences::default();
        let dark = Preferences {
            dark: true,
            ..light
        };
        let mut seen = None;
        assert!(!differs(&mut seen, light));
        assert!(!differs(&mut seen, light));
        assert!(differs(&mut seen, dark));
        assert!(!differs(&mut seen, dark));
        let larger = Preferences {
            text_scale: 1.5,
            ..dark
        };
        assert!(differs(&mut seen, larger));
    }
}
