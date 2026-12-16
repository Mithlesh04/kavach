// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Counts per key and first rows on the GPU (spec 15.5, decision 0241):
//! the runtime side of `GpuGroupCount` (`count_by`, and `g.len()` or
//! `g.count(test)` per key) and `GpuUnique` (`unique`, `unique_by`),
//! from the table the kernel fills (`grouped.rs`). Each gives its
//! result, or 0 for the CPU to work it out.

use super::filter::take_rows;
use super::grouped::{cpu, dict_of, dict_type, table_of};
use super::{as_bytes, as_bytes_mut, fetch};
use crate::heap::{obj, release};

/// The dict of each key's count, keys in the order first seen.
pub(super) fn group_count(list: i64, closures: i64, text: i64, code: i64, line: i32) -> i64 {
    let Some((map_ty, key_ty, _)) = dict_type(code) else {
        release(closures);
        release(text);
        return cpu(list, line);
    };
    let Some(table) = table_of(list, closures, text, line) else {
        return cpu(list, line);
    };
    let pairs = (table.keys().into_iter())
        .map(|(_, k, w)| (k, u64::from(w[0]) | u64::from(w[1]) << 32))
        .collect();
    release(list);
    dict_of(map_ty, key_ty, pairs)
}

/// The first row with each key, in order: taken from the list by the
/// places the kernel found.
pub(super) fn unique(list: i64, key: i64, text: i64, line: i32) -> i64 {
    let Some(table) = table_of(list, key, text, line) else {
        return cpu(list, line);
    };
    let places: Vec<u32> = table.keys().into_iter().map(|(at, ..)| at).collect();
    match crate::flat::item_size(obj(list).ty()) {
        0 => {
            let at: Vec<u8> = places.iter().flat_map(|p| p.to_le_bytes()).collect();
            take_rows(list, &at, places.len(), line)
        }
        size => take_packed(list, &places, size, line),
    }
}

/// The items of packed list `list` (`size` bytes each) at `places`, as
/// a new list of its type; lets go of `list`.
fn take_packed(list: i64, places: &[u32], size: usize, line: i32) -> i64 {
    // The CPU reads the list's items now.
    fetch(list, line);
    let ty = obj(list).ty();
    let all = as_bytes(crate::heap::slots(list));
    let mut words = vec![0u64; crate::flat::words_for(places.len(), size)];
    let out = as_bytes_mut(&mut words);
    for (j, &at) in places.iter().enumerate() {
        let from = at as usize * size;
        out[j * size..(j + 1) * size].copy_from_slice(&all[from..from + size]);
    }
    let made = crate::heap::new_list_raw(ty, 0, words, places.len());
    release(list);
    made
}
