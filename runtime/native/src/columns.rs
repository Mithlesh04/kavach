// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists by columns (spec 2.26): a flat list whose items implement
//! `Columns` keeps each field in a column of its own. Its buffer holds
//! `cap × width` words, all set: field `k` of item `i` is word
//! `k × cap + i`, `cap` being the list's capacity in items
//! (`docs/architecture/flat-lists.md`).
//!
//! Generated code reads and writes the columns. The runtime's generic
//! code works item after item, on rows (`width` words an item, as any
//! flat list's), so here the columns are read as rows and laid out again
//! from rows. Such items hold only numbers, so no word is counted.

use crate::heap::{list_mut, list_ref, obj, release, slots};

/// The words per item of list `p`, kept by columns.
fn width(p: i64) -> usize {
    crate::flat::width(obj(p).ty())
}

/// The whole buffer of list `p`, kept by columns.
#[allow(unsafe_code)]
fn buffer<'a>(p: i64) -> &'a mut [u64] {
    let l = list_ref(p);
    let n = l.cap * width(p);
    if n == 0 {
        return &mut [];
    }
    // SAFETY: a list by columns keeps a `Vec<u64>` of exactly `cap ×
    // width` words, all set (`to_columns`), taken apart; nothing else
    // reads or writes them while this slice is used.
    unsafe { std::slice::from_raw_parts_mut(l.ptr, n) }
}

/// `rows`, items of `width` words each, laid out by columns with room for
/// `cap` items: exactly `cap × width` words, those past the items 0.
pub fn to_columns(rows: &[u64], width: usize, cap: usize) -> Vec<u64> {
    // Zeroed memory, of exactly that capacity, as `with_capacity` gives.
    let mut cols = vec![0; cap * width];
    for (i, item) in rows.chunks_exact(width).enumerate() {
        for (k, w) in item.iter().enumerate() {
            cols[k * cap + i] = *w;
        }
    }
    cols
}

/// The words of a new flat list of type `ty` (`heap::new_obj`), rows
/// with room for `cap` items: as they are, or laid out by columns.
pub fn laid_out(ty: kavach_kir::Type, rows: Vec<u64>, cap: usize) -> Vec<u64> {
    match crate::flat::columns(ty) {
        true => to_columns(&rows, crate::flat::width(ty), cap),
        false => rows,
    }
}

/// The first `n` items of `cols`, a buffer by columns with room for
/// `cap`, as rows, with room for `room` items.
fn to_rows(cols: &[u64], width: usize, cap: usize, n: usize, room: usize) -> Vec<u64> {
    let mut rows = Vec::with_capacity(room.max(n) * width);
    for i in 0..n {
        rows.extend((0..width).map(|k| cols[k * cap + i]));
    }
    rows
}

/// The items of list `p` as rows: a copy.
pub fn rows(p: i64) -> Vec<u64> {
    let l = list_ref(p);
    to_rows(buffer(p), width(p), l.cap, l.len, l.len)
}

/// The fields of item `i` of list `p`.
pub fn item(p: i64, i: usize) -> Vec<u64> {
    let (cols, cap) = (buffer(p), list_ref(p).cap);
    (0..width(p)).map(|k| cols[k * cap + i]).collect()
}

/// Stores the fields of record `item` (whose reference is consumed) as
/// item `i` of list `p`.
pub fn store(p: i64, i: usize, item: i64) {
    let (cols, cap) = (buffer(p), list_ref(p).cap);
    for (k, w) in slots(item).iter().enumerate() {
        cols[k * cap + i] = *w;
    }
    release(item);
}

/// Swaps items `i` and `j` of list `p`, column by column.
pub fn swap(p: i64, i: usize, j: usize) {
    let (cols, cap) = (buffer(p), list_ref(p).cap);
    for k in 0..width(p) {
        cols.swap(k * cap + i, k * cap + j);
    }
}

/// Moves the items `lo..hi` of list `p` one place round, column by column
/// (`list_edits::turn`).
pub fn turn(p: i64, lo: usize, hi: usize, left: bool) {
    let (cols, cap) = (buffer(p), list_ref(p).cap);
    for k in 0..width(p) {
        crate::list_edits::turn(&mut cols[k * cap + lo..k * cap + hi], 1, left);
    }
}

/// `lists::with_words` for a list by columns: `f` changes its items as
/// rows, which are then laid out by columns again, with room for as many
/// items as the rows' `Vec` has (so pushes still grow it by doubling).
#[allow(unsafe_code)]
pub fn with_words<R>(p: i64, f: impl FnOnce(&mut Vec<u64>) -> R) -> R {
    let w = width(p);
    let (len, cap) = (list_ref(p).len, list_ref(p).cap);
    let mut rows = to_rows(buffer(p), w, cap, len, cap);
    let result = f(&mut rows);
    let rows = crate::flat::fit(rows, w);
    let cols = to_columns(&rows, w, rows.capacity() / w);
    let l = list_mut(p);
    // SAFETY: the old buffer is the `Vec` `to_columns` made, of `cap × w`
    // words, given back once; its words are numbers, copied above.
    drop(unsafe { Vec::from_raw_parts(l.ptr, cap * w, cap * w) });
    let mut cols = std::mem::ManuallyDrop::new(cols);
    (l.ptr, l.len, l.cap) = (cols.as_mut_ptr(), rows.len() / w, rows.capacity() / w);
    result
}

#[cfg(test)]
mod tests {
    use super::{to_columns, to_rows};

    /// Laid out by columns and read back as rows, items come back as
    /// they went in, whatever the room.
    #[test]
    fn columns_read_back_as_rows() {
        for (width, n, cap) in [(1, 0, 0), (1, 3, 3), (2, 3, 8), (5, 7, 7), (3, 1, 4)] {
            let rows: Vec<u64> = (0..(n * width) as u64).collect();
            let cols = to_columns(&rows, width, cap);
            assert_eq!(cols.len(), cap * width);
            assert_eq!(cols.capacity(), cap * width);
            for i in 0..n {
                for k in 0..width {
                    assert_eq!(cols[k * cap + i], rows[i * width + k]);
                }
            }
            assert_eq!(to_rows(&cols, width, cap, n, cap), rows);
        }
    }
}
