// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reading what a person types, unseen (`io.read_hidden`, spec 14.6,
//! decision 0036), for the interpreter and native code alike; and the
//! gamepads' buttons, for real pads and the fake ones of `kavach test`.

/// The buttons of the standard layout, by place (spec 14.26); button `k`
/// of a pad is bit `k` of its buttons.
pub const BUTTONS: [&str; 17] = [
    "South",
    "East",
    "North",
    "West",
    "LeftBumper",
    "RightBumper",
    "LeftTrigger",
    "RightTrigger",
    "Select",
    "Start",
    "Mode",
    "LeftStick",
    "RightStick",
    "DPadUp",
    "DPadDown",
    "DPadLeft",
    "DPadRight",
];

#[cfg(feature = "devices")]
use std::io::IsTerminal;

/// A line typed without being shown, when standard input is a terminal;
/// an ordinary line otherwise, so a pipe or a test can answer it. `None`
/// at the end of input.
pub fn read_hidden() -> Option<String> {
    #[cfg(feature = "devices")]
    if std::io::stdin().is_terminal() {
        return rpassword::read_password().ok();
    }
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim_end_matches(['\n', '\r']).to_string()),
    }
}
