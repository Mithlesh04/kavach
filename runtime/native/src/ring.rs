// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A push onto a full ring (spec 2.2) in O(1). A ring is a list: what
//! reads it, generated code or the runtime, finds its items at `ptr`,
//! `len` of them, oldest first, as for any list, and nothing here changes
//! that.
//!
//! The first push onto a full ring of `n` items moves them into a buffer
//! with room for `2n`. From then on the items are a window of that
//! buffer: a push drops the oldest item by moving `ptr` on one item, and
//! writes the new one just past the last. When the window reaches the
//! end of the buffer, its items move back to the start: once every `n`
//! pushes, so a push costs O(1) on average, where moving every item down
//! one place cost O(n) each time.
//!
//! Such a ring has `fixed_len` `WINDOW`, and keeps in `tag` how many items
//! its window starts into its buffer. Its `cap` stays `n`, its length, so
//! generated code's push, which stores in place only while `len < cap`,
//! always comes here. Code that changes a list's buffer as a `Vec`
//! (`lists::with_words`, `with_packed`) first gives the ring a buffer of its own size
//! (`settle`), and freeing gives back the whole buffer (`buffer`).
//!
//! A packed ring (small numbers, `k` to a word) can't move `ptr` by one
//! item, as an item can't start part-way into a word. Its buffer keeps
//! `k` rows instead, each shifted one item on from the last, and `ptr`
//! points into the row where the oldest item starts a word
//! (`push_packed`).

use crate::heap::{LIST, list_mut, list_ref, obj, obj_mut, slots};

/// `Obj::fixed_len` of a ring whose items are a window of its buffer.
pub(crate) const WINDOW: u16 = 2;

/// Whether `p` is a ring whose items are a window of its buffer.
fn windowed(p: i64) -> bool {
    let o = obj(p);
    o.kind == LIST && o.fixed_len == WINDOW
}

/// Words per item of list `p` (1 when not flat).
fn width(p: i64) -> usize {
    crate::flat::width(obj(p).ty()).max(1)
}

/// Where the buffer of ring `p` starts, and how many words it has room
/// for, when its items are a window of it; `None` for any other list.
pub(crate) fn buffer(p: i64) -> Option<(*mut u64, usize)> {
    if !windowed(p) {
        return None;
    }
    let (start, n) = (obj(p).tag as usize, list_ref(p).len);
    if let size @ 1.. = crate::flat::item_size(obj(p).ty()) {
        let (row, at) = rows(n, size, start);
        return Some((list_ref(p).ptr.wrapping_sub(at), 8 / size * row));
    }
    let w = width(p);
    Some((list_ref(p).ptr.wrapping_sub(start * w), 2 * n * w))
}

/// A packed ring's window of `n` items of `size` bytes (`push_packed`):
/// the words in each of its rows, and how many words into its buffer its
/// items start when the oldest is item `start` of the window.
fn rows(n: usize, size: usize, start: usize) -> (usize, usize) {
    let k = 8 / size;
    let row = crate::flat::words_for(2 * n + k, size);
    let j = (k - start % k) % k;
    (row, j * row + (start + j) / k)
}

/// Gives ring `p` (held only by the caller) a buffer of exactly its size
/// again, when its items are a window: for code that changes the buffer
/// as a `Vec`.
#[allow(unsafe_code)]
pub(crate) fn settle(p: i64) {
    let Some((base, room)) = buffer(p) else {
        return;
    };
    let n = list_ref(p).len;
    // A packed ring's words past its last item are zero (`push_packed`).
    let mut items = Vec::with_capacity(slots(p).len());
    items.extend_from_slice(slots(p));
    // SAFETY: the window's buffer is a `Vec<u64>` taken apart with room
    // for `room` words (`push_full`), given back once: its words are
    // plain numbers, and the items' references moved to `items`.
    drop(unsafe { Vec::from_raw_parts(base, 0, room) });
    let mut items = std::mem::ManuallyDrop::new(items);
    let l = list_mut(p);
    (l.ptr, l.cap) = (items.as_mut_ptr(), n);
    let o = obj_mut(p);
    (o.fixed_len, o.tag) = (1, 0);
}

/// Ring `p` (held only by the caller), full with `n` items (`n` > 0),
/// with its oldest item dropped and `item` (owned) added last.
#[allow(unsafe_code)]
pub(crate) fn push_full(p: i64, item: u64, n: usize) {
    let ty = obj(p).ty();
    release_first(p);
    if let size @ 1.. = crate::flat::item_size(ty) {
        return push_packed(p, item, n, size);
    }
    // A ring by columns (spec 2.26) has no window: its items move down one.
    if crate::flat::columns(ty) {
        let w = width(p);
        return crate::lists::with_words(p, |rows| {
            rows.drain(..w);
            crate::flat::unbox_into(item as i64, rows);
        });
    }
    let w = width(p);
    let (start, mut buf) = match buffer(p) {
        Some((base, room)) => {
            let start = obj(p).tag as usize;
            // SAFETY: as in `settle`; its first `start + n` items' words
            // are set, the oldest `start` of them dropped already.
            (start, unsafe {
                Vec::from_raw_parts(base, (start + n) * w, room)
            })
        }
        None => {
            let mut buf = Vec::with_capacity(2 * n * w);
            buf.extend_from_slice(&crate::lists::with_words(p, std::mem::take));
            (0, buf)
        }
    };
    // The window starts one item on; at the end of the buffer, its items
    // after the oldest move back to the start.
    let start = if start < n {
        start + 1
    } else {
        buf.copy_within((start + 1) * w.., 0);
        buf.truncate((n - 1) * w);
        0
    };
    // `start + n` items fit in the `2n` of room: no `Vec` grows here.
    if crate::flat::width(ty) == 0 {
        buf.push(item);
    } else {
        crate::flat::unbox_into(item as i64, &mut buf);
    }
    debug_assert_eq!(buf.capacity(), 2 * n * w);
    let mut buf = std::mem::ManuallyDrop::new(buf);
    let l = list_mut(p);
    (l.ptr, l.len, l.cap) = (buf.as_mut_ptr().wrapping_add(start * w), n, n);
    let o = obj_mut(p);
    (o.fixed_len, o.tag) = (WINDOW, start as u32);
}

/// Releases what item 0 of list `p` holds, before it is dropped.
fn release_first(p: i64) {
    let ty = obj(p).ty();
    if crate::flat::packed(ty) {
        return;
    }
    let w = width(p);
    let words = &slots(p)[..w];
    if crate::flat::is_text(ty) {
        crate::text_items::release_all(words);
    } else if crate::shapes::holds_refs(ty) {
        for (i, slot) in words.iter().enumerate() {
            crate::rc::release_slot(*slot as i64, crate::shapes::slot_type(p, i));
        }
    }
}

/// `push_full` for a packed ring, `k = 8 / size` items to a word. Its
/// window keeps `k` rows: row `j` holds the items `j` places on from the
/// start of its words, so the oldest item starts a word in one of them,
/// where `ptr` points. A push writes `item` into every row, `k` writes.
/// When the rows are used up, they are written again from the items:
/// once every `n` pushes or more, so a push costs O(1) on average. The
/// `k` rows of about `2n` items take about `2n` words, as an unpacked
/// ring's window does. The words past the last item stay zero, as
/// `lists::with_packed` keeps them: nothing is written there before it.
#[allow(unsafe_code)]
fn push_packed(p: i64, item: u64, n: usize, size: usize) {
    let k = 8 / size;
    let (row, _) = rows(n, size, 0);
    let room = k * row;
    let old = buffer(p);
    let start = obj(p).tag as usize;
    let fits = old.is_some() && start + n + k <= row * k;
    // When the rows are written again: the items after the oldest, then
    // `item`.
    let items: Vec<u64> = if fits {
        Vec::new()
    } else {
        let words = slots(p);
        (1..n)
            .map(|i| crate::flat::get_item(words, i, size))
            .chain([item])
            .collect()
    };
    let mut buf = match old {
        // SAFETY: as in `settle`; all its words are set.
        Some((base, room)) => unsafe { Vec::from_raw_parts(base, room, room) },
        None => {
            let l = list_ref(p);
            let words = crate::flat::words_for(l.cap, size);
            // SAFETY: a packed list's buffer, of `words` words as
            // `lists::with_packed` keeps it, given back once; its items
            // were read above.
            drop(unsafe { Vec::from_raw_parts(l.ptr, words, words) });
            vec![0; room]
        }
    };
    let start = if fits {
        for (j, words) in buf.chunks_mut(row).enumerate() {
            crate::flat::set_item(words, start + n + j, size, item);
        }
        start + 1
    } else {
        buf.fill(0);
        for (j, words) in buf.chunks_mut(row).enumerate() {
            for (i, v) in items.iter().enumerate() {
                crate::flat::set_item(words, i + j, size, *v);
            }
        }
        0
    };
    debug_assert_eq!(buf.capacity(), room);
    let mut buf = std::mem::ManuallyDrop::new(buf);
    let l = list_mut(p);
    (l.ptr, l.len, l.cap) = (buf.as_mut_ptr().wrapping_add(rows(n, size, start).1), n, n);
    let o = obj_mut(p);
    (o.fixed_len, o.tag) = (WINDOW, start as u32);
}

#[cfg(test)]
mod tests {
    use crate::capacity::{capacity_op, push};
    use crate::heap::{alloc_fixed, len_of, new_text, obj, release, retain, slots, slots_mut};
    use crate::send::tests::{BYTES, INTS, PAIR, PAIRS, STR, set_shapes};
    use kavach_kir::{RtOp, Type};

    /// `Word`, a union, and `[Word]`, a list of objects (`send::tests`).
    const WORD: Type = Type::Ref(1);
    const WORDS: Type = Type::Ref(2);

    /// A new, empty ring of list type `ty` with room for `n` items.
    fn ring(ty: Type, n: i64) -> i64 {
        let Type::Ref(id) = ty else { unreachable!() };
        capacity_op(RtOp::RingCapacity, n, 0, 100 + i64::from(id), 0)
    }

    /// The items of a ring of numbers, oldest first.
    fn numbers(p: i64) -> Vec<i64> {
        (0..len_of(p))
            .map(|i| crate::shapes::slot_at(p, i).0)
            .collect()
    }

    /// Each push onto a full ring of numbers, packed or not, keeps the
    /// last `n` pushed, oldest first, also when its window moves back to
    /// the start of its buffer.
    #[test]
    fn a_full_ring_keeps_the_last_n_in_order() {
        set_shapes();
        for ty in [INTS, BYTES] {
            for n in [1, 2, 5] {
                let mut r = ring(ty, n);
                for i in 0..20 * n {
                    r = push(r, i, 0);
                    let oldest = (i + 1 - n).max(0);
                    assert_eq!(numbers(r), (oldest..=i).collect::<Vec<_>>());
                }
                release(r);
            }
        }
    }

    /// A ring pushed onto while something else holds it is copied first:
    /// each holder keeps its own items.
    #[test]
    fn a_shared_full_ring_is_copied_before_a_push() {
        set_shapes();
        let mut r = ring(INTS, 3);
        for i in 0..7 {
            r = push(r, i, 0);
        }
        retain(r);
        let copy = push(r, 7, 0);
        let copy = push(copy, 8, 0);
        assert_eq!(numbers(r), [4, 5, 6]);
        assert_eq!(numbers(copy), [6, 7, 8]);
        release(r);
        release(copy);
    }

    /// A `Pair` record of `i` and `10 * i`.
    fn pair(i: i64) -> i64 {
        let pair = alloc_fixed(PAIR, 0, 2);
        slots_mut(pair).copy_from_slice(&[i as u64, 10 * i as u64]);
        pair
    }

    /// A ring of records kept flat, two words an item, keeps their fields.
    #[test]
    fn a_full_ring_of_records_keeps_their_fields() {
        set_shapes();
        let mut r = ring(PAIRS, 2);
        for i in 0..9 {
            r = push(r, pair(i), 0);
        }
        assert_eq!(slots(r), [7, 70, 8, 80]);
        release(r);
    }

    /// Each item a full ring drops is released once, and the ones it keeps
    /// are held until the ring goes.
    #[test]
    fn a_full_ring_releases_what_it_drops() {
        set_shapes();
        let words: Vec<i64> = (0..9)
            .map(|i| {
                let word = alloc_fixed(WORD, 0, 1);
                slots_mut(word)[0] = new_text(&i.to_string(), STR) as u64;
                word
            })
            .collect();
        let mut r = ring(WORDS, 2);
        for &word in &words {
            retain(word);
            r = push(r, word, 0);
        }
        let counts = |words: &[i64]| words.iter().map(|w| obj(*w).rc).collect::<Vec<_>>();
        assert_eq!(counts(&words), [1, 1, 1, 1, 1, 1, 1, 2, 2]);
        release(r);
        assert_eq!(counts(&words), [1; 9]);
        words.into_iter().for_each(release);
    }

    /// Full rings pushed onto many times, one freed as a window and one
    /// given a buffer of its own size first (`settle`).
    fn windows_made_and_let_go() {
        let same: fn(i64) -> i64 = |i| i;
        for (ty, item) in [(INTS, same), (PAIRS, pair), (BYTES, same)] {
            let mut r = ring(ty, 3);
            for i in 0..10 {
                r = push(r, item(i), 0);
            }
            release(r);
        }
        for ty in [INTS, BYTES] {
            let mut r = ring(ty, 3);
            for i in 0..10 {
                r = push(r, i, 0);
            }
            crate::lists::with_slots(r, |_| ());
            assert_eq!(numbers(r), [7, 8, 9]);
            release(r);
        }
    }

    /// A window's buffer goes back with the size it was taken with.
    #[test]
    fn windows_give_back_what_they_took() {
        set_shapes();
        // Once first, for what the runtime makes once per thread.
        windows_made_and_let_go();
        let (wrong, held) = crate::rt_memory::watch::watch(windows_made_and_let_go);
        assert_eq!(wrong, 0, "blocks given back with the wrong size");
        assert_eq!(held, 0, "blocks never given back");
    }
}
