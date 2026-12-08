// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system's secret store (spec 14.30, decision 0202), for
//! `app.secret_get`, `secret_set` and `secret_remove`. Windows keeps the
//! values in its Credential Manager (`keychain_windows.rs`). The Secret
//! Service on Linux comes with D-Bus, as a `keychain_linux.rs` beside
//! these, and the Keychain on macOS isn't built; both say so. What may be
//! kept, and the arguments Windows is given, are worked out here, apart
//! from the calls, so they are tested on every system. No test reaches a
//! real store: under `kavach test` the interpreter keeps a fake one.

#[cfg(windows)]
#[path = "keychain_windows.rs"]
mod system;

/// The most bytes a value may have, on every system: Windows' limit for
/// a credential (`CRED_MAX_CREDENTIAL_BLOB_SIZE`).
pub const MOST_BYTES: usize = 2560;

/// Why `service` and `name` can't name an entry, or `value` can't be
/// kept; `None` when they can. The value is never part of the reason.
pub fn refused(service: &str, name: &str, value: Option<&str>) -> Option<String> {
    if service.is_empty() || name.is_empty() {
        return Some("a secret needs a service and a name, neither empty".to_string());
    }
    if service.contains('\0') || name.contains('\0') {
        return Some("a secret's service and name can't hold a NUL".to_string());
    }
    if service.contains('/') {
        return Some(format!("a secret's service can't hold `/`: `{service}`"));
    }
    match value {
        Some(v) if v.len() > MOST_BYTES => Some(format!(
            "a secret holds at most {MOST_BYTES} bytes, and this one has {}",
            v.len()
        )),
        _ => None,
    }
}

/// The value kept under `service` and `name`, or `None`.
pub fn get(service: &str, name: &str) -> Result<Option<String>, String> {
    match refused(service, name, None) {
        Some(why) => Err(why),
        None => system::get(service, name),
    }
}

/// Keeps `value` under `service` and `name`, in place of what was there.
pub fn set(service: &str, name: &str, value: &str) -> Result<(), String> {
    match refused(service, name, Some(value)) {
        Some(why) => Err(why),
        None => system::set(service, name, value),
    }
}

/// Removes what is kept under `service` and `name`; nothing kept there
/// is no error.
pub fn remove(service: &str, name: &str) -> Result<(), String> {
    match refused(service, name, None) {
        Some(why) => Err(why),
        None => system::remove(service, name),
    }
}

/// What Windows is given for an entry: its name, `service/name`, and its
/// user, `name`, each UTF-16 ended by a 0, and the value's UTF-8 bytes.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
struct Entry {
    target: Vec<u16>,
    user: Vec<u16>,
    blob: Vec<u8>,
}

#[cfg_attr(not(windows), allow(dead_code))]
fn entry(service: &str, name: &str, value: &str) -> Entry {
    let wide = |t: &str| t.encode_utf16().chain([0]).collect();
    Entry {
        target: wide(&format!("{service}/{name}")),
        user: wide(name),
        blob: value.as_bytes().to_vec(),
    }
}

/// The value a store gave back, as text: only UTF-8, as Kavach keeps it.
#[cfg_attr(not(windows), allow(dead_code))]
fn value_of(blob: Vec<u8>) -> Result<String, String> {
    String::from_utf8(blob).map_err(|_| "the secret kept there isn't UTF-8 text".to_string())
}

/// Linux and macOS: not built yet, so every call says so.
#[cfg(not(windows))]
mod system {
    fn missing() -> String {
        match cfg!(target_os = "macos") {
            true => "the secret store isn't built on macOS yet".to_string(),
            false => "the secret store isn't built on Linux yet: it comes with D-Bus".to_string(),
        }
    }

    pub(super) fn get(_: &str, _: &str) -> Result<Option<String>, String> {
        Err(missing())
    }

    pub(super) fn set(_: &str, _: &str, _: &str) -> Result<(), String> {
        Err(missing())
    }

    pub(super) fn remove(_: &str, _: &str) -> Result<(), String> {
        Err(missing())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What may name an entry and be kept; each refusal's reason.
    #[test]
    fn names_and_values_are_checked_first() {
        let long = "k".repeat(MOST_BYTES + 1);
        let cases: [(&str, &str, Option<&str>, Option<&str>); 9] = [
            ("Skyfall", "alice@example.com", Some("t0ken"), None),
            ("api.example.com", "a/b c", None, None),
            ("Skyfall", "token", Some(""), None),
            ("Skyfall", "token", Some(&long[1..]), None),
            ("Skyfall", "token", Some(&long), Some("at most 2560 bytes")),
            ("", "token", None, Some("neither empty")),
            ("Skyfall", "", None, Some("neither empty")),
            ("Sky/fall", "token", None, Some("can't hold `/`")),
            ("Skyfall", "to\0ken", None, Some("NUL")),
        ];
        for (service, name, value, want) in cases {
            let got = refused(service, name, value);
            match want {
                None => assert_eq!(got, None, "{service:?} {name:?}"),
                Some(part) => {
                    let got = got.expect("refused");
                    assert!(got.contains(part), "{got}");
                }
            }
        }
        // A refusal never shows the value.
        let why = refused("Skyfall", "token", Some(&long)).expect("refused");
        assert!(!why.contains("kkkk"), "{why}");
    }

    /// Refused names fail before any store is asked, on every system.
    #[test]
    fn refused_names_never_reach_the_store() {
        assert!(get("", "token").is_err_and(|e| e.contains("neither empty")));
        assert!(set("a/b", "token", "v").is_err_and(|e| e.contains("`/`")));
        assert!(remove("Skyfall", "").is_err_and(|e| e.contains("neither empty")));
    }

    /// The arguments Windows would get: the name `service/name` and the
    /// user, each ended by a 0, and the value's UTF-8 bytes. Built here,
    /// never passed to the system.
    #[test]
    fn windows_gets_the_name_the_user_and_utf8_bytes() {
        let e = entry("Skyfall", "ä@example.com", "pässword");
        let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
        assert_eq!(e.target, wide("Skyfall/ä@example.com"));
        assert_eq!(e.user, wide("ä@example.com"));
        assert_eq!(e.blob, "pässword".as_bytes());
        assert_eq!(e.target.last(), Some(&0));
        let empty = entry("S", "n", "");
        assert!(empty.blob.is_empty());
    }

    /// Only UTF-8 comes back as text; anything else is an error that
    /// doesn't show the bytes.
    #[test]
    fn only_utf8_values_come_back() {
        assert_eq!(value_of(b"t0ken".to_vec()), Ok("t0ken".to_string()));
        assert_eq!(value_of(Vec::new()), Ok(String::new()));
        // "hi" as UTF-16, as some other tools keep it.
        let got = value_of(vec![0x68, 0x00, 0x69, 0xD8]);
        assert!(got.is_err_and(|e| e.contains("isn't UTF-8")));
    }
}
