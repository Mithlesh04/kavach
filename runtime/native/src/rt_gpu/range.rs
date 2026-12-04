// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `(a..b).map(f)` on the GPU (spec 15.2): `GpuMap` is given the range's
//! ends, `(a, b, inclusive)` (`compiler/lower/src/lower_gpu_range.rs`),
//! not a list of its numbers. The kernel works each number out itself.

use crate::heap::{obj, shape};
use kavach_kir::{Shape, Type};

/// The first number of range `range`, as a kernel's word, and how many
/// numbers it has; `None` when `range` is a list.
pub(super) fn range_of(range: i64) -> Option<(u32, usize)> {
    let Shape::Tuple(ts) = shape(obj(range).ty()) else {
        return None;
    };
    let slots = crate::heap::slots(range);
    let number = |s: u64| match ts.first() {
        Some(Type::I32) => i64::from(s as u32 as i32),
        _ => i64::from(s as u32),
    };
    let (start, end) = (number(slots[0]), number(slots[1]));
    let n = end - start + i64::from(slots[2] != 0);
    Some((start as u32, n.max(0) as usize))
}
