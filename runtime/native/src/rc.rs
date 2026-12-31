// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Object lifetimes: reference counts, freeing, and copy-on-write
//! (`unique`). Split from `heap.rs`, which allocates and reads objects.

use crate::heap::{
    DATA, DATA_CLASS, Data, FIXED, LIST, ListObj, WithData, data, fixed_layout, list_ref,
    new_list_raw, new_obj, obj, obj_mut, slot_type, slots,
};
use crate::live::count_live;
use crate::shapes::{holds_refs, shape};
use crate::walks::{free_flat, past_limit};
use kavach_kir::{Shape, Type};
use std::cell::Cell;

pub(crate) fn free(p: i64) {
    count_live(-1);
    if crate::mapped_lists::is_view(p) {
        return crate::mapped_lists::forget(p);
    }
    let o = obj(p);
    // What freeing needs from the header, read before the object is taken
    // apart: the `Box` made of it below ends the header's borrow, so a
    // read of `o` after it was undefined behaviour (Miri).
    let (kind, ty, fixed_len) = (o.kind, o.ty(), o.fixed_len as usize);
    // SAFETY: called once, when the last reference is released; each kind
    // is taken apart the way `new_obj` or `alloc_fixed` made it.
    unsafe {
        match kind {
            LIST if crate::flat::packed(ty) => {
                let window = crate::ring::buffer(p);
                let l = Box::from_raw(p as *mut ListObj);
                // Rounded up, as `lists::with_packed` keeps the buffer;
                // a ring's window gives back its whole buffer (`ring.rs`).
                let (start, cap) = window.unwrap_or_else(|| {
                    (
                        l.ptr,
                        crate::flat::words_for(l.cap, crate::flat::item_size(ty)),
                    )
                });
                drop(Vec::from_raw_parts(start, cap, cap));
            }
            LIST => {
                let width = crate::flat::width(ty).max(1);
                let window = crate::ring::buffer(p);
                let l = Box::from_raw(p as *mut ListObj);
                match window {
                    // A ring's window: its whole buffer goes back (`ring.rs`).
                    Some((start, room)) => drop(Vec::from_raw_parts(start, 0, room)),
                    None => drop(Vec::from_raw_parts(l.ptr, l.len * width, l.cap * width)),
                }
            }
            FIXED if fixed_len <= crate::pool::MAX_SLOTS => {
                crate::pool::give(p as *mut u8, fixed_len)
            }
            FIXED => std::alloc::dealloc(p as *mut u8, fixed_layout(fixed_len)),
            _ => {
                std::ptr::drop_in_place(p as *mut WithData);
                crate::pool::give(p as *mut u8, DATA_CLASS);
            }
        }
    }
}

/// Asked first when an object's last reference goes: `true` when it isn't
/// freed now (a value waiting for its `drop`, `rt_drops.rs`). Set only by
/// programs with `Drop`, so the others don't link that code.
static DROP_HOOK: std::sync::OnceLock<fn(i64) -> bool> = std::sync::OnceLock::new();

pub(crate) fn set_drop_hook(hook: fn(i64) -> bool) {
    let _ = DROP_HOOK.set(hook);
}

/// Runs the `drop`s waiting in this task, and takes those it has and puts
/// others in their place (`rt_drops.rs`): set, as the hook is, only in
/// programs with `Drop`.
static DROP_RUNNER: std::sync::OnceLock<(fn(), SwapDrops)> = std::sync::OnceLock::new();

/// A task's objects waiting for their `drop`, and how many of them wait
/// for the `drop` it is inside of.
pub(crate) type WaitingDrops = (Vec<i64>, usize);

type SwapDrops = fn(WaitingDrops) -> WaitingDrops;

pub(crate) fn set_drop_runner(run: fn(), swap: SwapDrops) {
    let _ = DROP_RUNNER.set((run, swap));
}

/// The running task's waiting `drop`s, with `new` in their place: tasks
/// switch on this thread (`rt_coroutines.rs`).
pub(crate) fn swap_drops(new: WaitingDrops) -> WaitingDrops {
    match DROP_RUNNER.get() {
        Some((_, swap)) => swap(new),
        None => new,
    }
}

/// A task that ended runs the `drop`s of what it held: one cancelled
/// returned at once, past every statement boundary (spec 9.6).
pub(crate) fn run_waiting_drops() {
    if let Some((run, _)) = DROP_RUNNER.get() {
        run();
    }
}

fn waits_for_drop(p: i64) -> bool {
    DROP_HOOK.get().is_some_and(|hook| !UNMADE.get() && hook(p))
}

thread_local! {
    /// Whether what is freed now was never a value of the program (`unmade`).
    static UNMADE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f`, a decode, or the letting go of what a failed one read or of
/// the templates that hold a type's defaults: no `drop` runs for what it frees, which was never a value (spec 2.12).
pub fn unmade<T>(f: impl FnOnce() -> T) -> T {
    struct Before(bool);
    impl Drop for Before {
        fn drop(&mut self) {
            UNMADE.set(self.0);
        }
    }
    let _before = Before(UNMADE.replace(true));
    f()
}

pub fn retain(p: i64) {
    if p != 0 {
        obj_mut(p).rc += 1;
    }
}

/// Frees `p` and releases what it holds: called when its count reaches 0
/// (by generated code too, which counts references itself).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_free(p: i64) {
    if waits_for_drop(p) {
        return;
    }
    free_held::<false>(p);
}

/// Releases what `p` holds, then frees it. `FLAT`: called by `free_flat`,
/// which takes what is nested too deeply for the stack one part after
/// another: a value that holds others of its own type holds them through
/// a record, variant, list, lambda or `context`.
#[inline]
fn free_held<const FLAT: bool>(p: i64) {
    let o = obj(p);
    match o.kind {
        LIST | FIXED if !holds_refs(o.ty()) => {}
        // A list of text holds objects only for its long items.
        LIST if crate::flat::is_text(o.ty()) => crate::text_items::release_all(slots(p)),
        // A list of objects that hold no references themselves (records of
        // numbers, text): each item is freed here when this was its last
        // reference, without going through `kv_free` for each one.
        LIST if matches!(shape(o.ty()), Shape::List(t) if !holds_refs(*t)) => {
            for &slot in slots(p) {
                if slot != 0 {
                    let item = obj_mut(slot as i64);
                    item.rc -= 1;
                    if item.rc == 0 && !waits_for_drop(slot as i64) {
                        free(slot as i64);
                    }
                }
            }
        }
        DATA if !FLAT && too_deep_context(p) => return free_flat(p, free_held::<true>),
        DATA => match &*data(p).borrow() {
            Data::Context(c) => release(c.1 as i64),
            Data::View(of, ..) => release(*of as i64),
            Data::Json(_, _, made) => release(*made),
            Data::Items(list, ..) => release(*list),
            // Cells that copies share (`send.rs`): what they hold goes
            // with the last copy.
            Data::Task(_) | Data::Channel(_) | Data::Receiver(_) | Data::Shared(_) => {
                crate::send::free_cell(p)
            }
            Data::Map(t) => {
                for (i, slot) in t.slots.iter().enumerate() {
                    release_slot(*slot as i64, slot_type(p, i));
                }
            }
            _ => {}
        },
        _ if !FLAT && past_limit() => return free_flat(p, free_held::<true>),
        // A list of objects: every item has the list's item type.
        LIST if crate::flat::width(o.ty()) == 0
            && let Shape::List(t) = shape(o.ty()) =>
        {
            for &slot in slots(p) {
                release_slot(slot as i64, *t);
            }
        }
        // What a lambda or a task was given goes the last made first, as
        // variables do (spec 6.1).
        _ if matches!(shape(o.ty()), Shape::Closure(_)) => {
            for (i, slot) in slots(p).iter().enumerate().rev() {
                release_slot(*slot as i64, slot_type(p, i));
            }
        }
        _ => {
            for (i, slot) in slots(p).iter().enumerate() {
                release_slot(*slot as i64, slot_type(p, i));
            }
        }
    }
    free(p);
}

/// Whether `p` is an error with a `context`, too deep in the stack to go
/// on to the error in it.
fn too_deep_context(p: i64) -> bool {
    matches!(&*data(p).borrow(), Data::Context(_)) && past_limit()
}

pub fn release(p: i64) {
    if p == 0 {
        return;
    }
    let o = obj_mut(p);
    o.rc -= 1;
    if o.rc == 0 {
        kv_free(p);
    }
}

pub fn release_slot(slot: i64, t: Type) {
    if t.is_ref() {
        release(slot);
    }
}

/// Panics with `message` in an operation given `held`, each value with
/// its type: lets go of them first, as the operation owns what it is
/// given and the code that called it no longer has it (decision 0160).
#[cold]
#[inline(never)]
pub(crate) fn panic_holding(message: &str, line: i32, held: &[(i64, Type)]) -> ! {
    crate::send::keep_lent();
    for (slot, t) in held {
        release_slot(*slot, *t);
    }
    crate::rt::panic_with(message, line)
}

/// A value of type `.1` a runtime operation took (owned): let go of when
/// it is dropped, so also when a panic unwinds out of the operation
/// before it is done with it (decision 0160). A panic of a wait that
/// would close a circle of `update`s (spec 6.2) comes after the value
/// was taken. `done` hands it on instead.
pub(crate) struct Owned(pub i64, pub Type);

impl Owned {
    /// The operation let go of the value, or gave it on, itself.
    pub(crate) fn done(self) {
        std::mem::forget(self);
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        release_slot(self.0, self.1);
    }
}

/// An object that only the caller holds, ready to change: `p` itself when
/// nobody else has it, otherwise a copy (copy-on-write).
pub fn unique(p: i64) -> i64 {
    let o = obj(p);
    if o.rc == 1 {
        // A view of a mapped file gets numbers of its own first.
        crate::mapped_lists::own(p);
        return p;
    }
    // A packed list's buffer copies as it is (decisions 0030 and 0045).
    if o.kind == LIST && crate::flat::packed(o.ty()) {
        let copy = new_list_raw(o.ty(), o.tag, slots(p).to_vec(), list_ref(p).len);
        keep_limit(p, copy);
        release(p);
        return copy;
    }
    let data = data(p).borrow().clone();
    // A list by columns is copied as rows, which `new_obj` lays out again.
    let copied = match crate::flat::columns(o.ty()) {
        true => crate::columns::rows(p),
        false => slots(p).to_vec(),
    };
    let held = match &data {
        Data::Map(t) => t.slots.to_vec(),
        Data::Context(c) => vec![c.1],
        Data::View(of, ..) => vec![*of],
        Data::Json(_, _, made) => vec![*made as u64],
        _ if crate::flat::is_text(o.ty()) => {
            crate::text_items::retain_all(&copied);
            Vec::new()
        }
        _ => copied.clone(),
    };
    for (i, slot) in held.iter().enumerate() {
        let t = match &data {
            Data::Context(..) | Data::View(..) => o.ty(),
            Data::Json(..) => slot_type(p, 0),
            _ => slot_type(p, i),
        };
        if t.is_ref() {
            retain(*slot as i64);
        }
    }
    let copy = new_obj(o.ty(), o.tag, copied, data);
    keep_limit(p, copy);
    release(p);
    copy
}

/// A copy keeps the limit of what it copies (spec 2.2), and a ring's
/// copy is a ring.
pub(crate) fn keep_limit(p: i64, copy: i64) {
    if let Some(n) = crate::heap::limit_of(p) {
        if obj(p).kind == LIST {
            crate::lists::room_for_limit(copy, n);
            crate::heap::set_ring(copy, crate::heap::is_ring(p));
        } else {
            crate::heap::set_limit(copy, n);
        }
    }
}
