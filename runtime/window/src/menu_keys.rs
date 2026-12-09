// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A menu's commands and shortcuts (spec 14.22.9), worked out without
//! the system: the command number of each item, the shortcuts that pick
//! them, each key by its place as a scan code, and the text a menu shows
//! for a shortcut. `menus_windows.rs` builds Windows' menus from these.

use crate::events::{ALT, CTRL, META, SHIFT};
use crate::menus::MenuItem;

/// A key held with modifiers: the key's scan code, `0xE000` added for an
/// extended key, and the modifiers' bits as `events` numbers them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shortcut {
    pub(crate) place: u16,
    pub(crate) modifiers: u8,
}

/// The keys a shortcut may name (spec 14.22.9): each one's name, its scan
/// code (set 1, as Windows gives it), and the text a menu shows for it.
const KEYS: &[(&str, u16, &str)] = &[
    ("Escape", 0x01, "Esc"),
    ("Minus", 0x0C, "-"),
    ("Equal", 0x0D, "="),
    ("Backspace", 0x0E, "Backspace"),
    ("Tab", 0x0F, "Tab"),
    ("BracketLeft", 0x1A, "["),
    ("BracketRight", 0x1B, "]"),
    ("Enter", 0x1C, "Enter"),
    ("Semicolon", 0x27, ";"),
    ("Quote", 0x28, "'"),
    ("Backquote", 0x29, "`"),
    ("Backslash", 0x2B, "\\"),
    ("Comma", 0x33, ","),
    ("Period", 0x34, "."),
    ("Slash", 0x35, "/"),
    ("Space", 0x39, "Space"),
    ("Home", 0xE047, "Home"),
    ("ArrowUp", 0xE048, "Up"),
    ("PageUp", 0xE049, "PgUp"),
    ("ArrowLeft", 0xE04B, "Left"),
    ("ArrowRight", 0xE04D, "Right"),
    ("End", 0xE04F, "End"),
    ("ArrowDown", 0xE050, "Down"),
    ("PageDown", 0xE051, "PgDn"),
    ("Insert", 0xE052, "Ins"),
    ("Delete", 0xE053, "Del"),
];

/// The letters by their place on the keyboard, row by row, with each
/// row's first scan code.
const LETTER_ROWS: [(&str, u16); 3] =
    [("QWERTYUIOP", 0x10), ("ASDFGHJKL", 0x1E), ("ZXCVBNM", 0x2C)];

/// A key's scan code and the text a menu shows for it, from its name.
fn key(name: &str) -> Option<(u16, String)> {
    if let Some((_, code, shown)) = KEYS.iter().find(|(k, ..)| *k == name) {
        return Some((*code, shown.to_string()));
    }
    if let Some(letter) = name.strip_prefix("Key").filter(|l| l.len() == 1) {
        let (row, first) = LETTER_ROWS.iter().find(|(r, _)| r.contains(letter))?;
        let at = row.find(letter)? as u16;
        return Some((first + at, letter.to_string()));
    }
    if let Some(digit) = name.strip_prefix("Digit").filter(|d| d.len() == 1) {
        let d: u16 = digit.parse().ok()?;
        // 1 to 9, then 0, along the top row.
        return Some((if d == 0 { 0x0B } else { 0x01 + d }, digit.to_string()));
    }
    let f: u16 = name.strip_prefix('F')?.parse().ok()?;
    let code = match f {
        1..=10 => 0x3A + f,
        11 | 12 => 0x4C + f,
        13..=23 => 0x57 + f,
        24 => 0x76,
        _ => return None,
    };
    Some((code, name.to_string()))
}

/// A shortcut from its text, as `Ctrl+Shift+KeyZ`, and the text a menu
/// shows for it, as `Ctrl+Shift+Z`; `None` for no shortcut or one 14.22.9
/// doesn't allow.
pub(crate) fn shortcut_of(text: &str) -> Option<(Shortcut, String)> {
    let mut parts: Vec<&str> = text.split('+').collect();
    let (place, key_shown) = key(parts.pop()?)?;
    let mut modifiers = 0;
    let mut shown = Vec::new();
    for m in parts {
        let (bit, name) = match m {
            "Ctrl" => (CTRL, "Ctrl"),
            "Shift" => (SHIFT, "Shift"),
            "Alt" => (ALT, "Alt"),
            "Meta" => (META, "Win"),
            _ => return None,
        };
        if modifiers & bit != 0 {
            return None;
        }
        modifiers |= bit;
        shown.push(name);
    }
    shown.push(&key_shown);
    Some((Shortcut { place, modifiers }, shown.join("+")))
}

/// The ids of the items that can be picked, in order: an item's command
/// number is its place here plus 1, as Windows takes no command 0.
pub(crate) fn commands(items: &[MenuItem]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        match item {
            MenuItem::Item { id, .. } => out.push(id.clone()),
            MenuItem::Submenu { items, .. } => out.extend(commands(items)),
            MenuItem::Separator => {}
        }
    }
    out
}

/// The id command number `command` picks, as `commands` numbers `ids`.
pub(crate) fn command_id(ids: &[String], command: usize) -> Option<&String> {
    ids.get(command.checked_sub(1)?)
}

/// The key a key message's `lparam` names, as `Shortcut` places it: the
/// scan code in bits 16 to 23, and `0xE000` added when bit 24 says the
/// key is extended.
pub(crate) fn place_of(lparam: isize) -> u16 {
    let scan = (lparam >> 16) as u16 & 0xFF;
    if lparam >> 24 & 1 == 1 {
        scan | 0xE000
    } else {
        scan
    }
}

/// The id the key at `place`, with `modifiers` held, picks from `keys`.
pub(crate) fn key_id(keys: &[(Shortcut, String)], place: u16, modifiers: u8) -> Option<&String> {
    let now = Shortcut { place, modifiers };
    keys.iter().find(|(s, _)| *s == now).map(|(_, id)| id)
}

/// The shortcuts that pick an item, with its id: only enabled items, in
/// enabled submenus, give one.
pub(crate) fn shortcuts(items: &[MenuItem]) -> Vec<(Shortcut, String)> {
    let mut out = Vec::new();
    for item in items {
        match item {
            MenuItem::Item {
                id,
                shortcut,
                enabled: true,
                ..
            } => {
                if let Some((s, _)) = shortcut_of(shortcut) {
                    out.push((s, id.clone()));
                }
            }
            MenuItem::Submenu {
                items,
                enabled: true,
                ..
            } => out.extend(shortcuts(items)),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_their_scan_codes_and_shown_names() {
        let cases = [
            ("Ctrl+KeyS", 0x1F, CTRL, "Ctrl+S"),
            ("Ctrl+Shift+KeyZ", 0x2C, CTRL | SHIFT, "Ctrl+Shift+Z"),
            ("KeyQ", 0x10, 0, "Q"),
            ("KeyP", 0x19, 0, "P"),
            ("KeyM", 0x32, 0, "M"),
            ("Alt+Digit1", 0x02, ALT, "Alt+1"),
            ("Digit0", 0x0B, 0, "0"),
            ("F1", 0x3B, 0, "F1"),
            ("F10", 0x44, 0, "F10"),
            ("F11", 0x57, 0, "F11"),
            ("F12", 0x58, 0, "F12"),
            ("F13", 0x64, 0, "F13"),
            ("F23", 0x6E, 0, "F23"),
            ("F24", 0x76, 0, "F24"),
            ("Meta+ArrowLeft", 0xE04B, META, "Win+Left"),
            ("Delete", 0xE053, 0, "Del"),
            ("Ctrl+Backslash", 0x2B, CTRL, "Ctrl+\\"),
        ];
        for (text, place, modifiers, shown) in cases {
            let want = (Shortcut { place, modifiers }, shown.to_string());
            assert_eq!(shortcut_of(text), Some(want), "{text}");
        }
    }

    #[test]
    fn shortcuts_the_spec_refuses_give_none() {
        for text in [
            "",
            "Ctrl+",
            "Ctrl+S",
            "Ctrl+Ctrl+KeyS",
            "Hyper+KeyS",
            "F0",
            "F25",
        ] {
            assert_eq!(shortcut_of(text), None, "{text}");
        }
    }

    #[test]
    fn commands_and_shortcuts_follow_the_items() {
        let item = |id: &str, shortcut: &str, enabled| MenuItem::Item {
            id: id.into(),
            label: id.into(),
            shortcut: shortcut.into(),
            enabled,
            checked: false,
        };
        let menu = [
            MenuItem::Submenu {
                label: "File".into(),
                enabled: true,
                items: vec![item("open", "Ctrl+KeyO", true), MenuItem::Separator],
            },
            MenuItem::Submenu {
                label: "Old".into(),
                enabled: false,
                items: vec![item("old", "Ctrl+KeyL", true)],
            },
            item("save", "Ctrl+KeyS", false),
            item("help", "F1", true),
        ];
        assert_eq!(commands(&menu), ["open", "old", "save", "help"]);
        let keys: Vec<String> = shortcuts(&menu).into_iter().map(|(_, id)| id).collect();
        assert_eq!(keys, ["open", "help"]);
    }

    /// The menu of the hand check of 2026-12-09: an item in a submenu of
    /// a submenu has its own command, and `Ctrl+KeyN` picks `new`.
    #[test]
    fn a_nested_item_and_a_shortcut_pick_their_ids() {
        let item = |id: &str, shortcut: &str, enabled| MenuItem::Item {
            id: id.into(),
            label: id.into(),
            shortcut: shortcut.into(),
            enabled,
            checked: false,
        };
        let more = MenuItem::Submenu {
            label: "More".into(),
            enabled: true,
            items: vec![item("inner", "", true)],
        };
        let file = MenuItem::Submenu {
            label: "File".into(),
            enabled: true,
            items: vec![
                item("new", "Ctrl+KeyN", true),
                item("open", "", false),
                MenuItem::Separator,
                item("grid", "", true),
                more,
                MenuItem::Separator,
                item("quit", "Ctrl+KeyQ", true),
            ],
        };
        let ids = commands(std::slice::from_ref(&file));
        let picks: Vec<_> = (0..7).map(|c| command_id(&ids, c).cloned()).collect();
        let want = [
            None,
            Some("new"),
            Some("open"),
            Some("grid"),
            Some("inner"),
            Some("quit"),
            None,
        ];
        assert_eq!(picks, want.map(|w| w.map(String::from)));
        let keys = shortcuts(&[file]);
        // N's key goes down, with Ctrl, then with Ctrl and Shift.
        let n = place_of(0x0031_0001);
        assert_eq!(key_id(&keys, n, CTRL).map(String::as_str), Some("new"));
        assert_eq!(key_id(&keys, n, CTRL | SHIFT), None);
        assert_eq!(key_id(&keys, n, 0), None);
    }

    #[test]
    fn a_key_message_gives_its_place() {
        // Delete, an extended key, and the Q key, repeated.
        assert_eq!(place_of(0x0153_0001), 0xE053);
        assert_eq!(place_of(0x4010_0001), 0x10);
    }
}
