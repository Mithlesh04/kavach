// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `KAVACH_GPU=check` (spec 15.2): a `map`'s results on the GPU compared
//! with the CPU's.

use super::{PENDING, boxed_records, word_type};
use crate::display::f32_of;
use crate::heap::{items_of, obj};
use crate::rt::panic_with;
use kavach_kir::Type;

/// `KAVACH_GPU=check` (spec 15.2): the CPU's `list` against the GPU's,
/// floats compared with `near`; gives `list`.
pub(super) fn check(list: i64, line: i32) -> i64 {
    let Some((gpu, t, width)) = PENDING.with(|p| p.borrow_mut().pop_front()) else {
        return list;
    };
    // Records and tuples are compared field by field, in the flat list's
    // words or each item's own, even with one field; other items one by
    // one.
    let ty = obj(list).ty();
    let cpu: Vec<u64> = if boxed_records(ty) {
        (items_of(list).iter())
            .flat_map(|r| crate::heap::slots(*r as i64).to_vec())
            .collect()
    } else if crate::flat::width(ty) > 0 {
        let words = crate::heap::list_len_items_pub(list) * width;
        crate::heap::slots(list)[..words].to_vec()
    } else {
        items_of(list).iter().copied().collect()
    };
    let type_at = |j: usize| word_type(t, j, width);
    let same = |j: usize, a: u64, b: u64| match type_at(j) {
        Type::F32 => {
            let (x, y) = (f32_of(a as i64), f32_of(b as i64));
            kavach_runtime_core::float32_near(x, y) || (x.is_nan() && y.is_nan())
        }
        _ => a == b,
    };
    let differ = (cpu.iter().zip(&gpu).enumerate()).position(|(j, (c, g))| !same(j, *c, *g));
    if let Some(j) = differ {
        let (i, t) = (j / width, type_at(j));
        let show = |s: u64| crate::display::display(s as i64, t, false);
        let (c, g) = (show(cpu[j]), show(gpu[j]));
        drop(cpu);
        panic_with(
            &format!("KAVACH_GPU=check: item {i} is {g} on the GPU and {c} on the CPU"),
            line,
        );
    }
    list
}
