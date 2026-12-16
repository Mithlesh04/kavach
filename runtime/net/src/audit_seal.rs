// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How an agent's audit records are hashed and signed (spec 8.6,
//! decision 0186): `std.crypto`'s SHA-256 and Ed25519, from `ring`,
//! given to the runtime core when an agent starts.

use kavach_runtime_core::agents::Seal;

/// SHA-256 and Ed25519 signing for the audit log's chain.
pub fn audit_seal() -> Seal {
    Seal {
        hash: crate::crypto::sha256,
        sign: |key, data| {
            crate::crypto::ed25519_sign(key, data).map_err(|_| "not an Ed25519 secret key".into())
        },
    }
}

/// Whether `signature` is `data` signed by the key `public` goes with,
/// for `kavach audit verify`.
pub fn audit_check(public: &[u8], data: &[u8], signature: &[u8]) -> bool {
    crate::crypto::ed25519_verify(public, data, signature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{ed25519_public, ed25519_secret, sha256};
    use kavach_runtime_core::agents::{Guard, Settings, SigningKey, verify_chain};

    /// A guard whose audit log is `path`, signed with `key` when given.
    fn guard(path: &std::path::Path, json: bool, key: Option<SigningKey>) -> Guard {
        kavach_runtime_core::agents::set_audit_seal(audit_seal());
        let settings = Settings {
            name: "Bot".into(),
            audit: Some(path.to_path_buf()),
            audit_json: json,
            signing_key: key,
            ..Settings::default()
        };
        Guard::new(settings, Vec::new(), &Default::default())
    }

    fn log_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("kavach-audit-seal-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    /// Each record chains to the one before, in both formats; a change
    /// anywhere breaks the chain at the next record, and a record taken
    /// from the start shows too.
    #[test]
    fn records_chain_and_a_change_breaks_the_chain() {
        for json in [false, true] {
            let path = log_path(&format!("chain-{json}.log"));
            let g = guard(&path, json, None);
            g.note("one\nwith a line break").unwrap();
            g.note("two").unwrap();
            g.note("three").unwrap();
            let log = std::fs::read(&path).unwrap();
            assert_eq!(verify_chain(&log, sha256, None), Ok(3), "{json}");
            let text = String::from_utf8(log).unwrap();
            let changed = text.replacen("two", "twO", 1);
            let broken = verify_chain(changed.as_bytes(), sha256, None).unwrap_err();
            assert!(broken.starts_with("record 3 at line"), "{broken}");
            assert!(broken.ends_with("not the hash of record 2"), "{broken}");
            // The end of the first record: its `prev` line, or its line.
            let first_end = if json {
                text.find('\n')
            } else {
                (text.find("  prev: ")).and_then(|at| text[at..].find('\n').map(|n| at + n))
            };
            let first_end = first_end.unwrap() + 1;
            let cut = verify_chain(&text.as_bytes()[first_end..], sha256, None).unwrap_err();
            assert!(cut.contains("records before it are missing"), "{cut}");
            let _ = std::fs::remove_file(&path);
        }
    }

    /// With a key, each record is signed: the public key checks, another
    /// doesn't, and the key itself is never in the log.
    #[test]
    fn signed_records_check_with_the_public_key_only() {
        let secret = ed25519_secret();
        let public = ed25519_public(&secret).unwrap();
        let other = ed25519_public(&ed25519_secret()).unwrap();
        let encoded = kavach_runtime_core::base64::encode(&secret, false, true);
        kavach_runtime_core::agents::set_audit_seal(audit_seal());
        let key = kavach_runtime_core::agents::key_from("AUDIT_KEY", &encoded).unwrap();
        for json in [false, true] {
            let path = log_path(&format!("signed-{json}.log"));
            let g = guard(&path, json, Some(key.clone()));
            g.note("one").unwrap();
            g.note("two").unwrap();
            let log = std::fs::read(&path).unwrap();
            let text = String::from_utf8_lossy(&log);
            assert!(!text.contains(&encoded), "{text}");
            let good = verify_chain(&log, sha256, Some((&public, audit_check)));
            assert_eq!(good, Ok(2), "{text}");
            let bad = verify_chain(&log, sha256, Some((&other, audit_check))).unwrap_err();
            assert!(bad.ends_with("it is not signed by the key"), "{bad}");
            let _ = std::fs::remove_file(&path);
        }
        for (text, why) in [
            ("", "is not set"),
            ("%", "is not base64"),
            ("AAAA", "is not an Ed25519"),
        ] {
            let wrong = kavach_runtime_core::agents::key_from("AUDIT_KEY", text).unwrap_err();
            assert!(wrong.contains(why), "{wrong}");
        }
    }
}
