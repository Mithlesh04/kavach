// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! xorshift64*: deterministic and dependency-free, as in
//! `compiler/driver/tests/fuzz.rs`.

pub struct Rng(u64);

impl Rng {
    /// A generator for `seed`, mixed so that neighbouring seeds differ
    /// at once; never 0, the one state xorshift can't leave.
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5EED_F00D).max(1));
        r.next();
        r
    }

    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in `0..n`.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    pub fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }
}
