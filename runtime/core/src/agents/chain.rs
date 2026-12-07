// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Audit records in a hash chain (spec 8.6, decision 0186): each record
//! ends with the SHA-256 of the one before, and, with a key, an Ed25519
//! signature. The hashing and signing are `ring`'s, which this crate
//! doesn't link: whoever runs the program gives them (`set_audit_seal`).

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// The `prev` of a file's first record.
pub const FIRST: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// SHA-256, and Ed25519 signing with a secret key (PKCS #8), as
/// `std.crypto` has them.
pub struct Seal {
    pub hash: fn(&[u8]) -> Vec<u8>,
    pub sign: Sign,
}

/// Signs data (the second) with a secret key (the first).
pub type Sign = fn(&[u8], &[u8]) -> Result<Vec<u8>, String>;

static SEAL: OnceLock<Seal> = OnceLock::new();

/// How records are hashed and signed; without it (a build with no
/// `std.crypto`), records carry no chain.
pub fn set_audit_seal(seal: Seal) {
    let _ = SEAL.set(seal);
}

/// The secret key that signs an agent's records. It never prints.
#[derive(Clone, Default)]
pub struct SigningKey(Vec<u8>);

impl std::fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SigningKey(<secret>)")
    }
}

/// The key in the environment variable `var`, as base64, or why it
/// can't be used (spec 8.6). The message never holds the value.
pub fn signing_key(var: &str) -> Result<SigningKey, String> {
    key_from(var, &std::env::var(var).unwrap_or_default())
}

/// The key `text` holds as base64, as `signing_key` reads it from `var`.
pub fn key_from(var: &str, text: &str) -> Result<SigningKey, String> {
    let why = |what: &str| format!("the audit log's signing key {var} {what} (spec 8.6)");
    if text.trim().is_empty() {
        return Err(why("is not set"));
    }
    let key = crate::base64::decode(text.trim(), false).map_err(|_| why("is not base64"))?;
    let seal = SEAL
        .get()
        .ok_or_else(|| why("can't be used: this build has no std.crypto"))?;
    (seal.sign)(&key, b"").map_err(|_| why("is not an Ed25519 secret key"))?;
    Ok(SigningKey(key))
}

/// The hash of the last record of each audit log this program writes.
static LAST: OnceLock<Mutex<HashMap<PathBuf, String>>> = OnceLock::new();

/// Appends `entry` (a record without its chain) to the audit log at
/// `path`, chained to the record before it and signed with `key`.
pub(super) fn append(
    path: &Path,
    entry: &str,
    json: bool,
    key: Option<&SigningKey>,
) -> Result<(), String> {
    let Some(seal) = SEAL.get() else {
        return write(path, entry);
    };
    let mut last = (LAST.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner());
    let prev = match last.get(path) {
        Some(h) => h.clone(),
        None => match last_record(path)? {
            Some(record) => hex(&(seal.hash)(&record)),
            None => FIRST.to_string(),
        },
    };
    let record = sealed(entry, json, &prev, key, seal)?;
    match write(path, &record) {
        Ok(()) => {
            last.insert(path.to_path_buf(), hex(&(seal.hash)(record.as_bytes())));
            Ok(())
        }
        Err(why) => {
            // Part of it may be there: read the file again next time.
            last.remove(path);
            Err(why)
        }
    }
}

/// `entry` with its `prev`, and its signature when there is a key.
fn sealed(
    entry: &str,
    json: bool,
    prev: &str,
    key: Option<&SigningKey>,
    seal: &Seal,
) -> Result<String, String> {
    let close = |line: &str, field: &str, value: &str| {
        let open = line.trim_end().strip_suffix('}').unwrap_or(line);
        format!("{open},\"{field}\":\"{value}\"}}\n")
    };
    let unsigned = if json {
        close(entry, "prev", prev)
    } else {
        format!("{entry}  prev: {prev}\n")
    };
    let Some(key) = key else {
        return Ok(unsigned);
    };
    let signature = (seal.sign)(&key.0, unsigned.as_bytes())?;
    let signature = crate::base64::encode(&signature, false, true);
    Ok(if json {
        close(&unsigned, "signature", &signature)
    } else {
        format!("{unsigned}  signature: {signature}\n")
    })
}

/// Appends `text` to the file at `path`.
fn write(path: &Path, text: &str) -> Result<(), String> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| e.to_string())
}

/// The last record of the file at `path`, read from its end; `None`
/// when there is none.
fn last_record(path: &Path) -> Result<Option<Vec<u8>>, String> {
    const WINDOW: u64 = 1 << 20;
    let mut f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let mut from = len.saturating_sub(WINDOW);
    loop {
        let mut bytes = Vec::new();
        f.seek(SeekFrom::Start(from))
            .and_then(|_| f.read_to_end(&mut bytes))
            .map_err(|e| e.to_string())?;
        if let Some(&(start, end)) = records(&bytes, from == 0).last() {
            return Ok(Some(bytes[start..end].to_vec()));
        }
        if from == 0 {
            return Ok(None);
        }
        from = 0;
    }
}

/// Where each record of `log` starts and ends: a line that doesn't
/// start with two spaces, and the lines after it that do. `whole`: `log`
/// starts at a line's start, so its first line counts.
pub(super) fn records(log: &[u8], whole: bool) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    let mut at = 0;
    while at < log.len() {
        // `at` is always a line's start, but for the first in a window.
        if (at > 0 || whole) && !log[at..].starts_with(b"  ") {
            starts.push(at);
        }
        at += memchr::memchr(b'\n', &log[at..]).map_or(log.len() - at, |n| n + 1);
    }
    let ends = starts.iter().skip(1).copied().chain([log.len()]);
    starts.iter().copied().zip(ends).collect()
}

/// `bytes` in lowercase hexadecimal.
pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A record's lines after the first start with two spaces, so a value
/// with a line break can't end it (decision 0186).
pub(super) fn indented(entry: &str) -> String {
    let mut out = String::with_capacity(entry.len());
    for (n, line) in entry.split_inclusive('\n').enumerate() {
        if n > 0 && !line.starts_with("  ") {
            out.push_str("  ");
        }
        out.push_str(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records split where a line doesn't start with two spaces, and a
    /// value's line break is indented so it can't start one.
    #[test]
    fn records_split_at_lines_not_indented() {
        let entry = indented("t Bot one\n  verdict: allowed\n  result: ok \"a\nb\"\n");
        assert_eq!(
            entry,
            "t Bot one\n  verdict: allowed\n  result: ok \"a\n  b\"\n"
        );
        let log = format!("{entry}  prev: {FIRST}\nt Bot two\n  prev: x\n");
        let all = records(log.as_bytes(), true);
        assert_eq!(all.len(), 2);
        assert_eq!(&log[all[1].0..all[1].1], "t Bot two\n  prev: x\n");
        // From the middle of a file, the first line may be a record's end.
        assert_eq!(records(b"  prev: x\nt two\n", false), vec![(10, 16)]);
    }

    /// After a restart, the chain goes on from the file's last record.
    #[test]
    fn the_last_record_is_read_from_the_file() {
        let path = std::env::temp_dir().join(format!("kavach-chain-{}.log", std::process::id()));
        std::fs::write(&path, "a\n  prev: 0\nb\n  more\n  prev: 1\n").unwrap();
        let last = last_record(&path).unwrap();
        assert_eq!(last.as_deref(), Some(&b"b\n  more\n  prev: 1\n"[..]));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(last_record(&path).unwrap(), None);
    }
}
