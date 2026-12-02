// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `sum(f)` of floats in native code (spec 14.2, decision 0135): an
//! exact sum, rounded once, from `kavach_runtime_core::math::exact`, as
//! the interpreter adds. The loop holds the sum's address in a local;
//! `ExactEnd` frees it. An entry of its own, so only a program with a
//! float sum links it.

use crate::heap::{release, slots};
use crate::rt::type_of;
use kavach_kir::{RtOp, Type};
use kavach_runtime_core::math::exact::ExactSum;

// `a` is the sum's address (from `ExactNew`), `b` the `Float` to add, as
// its bits, a list of them (owned), or a part sum's address
// (`ExactMerge`); `code` is `ExactEnd`'s result type. `ExactNew` and
// `ExactAdd` are called from loop chunks on several threads at once
// (`RtOp::in_chunks`): each on its own sum, and the allocator is shared
// safely (`rt_memory.rs`).
crate::rt_data::entry!(kv_rt_exact, |op, a, b, _c, code, _line| {
    match op {
        // `a` is 1 for a compact sum, one of a sum per key's.
        RtOp::ExactNew => {
            let sum = if a == 1 {
                ExactSum::compact()
            } else {
                ExactSum::new()
            };
            Box::into_raw(Box::new(sum)) as i64
        }
        RtOp::ExactAdd => {
            // SAFETY: `a` is the address `ExactNew` gave this loop, which
            // only its own `ExactEnd` frees, after its last `ExactAdd`.
            let sum = unsafe { &mut *(a as *mut ExactSum) };
            sum.add(f64::from_bits(b as u64));
            0
        }
        RtOp::ExactAddList => {
            // SAFETY: as for `ExactAdd`.
            let sum = unsafe { &mut *(a as *mut ExactSum) };
            // A list of `Float`s keeps one in each slot, unless packed.
            if crate::flat::packed(crate::heap::obj(b).ty()) {
                crate::shapes::items_of(b)
                    .iter()
                    .for_each(|&x| sum.add(f64::from_bits(x)));
            } else {
                slots(b).iter().for_each(|&x| sum.add(f64::from_bits(x)));
            }
            release(b);
            0
        }
        // A part sum of `on cores xs.sum(f)`, `b`, added into the sum `a`
        // (none when 0) and freed.
        RtOp::ExactMerge => {
            // SAFETY: `b` is a part sum one chunk made with `ExactNew`,
            // kept in its own slot and merged once, after every chunk
            // ended; `a` is the loop's sum, as for `ExactAdd`.
            let part = unsafe { Box::from_raw(b as *mut ExactSum) };
            if a != 0 {
                // SAFETY: as for `ExactAdd`.
                unsafe { &mut *(a as *mut ExactSum) }.merge(&part);
            }
            0
        }
        _ => {
            // SAFETY: as above; this is the loop's one `ExactEnd`.
            let sum = unsafe { Box::from_raw(a as *mut ExactSum) };
            match type_of(code) {
                Type::F32 => crate::display::f32_slot(sum.value32()),
                _ => sum.value().to_bits() as i64,
            }
        }
    }
});
