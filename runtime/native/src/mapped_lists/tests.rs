// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Views of a mapped file (decision 0184): read in place, copied by a set
//! or a push, a view again for a task on another thread, the mapping let
//! go with the last holder, and numbers that aren't aligned not viewed.

use super::{holds, is_view, view_of};
use crate::heap::{list_mut, list_ref, obj, release, retain, slots};
use crate::rt_map::Mapping;
use crate::send::tests::{BYTES, INTS, set_shapes};
use std::sync::Arc;

/// The part `at..at + len` of a new file holding `bytes`, mapped.
fn mapped(name: &str, bytes: &[u8], at: i64, len: i64) -> Arc<Mapping> {
    let path = std::env::temp_dir().join(format!("kavach-views-{}-{name}", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let m = crate::rt_map::map(path.to_str().unwrap(), at, len).unwrap();
    // The mapping keeps the pages; the name can go (not on Windows,
    // where a mapped file can't be removed: the system's temp folder
    // keeps it).
    let _ = std::fs::remove_file(&path);
    m
}

/// The little-endian bytes of `ints`.
fn le(ints: &[i64]) -> Vec<u8> {
    ints.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// Whether list `p`'s numbers are at the mapping's bytes.
fn in_place(p: i64, m: &Mapping) -> bool {
    std::ptr::eq(list_ref(p).ptr as *const u8, m.bytes().as_ptr())
}

#[test]
fn a_view_reads_the_numbers_in_place() {
    set_shapes();
    let m = mapped("in-place", &le(&[1, -2, 3, 4]), 0, i64::MAX);
    let p = view_of(m.clone(), INTS);
    assert!(is_view(p) && in_place(p, &m), "no copy");
    assert_eq!(slots(p), &[1, (-2i64) as u64, 3, 4]);
    release(p);
}

#[test]
fn a_set_or_a_push_copies_a_view() {
    set_shapes();
    let m = mapped("set-push", &le(&[1, 2, 3, 4]), 0, i64::MAX);
    // Held twice: the change gets a copy, and the view still reads the file.
    let p = view_of(m.clone(), INTS);
    retain(p);
    let q = crate::rt_data::kv_set(p, 0, 9);
    assert_ne!(q, p);
    assert_eq!(slots(q), &[9, 2, 3, 4]);
    assert!(is_view(p) && in_place(p, &m) && !is_view(q));
    release(q);
    // Held once: the same list, its numbers now the program's own.
    let pushed = crate::capacity::push(p, 5, 0);
    assert_eq!(pushed, p);
    assert!(!is_view(p) && !in_place(p, &m) && !holds(p));
    assert_eq!(slots(p), &[1, 2, 3, 4, 5]);
    release(p);
    assert_eq!(&m.bytes()[..8], &le(&[1])[..], "the file is as it was");
}

#[test]
fn a_task_on_another_thread_gets_a_view_not_a_copy() {
    set_shapes();
    let m = mapped("task", &le(&[7, 8]), 0, i64::MAX);
    let p = view_of(m.clone(), INTS);
    let c = crate::send::copy(p as u64, INTS) as i64;
    assert_ne!(c, p, "an object of its own");
    assert!(is_view(c) && in_place(c, &m), "reading the same pages");
    assert_eq!(slots(c), &[7, 8]);
    release(c);
    release(p);
}

#[test]
fn the_last_holder_lets_the_mapping_go() {
    set_shapes();
    let m = mapped("last", &le(&[1, 2]), 0, i64::MAX);
    let p = view_of(m.clone(), INTS);
    retain(p);
    assert_eq!(Arc::strong_count(&m), 2);
    release(p);
    assert!(holds(p) && Arc::strong_count(&m) == 2, "one holder left");
    release(p);
    assert_eq!(Arc::strong_count(&m), 1, "let go with the view");
}

#[test]
fn numbers_not_aligned_are_not_viewed() {
    set_shapes();
    let bytes: Vec<u8> = (0..32).collect();
    // From byte 4: not a multiple of 8.
    assert_eq!(view_of(mapped("at-4", &bytes, 4, 16), INTS), 0);
    // 12 bytes: no whole number of words.
    assert_eq!(view_of(mapped("len-12", &bytes, 8, 12), BYTES), 0);
    assert_eq!(view_of(mapped("empty", &bytes, 8, 0), BYTES), 0);
    let p = view_of(mapped("bytes", &bytes, 8, 16), BYTES);
    assert!(is_view(p));
    assert_eq!(crate::heap::len_of(p), 16);
    release(p);
}

#[test]
fn a_shorter_view_gets_zeros_past_its_end() {
    set_shapes();
    let bytes: Vec<u8> = (1..=16).collect();
    let p = view_of(mapped("shorter", &bytes, 0, i64::MAX), BYTES);
    list_mut(p).len = 11;
    super::own(p);
    assert!(!is_view(p));
    assert_eq!(obj(p).rc, 1);
    let words = slots(p);
    assert_eq!(words[1], u64::from_le_bytes([9, 10, 11, 0, 0, 0, 0, 0]));
    release(p);
}
