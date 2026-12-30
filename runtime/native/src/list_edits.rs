// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `xs.insert(at, item)`, `xs.remove(at)` and `xs.remove_many(places)`
//! (spec 2.2): a list changed in place when nothing else holds it. Only
//! the items' words move, so nothing is counted or copied, text and
//! records included.

use crate::heap::{len_of, obj, release};
use crate::lists::{truncate_list, with_packed};
use crate::rc::panic_holding;

/// `xs.insert(at, item)` (spec 2.2): list `p` (owned) with `item` (owned)
/// before position `at`, in place when nothing else holds it. The item is
/// pushed, so a full list panics as for a push, then moved to its place.
pub fn insert_checked(p: i64, at: i64, item: i64, line: i32) -> i64 {
    let n = len_of(p);
    if at < 0 || at > n as i64 {
        let why = kavach_runtime_core::list_index_panic(i128::from(at), n);
        let ty = obj(p).ty();
        panic_holding(&why, line, &[(item, crate::rt_maps::item_of(ty)), (p, ty)])
    }
    let q = crate::capacity::push(p, item, line);
    turn_items(q, at as usize, n + 1, false);
    q
}

/// `xs.remove(at)`'s second half (spec 2.2): list `p` (owned) without its
/// item at `at`, in place when nothing else holds it. The item is moved to
/// the end, then cut off as a `pop` does.
pub fn remove_checked(p: i64, at: i64, line: i32) -> i64 {
    let n = len_of(p);
    if at < 0 || at >= n as i64 {
        let why = kavach_runtime_core::list_index_panic(i128::from(at), n);
        panic_holding(&why, line, &[(p, obj(p).ty())])
    }
    let q = crate::heap::unique(p);
    turn_items(q, at as usize, n, true);
    truncate_list(q, n - 1);
    q
}

/// Moves the items `lo..hi` of list `p` (held only by the caller) one
/// place round: the first to the end with `left`, otherwise the last to
/// the start. Only the items' words move, so nothing is counted.
#[allow(unsafe_code)]
fn turn_items(p: i64, lo: usize, hi: usize, left: bool) {
    let ty = obj(p).ty();
    if let size @ 1.. = crate::flat::item_size(ty) {
        return with_packed(p, |_, w| {
            // SAFETY: the `Vec`'s words, seen as bytes while it is
            // borrowed here; every byte is a valid `u8` and every eight
            // of them a valid `u64`. Item `i` is at byte `i * size`, as
            // `flat::get_item` finds it: every target is little-endian.
            let (_, bytes, _) = unsafe { w.as_mut_slice().align_to_mut::<u8>() };
            turn(&mut bytes[lo * size..hi * size], size, left);
        });
    }
    if crate::flat::columns(ty) {
        return crate::columns::turn(p, lo, hi, left);
    }
    let width = crate::flat::width(ty).max(1);
    let words = crate::heap::slots_mut(p);
    turn(&mut words[lo * width..hi * width], width, left);
}

/// Moves `items`, `width` parts each, one item round (`turn_items`).
pub(crate) fn turn<T>(items: &mut [T], width: usize, left: bool) {
    match left {
        true => items.rotate_left(width),
        false => items.rotate_right(width),
    }
}

/// `xs.remove_many(places)` (spec 2.2): the items of list `p` at
/// `places` (both owned), in that order, in a new list with no limit.
/// Every position is checked first, so a panic leaves `p` as it was.
pub fn items_at(p: i64, places: i64, line: i32) -> i64 {
    let at = places_of(places);
    taken(&at, p, line);
    let made = crate::heap::alloc_slots(obj(p).ty(), 0, Vec::new());
    for i in at {
        crate::lists::push_item(made, crate::shapes::item_owned(p, i as usize) as u64);
    }
    release(p);
    made
}

/// `xs.remove_many(places)`'s second half: list `p` (owned) without its
/// items at `places` (owned), in place when nothing else holds it. One
/// pass swaps each kept item back over those taken out, which end up last
/// and are cut off as a `pop` does.
pub fn remove_many(p: i64, places: i64, line: i32) -> i64 {
    let at = places_of(places);
    let taken = taken(&at, p, line);
    let Some(first) = taken.iter().position(|t| *t) else {
        return p;
    };
    let q = crate::heap::unique(p);
    let ty = obj(q).ty();
    let mut to = first;
    let moves = (first..taken.len()).filter(|i| !taken[*i]).map(|from| {
        to += 1;
        (to - 1, from)
    });
    if let size @ 1.. = crate::flat::item_size(ty) {
        with_packed(q, |_, w| {
            for (to, from) in moves {
                let item = crate::flat::get_item(w, from, size);
                crate::flat::set_item(w, to, size, item);
            }
        });
    } else if crate::flat::columns(ty) {
        moves.for_each(|(to, from)| crate::columns::swap(q, to, from));
    } else {
        let width = crate::flat::width(ty).max(1);
        let words = crate::heap::slots_mut(q);
        for (to, from) in moves {
            for k in 0..width {
                words.swap(to * width + k, from * width + k);
            }
        }
    }
    truncate_list(q, taken.len() - at.len());
    q
}

/// The positions in list `places` (owned) of `Int`s.
fn places_of(places: i64) -> Vec<i64> {
    let at = crate::heap::slots(places).iter().map(|w| *w as i64);
    let at = at.collect();
    release(places);
    at
}

/// Which of the items of list `p` (owned) are at `places`, or the panic.
fn taken(places: &[i64], p: i64, line: i32) -> Vec<bool> {
    let at = places.iter().map(|i| i128::from(*i));
    kavach_runtime_core::taken_out(at, len_of(p))
        .unwrap_or_else(|why| panic_holding(&why, line, &[(p, obj(p).ty())]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capacity::{capacity_op, push};
    use crate::send::tests::{BYTES, set_shapes};
    use kavach_kir::{RtOp, Type};

    /// The bytes of packed list `p`.
    fn bytes(p: i64) -> Vec<u64> {
        (0..len_of(p))
            .map(|i| crate::flat::get_item(crate::heap::slots(p), i, 1))
            .collect()
    }

    /// Items put in and taken out of a packed list, across its words.
    #[test]
    fn packed_items_move_across_words() {
        set_shapes();
        let Type::Ref(id) = BYTES else { unreachable!() };
        let code = 100 + i64::from(id);
        let mut list = capacity_op(RtOp::ListCapacity, 40, 0, code, 0);
        let mut want: Vec<u64> = (0..20).collect();
        for i in &want {
            list = push(list, *i as i64, 0);
        }
        for (at, item) in [(0, 90), (21, 91), (8, 92), (15, 93)] {
            list = insert_checked(list, at, item, 0);
            want.insert(at as usize, item as u64);
            assert_eq!(bytes(list), want);
        }
        for at in [0, 22, 7, 8, 15] {
            list = remove_checked(list, at, 0);
            want.remove(at as usize);
            assert_eq!(bytes(list), want);
        }
        release(list);
    }
}
