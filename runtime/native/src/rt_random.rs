// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Random bits for `std.random` in native code (spec 14.15), from
//! `kavach_runtime_net::random`. A module and entry of its own, so only a
//! program that uses random numbers links the generator (decision 0024).

use kavach_kir::RtOp;
use kavach_runtime_net::random;
use std::sync::{Mutex, OnceLock};

/// The `Random` fake of a native test (spec 11.5): `kavach test` gives
/// the test's seed in `KAVACH_TEST_SEED`, and the numbers are drawn from
/// it as the interpreter draws them, so both give the same. The main
/// task draws from the seed; a spawned task from a generator of its own
/// (`rt_scopes::inherited`).
pub(crate) fn fake_bits() -> Option<u64> {
    static FAKE: OnceLock<Option<Mutex<u64>>> = OnceLock::new();
    let fake = FAKE.get_or_init(|| {
        let seed = std::env::var("KAVACH_TEST_SEED").ok()?;
        seed.parse().ok().map(Mutex::new)
    });
    let fake = fake.as_ref()?;
    crate::rt_scopes::task_fake_bits().or_else(|| {
        let mut state = fake.lock().unwrap_or_else(|e| e.into_inner());
        Some(kavach_runtime_core::seeded::split_mix(&mut state))
    })
}

/// A `random.seeded` block's numbers first (spec 14.15), then the fake's.
fn drawn_bits() -> Option<u64> {
    crate::rt_scopes::seeded_bits().or_else(fake_bits)
}

crate::rt_data::entry!(kv_rt_random, |op, a, b, c, code, _line| {
    match op {
        RtOp::RandomBits => drawn_bits().unwrap_or_else(random::bits) as i64,
        // `n` numbers at once for `tensor.random_int` (spec 14.33), drawn
        // as `random.int` draws them, from the same bits.
        RtOp::RandomInts => {
            let n = a.max(0) as usize;
            // Asking for a seeded block draws its first bits: none then.
            let seeded = (n > 0 && c > b).then(drawn_bits);
            let drawn = match seeded.flatten() {
                None => random::ints(n, b, c, random::many_bits()),
                Some(first) => {
                    let mut first = Some(first);
                    let next = move || first.take().or_else(drawn_bits).unwrap_or(0);
                    random::ints(n, b, c, next)
                }
            };
            let slots = drawn.into_iter().map(|v| v as u64).collect();
            crate::heap::alloc_slots(crate::rt::type_of(code), 0, slots)
        }
        _ => unreachable!("not a random op: {op:?}"),
    }
});
