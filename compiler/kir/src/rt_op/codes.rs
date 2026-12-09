// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The code of each op, which native code passes to the runtime.

use super::RtOp;

impl RtOp {
    /// A fingerprint of the codes (`RtOp::ALL`, made by `build.rs`) and of
    /// the checkout this was built in: a compiler and a runtime library
    /// built from different lists of operations, or from different copies
    /// of Kavach, have different ones, and a program built by one and
    /// linked with the other stops at its start instead of calling the
    /// wrong operations (spec 10.5). Two copies can share the list but not
    /// what an op takes: a runtime library left by another checkout in a
    /// shared build folder crashed programs on Windows (2026-12-10).
    pub const FINGERPRINT: i64 = fingerprint(&RtOp::ALL, env!("CARGO_MANIFEST_DIR"));

    pub fn code(self) -> i64 {
        RtOp::ALL
            .iter()
            .position(|o| *o == self)
            .expect("a known op") as i64
    }
}

/// FNV-1a over the op codes `ops`, then the folder `home` of this crate.
const fn fingerprint(ops: &[RtOp], home: &str) -> i64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < ops.len() {
        hash ^= ops[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    let home = home.as_bytes();
    let mut i = 0;
    while i < home.len() {
        hash ^= home[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    // A positive number, so it is one `Int` constant in the code.
    (hash >> 1) as i64
}

#[cfg(test)]
mod tests {
    use super::{RtOp, fingerprint};

    /// The same operations from another checkout are another Kavach.
    #[test]
    fn another_checkout_has_another_fingerprint() {
        let home = env!("CARGO_MANIFEST_DIR");
        assert_eq!(RtOp::FINGERPRINT, fingerprint(&RtOp::ALL, home));
        let other = fingerprint(&RtOp::ALL, "/elsewhere/compiler/kir");
        assert_ne!(RtOp::FINGERPRINT, other);
        assert_ne!(
            other,
            fingerprint(&RtOp::ALL[1..], "/elsewhere/compiler/kir")
        );
    }
}
