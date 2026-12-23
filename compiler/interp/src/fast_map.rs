// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Maps keyed by the compiler's own numbers: definitions, places in the
//! source, method names. Their keys never come from a program's input,
//! so they need no seeded hash that resists collisions, and the
//! interpreter looks them up at almost every step: a multiply and a
//! rotate, as rustc's own maps use, in place of SipHash.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// A map with the fast hash.
pub(crate) type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;

/// A set with the fast hash.
pub(crate) type FastSet<K> = HashSet<K, BuildHasherDefault<FastHasher>>;

const K: u64 = 0xf135_7aea_2e62_a9c5;

#[derive(Default, Clone, Copy)]
pub(crate) struct FastHasher(u64);

impl FastHasher {
    #[inline]
    fn add(&mut self, n: u64) {
        self.0 = self.0.wrapping_add(n).wrapping_mul(K);
    }
}

impl Hasher for FastHasher {
    #[inline]
    fn finish(&self) -> u64 {
        // The table takes its groups from the top bits: bring the
        // well-mixed high bits down too.
        self.0.rotate_left(26)
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (chunks, rest) = bytes.as_chunks::<8>();
        for c in chunks {
            self.add(u64::from_le_bytes(*c));
        }
        let mut last = [0u8; 8];
        last[..rest.len()].copy_from_slice(rest);
        self.add(u64::from_le_bytes(last) ^ ((bytes.len() as u64) << 56));
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_near_each_other_spread_over_the_table() {
        // Spans and definitions are small numbers close together: each
        // must still land apart, or a lookup walks a long chain.
        let mut m: FastMap<(u32, u32), u32> = FastMap::default();
        for i in 0..10_000u32 {
            m.insert((i, i + 3), i);
        }
        assert!((0..10_000u32).all(|i| m.get(&(i, i + 3)) == Some(&i)));
        let tops: FastSet<u64> = (0..4096u32)
            .map(|i| {
                let mut h = FastHasher::default();
                h.write_u32(i);
                h.finish() >> 57
            })
            .collect();
        assert!(tops.len() > 120, "the top 7 bits take almost every value");
    }

    #[test]
    fn texts_of_any_length_hash_by_their_bytes() {
        let mut m: FastMap<&str, usize> = FastMap::default();
        let names = ["", "a", "len", "push_back", "a_much_longer_method_name"];
        for (i, n) in names.iter().enumerate() {
            m.insert(n, i);
        }
        assert!(names.iter().enumerate().all(|(i, n)| m[n] == i));
    }
}
