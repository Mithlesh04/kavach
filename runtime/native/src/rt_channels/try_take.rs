// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `receive.try_take()` (spec 9.4), as in the interpreter
//! (`compiler/interp/src/channels.rs`): the next value if one is there,
//! or `none`; it never waits.

use super::{item_type, wake, with};
use crate::shapes::shape;
use kavach_kir::Shape;
use kavach_runtime_core::tasks::many_workers;

/// The next value as an optional of type `code`, or `none` (0) when the
/// channel is empty, or closed and empty. A putter waiting for room wakes.
pub(super) fn try_take(chan: i64, code: i64) -> i64 {
    let many = many_workers();
    let (value, putter) = with(chan, |c| {
        let mut st = c.lock();
        let v = st.values.pop_front();
        let p = v.and_then(|_| st.putter_to_wake(c.capacity, many));
        (v, p)
    });
    if let Some(w) = putter {
        wake(many, w);
    }
    optional(chan, value, code)
}

/// The value taken from `chan`, if any, as an optional of type `code`.
pub(super) fn optional(chan: i64, value: Option<u64>, code: i64) -> i64 {
    let Some(v) = value else { return 0 };
    // Optionals don't nest (spec 2.7): an item that is itself optional is
    // already the optional to give.
    if matches!(shape(item_type(chan)), Shape::Optional(_)) {
        return v as i64;
    }
    crate::rt_data::optional(Some(v as i64), code)
}
