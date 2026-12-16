// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signatures of `std.crypto`'s hashes (spec 14.19, decision 0093),
//! which need no capability. A digest's length is in its type, which the
//! built-in catalog can't write; the other functions are catalog lines
//! (decision 0168).

use crate::checker::Checker;
use crate::ty::{Prim, SizeKind, Ty};

type Signature = (Vec<(String, Ty, bool)>, Ty);

/// Whether parameter `name` of a function of `std.crypto` takes a secret
/// (spec 8.7): its keys and passwords, the data it hashes, signs, seals
/// or compares, and the stored hash `check_password` reads, which a
/// program may keep in a `secret` field. A public key, a signature and
/// sealed data are no secrets.
pub(crate) fn takes_secret(name: &str) -> bool {
    matches!(name, "key" | "password" | "hash" | "data" | "a" | "b")
}

/// Whether `crypto.<name>()` makes a private key, which is a secret.
pub(crate) fn gives_secret(name: &str) -> bool {
    matches!(name, "ed25519_secret" | "p256_secret" | "aes_key")
}

impl Checker<'_> {
    /// The parameters and result of hash `crypto.<name>`, or `None` when
    /// there is no such hash.
    pub(crate) fn crypto_signature(&mut self, name: &str) -> Option<Signature> {
        let bytes = Ty::Prim(Prim::Bytes);
        let b = |names: &[&str]| -> Vec<(String, Ty, bool)> {
            (names.iter())
                .map(|n| (n.to_string(), bytes.clone(), false))
                .collect()
        };
        // A digest's length is in its type (spec 2.13): `Bytes<len: 32>`.
        let digest =
            |n: i64| Ty::Sized(Box::new(bytes.clone()), SizeKind::Len, Box::new(Ty::Num(n)));
        Some(match name {
            "sha256" => (b(&["data"]), digest(32)),
            "sha384" => (b(&["data"]), digest(48)),
            "sha512" => (b(&["data"]), digest(64)),
            "hmac_sha256" => (b(&["key", "data"]), digest(32)),
            _ => return None,
        })
    }
}
