// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What generated code reads to look up an integer key itself: `m[k] ?? d`
//! probes the index in the program's own code, with no call into the
//! runtime (`compiler/backend/llvm/src/maps.rs`). A call cost two calls
//! and a `RefCell` borrow each key: 10 ns a lookup against C++'s 2.5 in a
//! loop of 20 million (benchmarks/loops `sizedmaps`, 2026-12-09).
//!
//! Each table keeps an `IntView` up to date: where its buckets are, the
//! mask, the seed and the empty key. Generated code asks for the view's
//! address once (`kv_map_int_view`), which stays the same while the map
//! lives, and reads the fields each lookup. Whenever the table can't be
//! read that way (no integer index yet, or the strong hash, which only
//! the runtime computes), `slow` is set and generated code calls
//! `kv_map_get_int` as before. Generated code probes a few buckets only,
//! then calls the runtime too, so every long probe is still seen and
//! watched (`table.rs`).
//!
//! `m[k] = v` for an integer key and a plain value is done in generated
//! code too, while the map is held once and has room: the key's bucket
//! is found the same way, and a new key is written to its bucket, its
//! entry number to `numbers`, and its key and value to the end of the
//! table's entries, which follow the view (`entries.rs`). Room means
//! the entries' buffer has it, the index stays at most half full and
//! the map's limit isn't reached. Anything else calls the runtime.

use super::{Bucket, Table};

/// Where a table's integer index is, for generated code. The field
/// offsets are fixed: generated code reads `buckets` at 0, `mask` at 8,
/// `seed` at 16, `none` at 24, `slow` at 32 and `numbers` at 40, and the
/// table's `Entries` right after the view, at 48.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntView {
    /// The address of the first `Bucket`.
    buckets: usize,
    /// The number of buckets less 1 (a power of two less 1).
    mask: u64,
    /// The cheap hash's seed: a key's first bucket is
    /// `((key ^ seed) * 2) & mask`.
    seed: u64,
    /// The key of an empty bucket. A lookup of this very key goes to the
    /// runtime, which keeps it aside.
    none: u64,
    /// Not 0: the runtime must look up every key.
    slow: u64,
    /// The address of the first entry number (`Table::fast_e`, a `u32`
    /// for each bucket: the entry's number plus 1).
    numbers: usize,
}

const _: () = {
    assert!(std::mem::offset_of!(IntView, buckets) == 0);
    assert!(std::mem::offset_of!(IntView, mask) == 8);
    assert!(std::mem::offset_of!(IntView, seed) == 16);
    assert!(std::mem::offset_of!(IntView, none) == 24);
    assert!(std::mem::offset_of!(IntView, slow) == 32);
    assert!(std::mem::offset_of!(IntView, numbers) == 40);
    assert!(std::mem::offset_of!(Table, view) == 0);
    assert!(std::mem::offset_of!(Table, slots) == 48);
    assert!(std::mem::offset_of!(Bucket, key) == 0);
    assert!(std::mem::offset_of!(Bucket, value) == 8);
    assert!(std::mem::size_of::<Bucket>() == 16);
};

impl IntView {
    /// A view generated code never probes.
    pub(super) const SLOW: IntView = IntView {
        buckets: 0,
        mask: 0,
        seed: 0,
        none: 0,
        slow: 1,
        numbers: 0,
    };
}

/// The view of a map that isn't one (`kv_map_int_view`): always slow.
static NO_VIEW: IntView = IntView::SLOW;

impl Table {
    /// Brings the view up to date: called whenever the integer index is
    /// made again, moved, or switched to the strong hash.
    pub(super) fn sync_view(&mut self) {
        self.view = if self.int_keys && !self.strong && !self.fast.is_empty() {
            IntView {
                buckets: self.fast.as_ptr() as usize,
                mask: self.fast.len() as u64 - 1,
                seed: self.seed,
                none: self.none,
                slow: 0,
                numbers: self.fast_e.as_ptr() as usize,
            }
        } else {
            IntView::SLOW
        };
    }
}

/// A copy has buckets of its own, so its view is made again: a copied
/// view would read the original's.
impl Clone for Table {
    fn clone(&self) -> Table {
        let mut copy = Table {
            seed: self.seed,
            none: self.none,
            slots: self.slots.clone(),
            hashes: self.hashes.clone(),
            index: self.index.clone(),
            fast: self.fast.clone(),
            fast_e: self.fast_e.clone(),
            aside: self.aside,
            int_keys: self.int_keys,
            strong: self.strong,
            long_probe: self.long_probe.clone(),
            room: self.room,
            gone: self.gone.clone(),
            view: IntView::SLOW,
        };
        copy.sync_view();
        copy
    }
}

/// The address of map `map`'s `IntView` (`map` borrowed). It is the same
/// for as long as the map lives, as the table sits in its own box, so
/// generated code may ask once before a loop.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_int_view(map: i64) -> i64 {
    match &*crate::heap::data(map).borrow() {
        crate::heap::Data::Map(t) => &t.view as *const IntView as i64,
        _ => &NO_VIEW as *const IntView as i64,
    }
}

/// How far the pointer to a map's table is from the start of the map's
/// object: where generated code that sets a key finds the view, the
/// table's first field, with no call for each key (`maps.rs`). A call
/// would sit in the loop, as the map it is asked of may change there.
/// Every map object holds `Data::Map`, at the place Rust's layout gives,
/// the same for all of them; it is found once, on a map made for that.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_table_at() -> i64 {
    static AT: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *AT.get_or_init(|| {
        let cell = std::cell::RefCell::new(crate::heap::Data::Map(Box::default()));
        let start = &cell as *const _ as usize;
        let field = match &*cell.borrow() {
            crate::heap::Data::Map(t) => t as *const Box<Table> as usize,
            _ => start,
        };
        (std::mem::offset_of!(crate::heap::WithData, data) + field - start) as i64
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks `key` up the way generated code does, reading the view only;
    /// `None` where generated code would call the runtime.
    fn probe(view: &IntView, key: u64) -> Option<Option<u64>> {
        if view.slow != 0 || key == view.none {
            return None;
        }
        let buckets = view.buckets as *const Bucket;
        let mut at = (key ^ view.seed).wrapping_mul(2) & view.mask;
        for _ in 0..8 {
            // SAFETY: `at` is at most `mask`, inside the table's buckets,
            // which the test's table holds unchanged.
            #[allow(unsafe_code)]
            let b = unsafe { *buckets.add(at as usize) };
            if b.key == key {
                return Some(Some(b.value));
            }
            if b.key == view.none {
                return Some(None);
            }
            at = (at + 1) & view.mask;
        }
        None
    }

    /// The table of a real map object is where `kv_map_table_at` says.
    #[test]
    fn a_maps_table_is_where_generated_code_looks() {
        // Of no program's type, so it is never let go of.
        let map = crate::heap::alloc(
            kavach_kir::Type::I64,
            crate::heap::Data::Map(Box::default()),
        );
        let at = (map + kv_map_table_at()) as *const *const Table;
        // SAFETY: `map` is a live map object, and `at` is inside it.
        let found = unsafe { *at };
        match &*crate::heap::data(map).borrow() {
            crate::heap::Data::Map(t) => assert_eq!(found, &**t as *const Table),
            _ => panic!("a map object holds a table"),
        }
        assert_eq!(found as i64, kv_map_int_view(map));
    }

    /// The view finds what `get_int` finds, after growing, and a table
    /// switched to the strong hash, or copied, is read rightly too.
    #[test]
    fn the_view_reads_what_the_table_holds() {
        let mut t = Table::default();
        assert!(probe(&t.view, 1).is_none(), "no index yet: slow");
        for k in 0..5000u64 {
            t.insert_int(k * 3, k);
        }
        for k in 0..15_000u64 {
            if let Some(found) = probe(&t.view, k) {
                assert_eq!(found, t.get_int(k), "key {k}");
            }
        }
        assert_eq!(probe(&t.view, 300), Some(Some(100)));
        let copy = t.clone();
        assert_eq!(probe(&copy.view, 300), Some(Some(100)));
        assert_ne!(copy.view.buckets, t.view.buckets);
        t.make_strong();
        assert!(probe(&t.view, 300).is_none(), "strong hash: slow");
    }
}
