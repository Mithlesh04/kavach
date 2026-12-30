// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Removing entries. An entry's place stays, emptied, so later entries
//! keep their numbers and nothing is moved: closing the place up each
//! time made emptying a map of 32,000 keys take 2 seconds. The places are
//! closed up together once more are gone than there, or when the index
//! would grow and a quarter are, so each removal pays for a few entries.

use super::{Bucket, Table};

/// The removed entries of a table: a bit for each entry's number.
#[derive(Clone, Default)]
pub(super) struct Gone {
    bits: Vec<u64>,
    pub(super) count: usize,
}

impl Table {
    /// Whether entry number `e` was removed.
    #[inline]
    pub(super) fn is_gone(&self, e: usize) -> bool {
        let word = |g: &Gone| g.bits.get(e / 64).copied().unwrap_or(0);
        (self.gone.as_ref()).is_some_and(|g| word(g) >> (e % 64) & 1 == 1)
    }

    /// Each entry's key and value, in insertion order.
    pub fn entries(&self) -> impl Iterator<Item = &[u64]> {
        let there = |(e, _): &(usize, &[u64])| !self.is_gone(*e);
        (self.slots.chunks(2).enumerate())
            .filter(there)
            .map(|(_, entry)| entry)
    }

    /// Removes entry `e`, returning its key and value. The others keep
    /// their order.
    pub fn remove(&mut self, e: usize) -> (u64, u64) {
        let (key, value) = (self.slots[e * 2], self.slots[e * 2 + 1]);
        let size = self.index.len().max(self.fast.len());
        if size == 0 {
            // A small table: no index to bring up to date.
            self.slots.drain(e * 2..e * 2 + 2);
            self.hashes.remove(e);
            return (key, value);
        }
        match self.int_keys {
            true => self.unplace_int(key),
            false => self.unplace(e),
        }
        self.slots[e * 2] = 0;
        self.slots[e * 2 + 1] = 0;
        let gone = self.gone.get_or_insert_default();
        if gone.bits.len() <= e / 64 {
            gone.bits.resize(e / 64 + 1, 0);
        }
        gone.bits[e / 64] |= 1 << (e % 64);
        gone.count += 1;
        // Making the index again takes as long as it is big.
        let count = gone.count;
        if count > self.len() && count * 8 >= size {
            self.close_up(size);
        }
        (key, value)
    }

    /// Closes the places up when at least a quarter are gone, leaving the
    /// index its size, `size`; whether it did.
    pub(super) fn close_up_if_quarter_gone(&mut self, size: usize) -> bool {
        let count = self.gone.as_ref().map_or(0, |g| g.count);
        let enough = count > 0 && count * 4 >= self.end();
        if enough {
            self.close_up(size);
        }
        enough
    }

    fn close_up(&mut self, size: usize) {
        let mut to = 0;
        for e in 0..self.end() {
            if self.is_gone(e) {
                continue;
            }
            self.slots.copy_within(e * 2..e * 2 + 2, to * 2);
            if !self.int_keys {
                self.hashes[to] = self.hashes[e];
            }
            to += 1;
        }
        let end = self.slots.len();
        self.slots.drain(to * 2..end);
        self.hashes.truncate(to);
        self.gone = None;
        self.rebuild(size);
    }

    /// Takes entry `e` out of the index. A later key of the same run moves
    /// into the hole when its way from its first position crosses it, so
    /// every probe still ends at its key.
    fn unplace(&mut self, e: usize) {
        let mask = self.index.len() - 1;
        let mut hole = self.hashes[e] as usize & mask;
        while self.index[hole] as u32 as usize != e + 1 {
            hole = (hole + 1) & mask;
        }
        let mut at = hole;
        loop {
            at = (at + 1) & mask;
            let slot = self.index[at];
            if slot == 0 {
                break;
            }
            let first = self.hashes[slot as u32 as usize - 1] as usize & mask;
            if crosses(first, hole, at, mask) {
                self.index[hole] = slot;
                hole = at;
            }
        }
        self.index[hole] = 0;
    }

    /// `unplace`, for integer key `key`.
    fn unplace_int(&mut self, key: u64) {
        if key == self.none {
            self.aside = None;
            return;
        }
        let Some(mut hole) = self.bucket_of(key) else {
            return;
        };
        let mask = self.fast.len() - 1;
        let mut at = hole;
        loop {
            at = (at + 1) & mask;
            let b = self.fast[at];
            if b.key == self.none {
                break;
            }
            if crosses(self.int_hash(b.key) as usize & mask, hole, at, mask) {
                self.fast[hole] = b;
                self.fast_e[hole] = self.fast_e[at];
                hole = at;
            }
        }
        self.fast[hole] = Bucket {
            key: self.none,
            value: 0,
        };
        self.fast_e[hole] = 0;
    }
}

/// Whether a key found at `at`, first looked for at `first`, is past
/// position `hole` on its way there.
fn crosses(first: usize, hole: usize, at: usize, mask: usize) -> bool {
    at.wrapping_sub(first) & mask >= at.wrapping_sub(hole) & mask
}
