// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists that read their numbers in place from a mapped file:
//! `tensor.view_bytes` (spec 14.33, decision 0184). A view is an
//! ordinary list object whose `ptr` points into the mapping, with `cap` 0
//! and `fixed_len` `VIEW`. Reading it needs no change: generated code and
//! the runtime read `ptr` as they read any list. Nothing may write it, as
//! the pages are read only:
//!
//! - `rc::unique` copies a view, even one held once, so every change the
//!   runtime makes lands in the program's own memory;
//! - `lists::with_words` and `with_packed`, which take a buffer apart as
//!   a `Vec`, first give a view a buffer of its own (`own`);
//! - generated code's push finds no room (`cap` 0), and its set checks
//!   `cap` too, so both call the runtime;
//! - freeing a view gives back only its header (`forget`).
//!
//! The mapping a view reads is kept in `HELD`, keyed by the view, so no
//! list grows a field. It is let go with the view's last holder.

use crate::heap::{LIST, ListObj, list_mut, list_ref, obj, obj_mut, slots};
use crate::rt_map::Mapping;
use kavach_kir::{Shape, Type};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// `Obj::fixed_len` of a view (1 and 2 mark rings, `ring.rs`).
pub(crate) const VIEW: u16 = 3;

/// The mapping each view reads, by the view's address. A view can go to
/// another thread as it is (`send::sole`), so the table is shared.
static HELD: Mutex<Option<HashMap<usize, Arc<Mapping>>>> = Mutex::new(None);

fn held<R>(f: impl FnOnce(&mut HashMap<usize, Arc<Mapping>>) -> R) -> R {
    let mut table = HELD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(table.get_or_insert_with(HashMap::new))
}

/// Whether `p` is a view.
pub(crate) fn is_view(p: i64) -> bool {
    let o = obj(p);
    o.kind == LIST && o.fixed_len == VIEW
}

/// `tensor.view_bytes`' hook, `matrix.view_id<T>(b)`: a view of the
/// numbers of `b` (owned), in an optional of type `result`; 0 (`none`)
/// when they can't be read in place, and `std.tensor` copies them.
pub fn view_op(b: i64, result: Type) -> i64 {
    let mapping = match &*crate::heap::data(b).borrow() {
        crate::heap::Data::Mapped(m) => Some(m.clone()),
        _ => None,
    };
    crate::heap::release(b);
    let (Some(m), Shape::Optional(list)) = (mapping, crate::heap::shape(result)) else {
        return 0;
    };
    match crate::heap::shape(*list) {
        Shape::List(item) if !item.is_ref() => view_of(m, *list),
        _ => 0,
    }
}

/// A view of type `ty`, a list of numbers, over all of `m`: 0 when its
/// bytes don't start at a multiple of 8 or don't fill whole 8-byte words
/// (the runtime reads a list's buffer as words), when they are empty, or
/// on a big-endian processor, where the numbers would need turning.
pub(crate) fn view_of(m: Arc<Mapping>, ty: Type) -> i64 {
    let bytes = m.bytes();
    let size = match crate::flat::item_size(ty) {
        0 => 8,
        n => n,
    };
    let aligned = (bytes.as_ptr() as usize).is_multiple_of(8) && bytes.len().is_multiple_of(8);
    if bytes.is_empty() || !aligned || cfg!(target_endian = "big") {
        return 0;
    }
    let (ptr, len) = (bytes.as_ptr() as *mut u64, bytes.len() / size);
    new_view(ty, ptr, len, m)
}

/// A view of type `ty`: `len` numbers at `ptr`, in mapping `m`.
fn new_view(ty: Type, ptr: *mut u64, len: usize, m: Arc<Mapping>) -> i64 {
    crate::live::count_live(1);
    let o = Box::new(ListObj {
        head: crate::heap::head(ty, 0, LIST, VIEW),
        ptr,
        len,
        cap: 0,
    });
    let p = Box::into_raw(o) as i64;
    held(|t| t.insert(p as usize, m));
    p
}

/// A new view of what view `p` reads, for a task on another thread
/// (`send::copy`): the pages are read only, so both may read them.
pub(crate) fn copy_of(p: i64) -> Option<i64> {
    if !is_view(p) {
        return None;
    }
    let m = held(|t| t.get(&(p as usize)).cloned())?;
    let l = list_ref(p);
    Some(new_view(obj(p).ty(), l.ptr, l.len, m))
}

/// Gives view `p` a buffer of its own, holding the same numbers, so it
/// can change; any other list is left as it is. Past its last number
/// the buffer is zero, as a packed list's always is (`lists.rs`).
pub(crate) fn own(p: i64) {
    if !is_view(p) {
        return;
    }
    let ty = obj(p).ty();
    let (len, size) = (list_ref(p).len, crate::flat::item_size(ty));
    let n = match size {
        0 => len,
        _ => crate::flat::words_for(len, size),
    };
    let mut words = Vec::with_capacity(n);
    words.extend_from_slice(slots(p));
    if size != 0 && !(len * size).is_multiple_of(8) {
        // A view made shorter (`pop`) can end part-way into a word.
        let keep = (len * size % 8) * 8;
        if let Some(last) = words.last_mut() {
            *last &= (1u64 << keep) - 1;
        }
    }
    let cap = match size {
        0 => words.capacity(),
        _ => words.capacity() * 8 / size,
    };
    let mut words = std::mem::ManuallyDrop::new(words);
    let l = list_mut(p);
    (l.ptr, l.cap) = (words.as_mut_ptr(), cap);
    obj_mut(p).fixed_len = 0;
    held(|t| t.remove(&(p as usize)));
}

/// Frees view `p`'s header and lets its mapping go (`rc::free`): its
/// numbers are the file's, not the program's to give back.
#[allow(unsafe_code)]
pub(crate) fn forget(p: i64) {
    held(|t| t.remove(&(p as usize)));
    // SAFETY: a view is made as a boxed `ListObj` (`new_view`)
    // and freed once, when its last holder lets go; its buffer isn't
    // the program's, so only the header goes.
    drop(unsafe { Box::from_raw(p as *mut ListObj) });
}

/// Whether `p`'s mapping is held, for tests.
#[cfg(test)]
pub(crate) fn holds(p: i64) -> bool {
    held(|t| t.contains_key(&(p as usize)))
}

#[cfg(test)]
#[path = "mapped_lists/tests.rs"]
mod tests;
