// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Copying a value for a task that runs at the same time as others
//! (decision 0020). Reference counts are not atomic, so two threads
//! running at once must never hold the same object: a task that runs
//! ahead gets a copy of every object its closure holds.
//!
//! Values shared on purpose (`Shared`, channels, tasks) are objects
//! around a *cell*, counted atomically: a copy is a new object around the
//! same cell. What a `Shared` cell holds is used under the cell's lock
//! (decision 0052); freeing an object around a cell, which may free what
//! the cell holds, waits for the turn (`rt_tasks::turn`). Compiled regular
//! expressions are shared as they are: nothing in them changes.
//!
//! The invariant, with tasks on several cores: every object is reachable
//! from one thread's values only, or only from one cell's value, which a
//! thread reaches under the cell's lock. So a value crosses into a cell or
//! out of one as a copy: `Shared(v)`, `set`, `get` and `update` (through
//! `get` and `set`), and channels' `put` and `take`.

use crate::heap::{
    Data, FIXED, alloc_fixed, data, has_data, new_obj, obj, release_slot, slot_type, slots,
    slots_mut,
};
use crate::shapes::{holds_refs, shape};
use crate::text_items::{INLINE, WIDTH};
use kavach_kir::{Shape, Type};
use std::sync::Arc;

pub use shared::{
    SharedCell, is_weak, kv_rt_weak, leaked_shared, lend_shared, new_shared, set_shared,
    shared_field, shared_value, with_shared_value, with_weak_value,
};
pub use update::shared_lock;
pub(crate) use update::{keep_lent, let_go_after_panic};

// SAFETY: a task's cell is written by the task's own thread and read by
// its waiters, and each write comes before each read it must be seen by:
// - `result`, `quiet` and `event` are set by the task's thread before
//   `Scheduler::end(id)`, which marks the task done under its worker's
//   mutex (`event` is set by the spawner of a replayed event, a coroutine
//   task, before it runs: on the spawner's thread, `rt_replays.rs`). A
//   waiter reads them only after `wait_for` or `join` saw the task done
//   under that mutex, and the end's hooks only after `is_done` did
//   (`rt_task_errors::show_ended`), so the mutex's release and acquire
//   order the writes before the reads.
//   Waiters on several cores only read `result`, and each takes a copy of
//   the value when copies of the task may be elsewhere
//   (`rt_task_errors::taken`).
// - `read` is atomic: waiters on several cores may set it at once.
// - `text` is a `OnceLock`, set once by the task's thread as it fails:
//   the end's hooks read it, never the error `free_task` may free.
// - `free_task` runs where the last copy goes, after `turn()`, when the
//   task's thread has let go of its own copy, before `end`.
// - `let_go` takes the value out where the program's last copy goes,
//   after `turn()`, once `is_done` saw the task end: no waiter is left.
// The `Arc`'s count is atomic. (`ChanObj` needs no such argument: its
// state is behind a `Spin`, so it is `Send` and `Sync` as it is.)
#[allow(unsafe_code)]
unsafe impl Send for crate::rt_tasks::TaskObj {}
#[allow(unsafe_code)]
unsafe impl Sync for crate::rt_tasks::TaskObj {}

/// What tells copies of one cell from other values: the cell's address.
pub fn identity(p: i64) -> usize {
    match &*data(p).borrow() {
        Data::Shared(c) => Arc::as_ptr(c) as usize,
        Data::Weak(c) => c.as_ptr() as usize,
        Data::Task(t) => Arc::as_ptr(t) as usize,
        Data::Channel(c) => Arc::as_ptr(c) as usize,
        // Apart from the sender's: the two ends are different values.
        Data::Receiver(r) => Arc::as_ptr(r.chan()) as usize + 1,
        Data::Reader(r) => Arc::as_ptr(r) as usize,
        Data::Socket(s) => s.address(),
        _ => p as usize,
    }
}

/// Before object `p`, around a cell, is freed: when it is the cell's last
/// copy, what the cell holds is released (`kv_free`).
pub fn free_cell(p: i64) {
    crate::rt_tasks::turn();
    let item = match shape(obj(p).ty()) {
        Shape::Shared(t) | Shape::Task(t) | Shape::Channel(t) => *t,
        _ => Type::Unit,
    };
    match &*data(p).borrow() {
        Data::Shared(c) if Arc::strong_count(c) == 1 => release_slot(c.value.get() as i64, item),
        Data::Task(t) if Arc::strong_count(t) == 1 => crate::rt_task_errors::free_task(t, item),
        Data::Task(t) if obj(p).tag != crate::rt_tasks::RUNTIME => {
            crate::rt_task_errors::let_go(t, item)
        }
        Data::Channel(c) if Arc::strong_count(c) == 1 => crate::rt_channels::free_chan(c, item),
        Data::Receiver(r) if Arc::strong_count(r.chan()) == 1 => {
            crate::rt_channels::free_chan(r.chan(), item)
        }
        _ => {}
    }
}
/// A copy of `slot` (of type `ty`) that shares no object with it, owned
/// by the caller. Every value can be copied: a cell is shared through its
/// atomic count, a regular expression as it is (see the top of this file).
pub fn copy(slot: u64, ty: Type) -> u64 {
    let made = copy_part(slot, ty);
    // Before anyone reads the copy: one nested too deeply has holes.
    crate::walks::check(0);
    made
}

/// `copy`, for a value inside the one being copied.
fn copy_part(slot: u64, ty: Type) -> u64 {
    if !ty.is_ref() || slot == 0 || crate::walks::too_deep() {
        return if ty.is_ref() { 0 } else { slot };
    }
    let p = slot as i64;
    let (own, tag) = (obj(p).ty(), obj(p).tag);
    if has_data(p) {
        // Only this thread reaches `p` (the invariant at the top of this
        // file). `Shared(v)` once kept `v` as it was, so one object could be
        // in a cell and in its maker's variables, and two threads read it
        // at once ("already mutably borrowed", seen under load in
        // `06-memory/drop-runs-once-for-copies-on-other-cores.kav`).
        let mut d = data(p).borrow().clone();
        if let Data::View(..) = d {
            // A view goes as text of its own; its string stays here.
            d = Data::Str(crate::heap::with_str(p, crate::text::Text::of));
        }
        match &mut d {
            Data::Map(t) => {
                for (i, s) in t.slots.iter_mut().enumerate() {
                    *s = copy_part(*s, slot_type(p, i));
                }
            }
            Data::Context(c) => c.1 = copy_part(c.1, own),
            // The document is shared as it is: it never changes. Its list
            // or map is made again on the other side.
            Data::Json(_, _, made) => *made = 0,
            // One more of the program's objects around the task's cell.
            Data::Task(t) if tag != crate::rt_tasks::RUNTIME => {
                t.handles.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            }
            _ => {}
        }
        let made = new_obj(own, tag, Vec::new(), d);
        crate::rc::keep_limit(p, made);
        return made as u64;
    }
    if obj(p).kind == FIXED {
        // A record, tuple or union value: made with its slots in place,
        // with no list of words in between.
        let made = alloc_fixed(own, tag, slots(p).len());
        let words = slots_mut(made);
        words.copy_from_slice(slots(p));
        if holds_refs(own) {
            copy_held(p, own, tag, words);
        }
        crate::rt_drops::copied(p, made);
        return made as u64;
    }
    // A view of a mapped file: a view of the same pages (decision 0184).
    if let Some(view) = crate::mapped_lists::copy_of(p) {
        return view as u64;
    }
    // A list by columns goes as rows, which `new_obj` lays out again.
    let mut words = match crate::flat::columns(own) {
        true => crate::columns::rows(p),
        false => slots(p).to_vec(),
    };
    if crate::flat::packed(own) {
        // Packed numbers: the words carry no references.
        let made = crate::heap::new_list_raw(own, tag, words, crate::heap::list_len_items(p));
        crate::rc::keep_limit(p, made);
        return made as u64;
    }
    if crate::flat::is_text(own) {
        // Long text items are objects; short ones are in the words.
        for item in words.chunks_mut(WIDTH) {
            if (item[1] >> 56) as u8 & INLINE == 0 {
                item[0] = copy_part(item[0], own);
            }
        }
    } else if holds_refs(own) {
        // Numbers, and flat lists of them, are copied with the words.
        copy_held(p, own, tag, &mut words);
    }
    let made = new_obj(own, tag, words, Data::Slots);
    crate::rc::keep_limit(p, made);
    // A `Drop` value's copies are one value: `drop` runs once (spec 6.1).
    crate::rt_drops::copied(p, made);
    made as u64
}

/// Whether `slot` (of type `ty`), owned by the caller, is held by nothing
/// else: no object in it has another holder, so it can go to a task on
/// another thread as it is, with no `copy` (a channel made with
/// `one_sender: true`, spec 9.4), or into a `Shared`. Objects around a
/// cell, views and documents say no, and are copied.
pub fn sole(slot: u64, ty: Type) -> bool {
    if !ty.is_ref() || slot == 0 {
        return true;
    }
    let p = slot as i64;
    // Nested too deeply to look at: `copy` says so.
    if obj(p).rc != 1 || crate::walks::past_limit() {
        return false;
    }
    let (own, tag) = (obj(p).ty(), obj(p).tag);
    if has_data(p) {
        return match &*data(p).borrow() {
            Data::Str(_)
            | Data::Boxed(_)
            | Data::Decimal(_)
            | Data::BigInt(_)
            | Data::BigDecimal(_) => true,
            // Its keys and values in turn, 0 for a removed entry's.
            Data::Map(t) => {
                let types = [slot_type(p, 0), slot_type(p, 1)];
                !types.iter().any(|t| t.is_ref())
                    || (t.slots.iter().enumerate()).all(|(i, s)| sole(*s, types[i % 2]))
            }
            _ => false,
        };
    }
    if !holds_refs(own) || crate::flat::packed(own) {
        return true;
    }
    let words = slots(p);
    if crate::flat::is_text(own) {
        return words
            .chunks(WIDTH)
            .all(|item| (item[1] >> 56) as u8 & INLINE != 0 || sole(item[0], own));
    }
    match shape(own) {
        Shape::List(t) => words.iter().all(|w| sole(*w, *t)),
        Shape::Record { fields, .. } => words.iter().zip(fields).all(|(w, f)| sole(*w, f.ty)),
        Shape::Union { variants, .. } => words
            .iter()
            .zip(&variants[tag as usize].fields)
            .all(|(w, f)| sole(*w, f.ty)),
        _ => words
            .iter()
            .enumerate()
            .all(|(i, w)| sole(*w, slot_type(p, i))),
    }
}

/// Replaces each object in `words`, the slots of object `p` (of type `own`
/// and variant `tag`), with a copy. The slots' types are looked up once
/// for the object, not once a slot: a list of a million records asks for
/// its item type once.
fn copy_held(p: i64, own: Type, tag: u32, words: &mut [u64]) {
    match shape(own) {
        // Not flat (`holds_refs`): one item a word.
        Shape::List(t) => words.iter_mut().for_each(|w| *w = copy_part(*w, *t)),
        Shape::Record { fields, .. } => {
            for (w, f) in words.iter_mut().zip(fields) {
                *w = copy_part(*w, f.ty);
            }
        }
        Shape::Union { variants, .. } => {
            for (w, f) in words.iter_mut().zip(&variants[tag as usize].fields) {
                *w = copy_part(*w, f.ty);
            }
        }
        _ => {
            for (i, w) in words.iter_mut().enumerate() {
                *w = copy_part(*w, slot_type(p, i));
            }
        }
    }
}

pub(crate) mod crossed;
#[cfg(test)]
mod lock_tests;
mod shared;
#[cfg(test)]
pub(crate) mod tests;
mod update;
