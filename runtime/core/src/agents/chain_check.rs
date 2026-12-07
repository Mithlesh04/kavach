// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Checking an audit log's chain (`kavach audit verify`, spec 8.6,
//! decision 0186): each record's `prev` is the hash of the one before,
//! and, given a public key, each record is signed by it.

use super::chain::{FIRST, hex, records};

/// Whether a signature (the third) is data (the second) signed by the
/// key a public key (the first) goes with.
pub type CheckSignature = fn(&[u8], &[u8], &[u8]) -> bool;

/// Checks `log` with `hash` (SHA-256), and with `key`, a public key and
/// how to check an Ed25519 signature with it.
/// Gives how many records it checked, or the first that breaks and why.
pub fn verify_chain(
    log: &[u8],
    hash: fn(&[u8]) -> Vec<u8>,
    key: Option<(&[u8], CheckSignature)>,
) -> Result<usize, String> {
    let all = records(log, true);
    let (mut prev, mut line) = (FIRST.to_string(), 1);
    for (n, &(start, end)) in all.iter().enumerate() {
        let record = &log[start..end];
        let at = format!("record {} at line {line}", n + 1);
        let Some((wrote, unsigned, signature)) = chain_of(record) else {
            return Err(format!("{at}: it has no `prev`"));
        };
        if wrote != prev {
            return Err(if n == 0 {
                format!("{at}: its prev is not 64 zeros, so records before it are missing")
            } else {
                format!("{at}: its prev is not the hash of record {n}")
            });
        }
        if let Some((public, check)) = key {
            let signed = signature
                .and_then(|s| crate::base64::decode(&s, false).ok())
                .is_some_and(|s| check(public, &unsigned, &s));
            if !signed {
                return Err(format!("{at}: it is not signed by the key"));
            }
        }
        prev = hex(&hash(record));
        line += memchr::memchr_iter(b'\n', record).count();
    }
    Ok(all.len())
}

/// A record's `prev`, the bytes its signature covers, and its signature.
fn chain_of(record: &[u8]) -> Option<(String, Vec<u8>, Option<String>)> {
    let text = std::str::from_utf8(record).ok()?;
    if text.starts_with('{') {
        let line = text.trim_end_matches(['\n', '\r']);
        let body = line.strip_suffix("\"}")?;
        let (unsigned, signature) = match body.rsplit_once(",\"signature\":\"") {
            Some((rest, sig)) => (format!("{rest}}}\n"), Some(sig.to_string())),
            None => (text.to_string(), None),
        };
        let (_, prev) = unsigned
            .trim_end()
            .strip_suffix("\"}")?
            .rsplit_once(",\"prev\":\"")?;
        return Some((prev.to_string(), unsigned.into_bytes(), signature));
    }
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let (last, rest) = lines.split_last()?;
    let (signature, prev_line, kept) = match last.strip_prefix("  signature: ") {
        Some(sig) => {
            let (prev, before) = rest.split_last()?;
            (Some(sig.trim_end().to_string()), *prev, before)
        }
        None => (None, *last, rest),
    };
    let prev = prev_line.strip_prefix("  prev: ")?.trim_end().to_string();
    let mut unsigned = kept.concat();
    unsigned.push_str(prev_line);
    Some((prev, unsigned.into_bytes(), signature))
}
