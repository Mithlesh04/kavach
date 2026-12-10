// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs[a:b:step]` of a list in GPU memory (spec 15.4): `GpuSlice` and
//! `GpuSliceStay`. When the slice stays there for the GPU to read next,
//! it isn't made: it is kept as where its items are in the list's, which
//! a `map`, `filter`, `sum`, `min` or `max` reads in place, and made there
//! only when the CPU reads it. When the list's items are only in GPU memory, the GPU makes the
//! slice there, and only its items come back. Otherwise the CPU makes
//! it, as `ListSlicePart` does. The ends and the step are worked out here
//! first, so the panics are the CPU's.

use super::kept::{View, bring_back, fetch, keep_view, only_on_gpu, resident, view_of};
use crate::heap::release;
use crate::rt::{panic_with, type_of};
use kavach_runtime_core::slices::Part;

/// `list[part]`, `words` the slice's four words; with `stay`, the slice
/// may stay in GPU memory only, as a `map`'s result does.
pub(super) fn slice(list: i64, words: i64, code: i64, line: i32, stay: bool) -> i64 {
    let part = crate::rt_slices::part_of(words);
    if let Some(made) = on_gpu(list, &part, code, line, stay) {
        release(list);
        return made;
    }
    fetch(list, line);
    crate::rt_slices::slice_list(list, &part, code, line)
}

/// The slice made on the GPU, or `None` for the CPU to make it.
fn on_gpu(list: i64, part: &Part, code: i64, line: i32, stay: bool) -> Option<i64> {
    if !stay && !only_on_gpu(list) {
        return None;
    }
    // A slice of a slice not made yet reads the first list too.
    let (items, from) = match view_of(list) {
        Some((items, view)) => (items, Some(view)),
        None => (resident(list)?, None),
    };
    let ty = type_of(code);
    // A packed list of 32-bit items, or a flat one of records and tuples
    // of them: as a `map` leaves its results.
    let width = match crate::flat::item_size(ty) {
        4 => 1,
        _ if crate::flat::is_text(ty) => return None,
        _ => crate::flat::row_width(ty),
    };
    let n = crate::heap::list_len_items_pub(list);
    if width == 0 || (from.is_none() && items.bytes() != n * width * 4) {
        return None;
    }
    let (start, end, step) = part.bounds(n).unwrap_or_else(|m| panic_with(m, line));
    let count = match step > 0 {
        true if end > start => (end - start + step - 1) / step,
        false if start > end => (start - end - step - 1) / -step,
        _ => 0,
    } as usize;
    // A GPU buffer can't be empty: the CPU makes an empty list.
    if count == 0 {
        return None;
    }
    // Item `i` of the slice is item `start + i * step` of the first list.
    // One item has no step, so a huge one can't overflow below.
    let step = if count > 1 { step } else { 1 };
    let (start, step) = match from {
        Some(v) => (v.start as i64 + start * v.step, step * v.step),
        None => (start, step),
    };
    let made = match width {
        1 => crate::heap::new_list_raw(ty, 0, vec![0; count.div_ceil(2)], count),
        w => crate::heap::alloc_words(ty, vec![0; count * w]),
    };
    let start = start as usize;
    if stay {
        keep_view(made, items, View { start, step, width });
        return Some(made);
    }
    // One the CPU reads next comes back now, and isn't kept: it would
    // take the place of lists the GPU reads again (`kept.rs`).
    let made_on = kavach_runtime_gpu::slice(&items, start, step, count, width);
    match made_on {
        Ok(made_on) => bring_back(made, &made_on),
        Err(_) => {
            release(made);
            return None;
        }
    }
    Some(made)
}
