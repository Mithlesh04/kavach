// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.notify(title, text)` (spec 14.30, decision 0199): a message
//! among the system's notifications. Windows shows a toast
//! (`notify_windows.rs`); the toast's text and the name it is shown under
//! are made here, apart from the calls, so they are tested on every
//! system without showing anything.
//!
//! Linux is not built yet: it will send `Notify` to
//! `org.freedesktop.Notifications` on the session's D-Bus, once
//! `runtime/process` has D-Bus (to-do step 7 item 2, task 09), in a
//! `notify_linux.rs` chosen below as Windows' file is. macOS is not built
//! either. Until then both fail with the reason `NOT_BUILT`.

#[cfg(windows)]
#[path = "notify_windows.rs"]
mod system;

/// Why a notification fails where none is built yet.
#[cfg(not(windows))]
const NOT_BUILT: &str = "notifications aren't built on this system yet";

/// Shows `title` and `text` among the system's notifications. Gives
/// back once the system has it; never waits for the person.
#[cfg(windows)]
pub fn show(title: &str, text: &str) -> Result<(), String> {
    let name = program_name();
    system::show(&app_id(&name), &name, &toast_xml(title, text))
}

/// Not built yet on Linux and macOS (above).
#[cfg(not(windows))]
pub fn show(_title: &str, _text: &str) -> Result<(), String> {
    Err(NOT_BUILT.to_string())
}

/// The name a notification is shown under: the executable's file name
/// without `.exe`, so `kavach` under `kavach run`.
#[cfg(windows)]
fn program_name() -> String {
    let exe = std::env::current_exe().ok();
    let stem = exe.as_deref().and_then(std::path::Path::file_stem);
    stem.map_or_else(|| "program".into(), |s| s.to_string_lossy().into_owned())
}

/// The id Windows knows the program by (its AppUserModelID):
/// `Kavach.` and `name` with every character but ASCII letters, digits,
/// `-` and `_` made `_`, as an id holds no spaces or dots of its own;
/// at most 128 characters in all.
#[cfg(any(windows, test))]
fn app_id(name: &str) -> String {
    let kept = name.chars().take(120).map(|c| match c {
        'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
        _ => '_',
    });
    let kept: String = kept.collect();
    format!("Kavach.{}", if kept.is_empty() { "program" } else { &kept })
}

/// The toast Windows is given: the title, then the text, each plain
/// text in XML.
#[cfg(any(windows, test))]
fn toast_xml(title: &str, text: &str) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        escaped(title),
        escaped(text)
    )
}

/// `text` as XML's text: the five marks written as entities, so nothing
/// is read as markup, and the characters XML 1.0 can't hold (control
/// characters other than tabs and line breaks, U+FFFE, U+FFFF) left out.
#[cfg(any(windows, test))]
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(c),
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Markup in the title or text is shown as it is, never read; what
    /// XML can't hold is left out, and line breaks stay.
    #[test]
    fn text_is_plain_in_the_toast() {
        let cases = [
            ("Done", "Done"),
            ("a < b & c > d", "a &lt; b &amp; c &gt; d"),
            ("\"it's\"", "&quot;it&apos;s&quot;"),
            ("<text>x</text>", "&lt;text&gt;x&lt;/text&gt;"),
            ("one\ntwo\tthree", "one\ntwo\tthree"),
            ("a\0b\u{7}c\u{1b}d\u{fffe}", "abcd"),
            ("नमस्ते 👋", "नमस्ते 👋"),
            ("", ""),
        ];
        for (text, want) in cases {
            assert_eq!(escaped(text), want, "{text:?}");
        }
        let xml = toast_xml("Export <done>", "Saved a&b.csv");
        assert_eq!(
            xml,
            "<toast><visual><binding template=\"ToastGeneric\"><text>Export &lt;done&gt;</text><text>Saved a&amp;b.csv</text></binding></visual></toast>"
        );
    }

    /// The id Windows knows a program by: `Kavach.` and its name, with
    /// spaces, dots and other marks made `_`, never empty or too long.
    #[test]
    fn the_program_is_known_by_a_plain_id() {
        let cases = [
            ("shop", "Kavach.shop"),
            ("kavach", "Kavach.kavach"),
            ("my game.v2", "Kavach.my_game_v2"),
            ("a-b_c", "Kavach.a-b_c"),
            ("खाता", "Kavach.____"),
            ("", "Kavach.program"),
        ];
        for (name, want) in cases {
            assert_eq!(app_id(name), want, "{name:?}");
        }
        assert_eq!(app_id(&"x".repeat(500)).len(), 127);
    }

    /// Where no notifications are built, the call fails and shows
    /// nothing. On Windows a real toast would show, so it isn't called.
    #[cfg(not(windows))]
    #[test]
    fn unbuilt_systems_say_so() {
        assert_eq!(show("Done", "Saved"), Err(NOT_BUILT.to_string()));
    }
}
