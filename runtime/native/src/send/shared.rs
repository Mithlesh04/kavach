// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Shared` values (spec 6.2): the cell and its lock (decision 0052),
//! making one, `get`, `set` and printing its value, the leak check's
//! list of cells, and `Weak`s around a cell.

use super::{copy, crossed};
use crate::heap::{Data, alloc, data, release_slot};
use crate::shapes::shape;
use kavach_kir::{Shape, Type};
use std::cell::Cell;
use std::sync::Arc;

/// What a `Shared` value holds (spec 6.2), and its lock: with tasks on
/// all cores, `get`, `set` and `update` take it (decision 0052). It is
/// held for a few instructions, never across a wait, so a task that
/// finds it taken spins.
///
/// Each cell has cache lines of its own (128 bytes, as the processor
/// fetches lines in pairs): cells made one after another, one for each
/// task on another core, would otherwise share a line, and every `update`
/// on one core would take that line from the others (false sharing).
#[repr(align(128))]
pub struct SharedCell {
    pub(super) value: Cell<u64>,
    /// The value's type.
    pub(super) item: Type,
    /// The value's count is with the `update` running (`lend_shared`).
    pub(super) lent: Cell<bool>,
    /// The task holding the lock, plus one; 0 when it is free.
    pub(super) owner: std::sync::atomic::AtomicUsize,
    /// How many times its owner took it: `get` inside `update` takes it
    /// again.
    pub(super) depth: Cell<u32>,
}

impl SharedCell {
    /// Takes the lock for the running task; `line` is where a wait that
    /// would never end panics (`crossed.rs`).
    pub(super) fn lock(self: &Arc<Self>, line: i32) {
        use std::sync::atomic::Ordering;
        let me = crate::rt_tasks::me() + 1;
        if self.owner.load(Ordering::Acquire) == me {
            self.depth.set(self.depth.get() + 1);
            return;
        }
        if (self.owner)
            .compare_exchange(0, me, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            crossed::wait_for(self, me, line);
        }
        self.depth.set(1);
        kavach_runtime_core::tasks::hold(true);
    }

    /// Takes the lock to print the value: a wait that would close a
    /// circle of `update`s panics at the `print`'s line, through code an
    /// `update` links, so a program that only prints doesn't carry a
    /// panic's code into every executable (decision 0024).
    fn lock_to_read(self: &Arc<Self>) {
        use std::sync::atomic::Ordering;
        let me = crate::rt_tasks::me() + 1;
        if self.owner.load(Ordering::Acquire) == me {
            self.depth.set(self.depth.get() + 1);
            return;
        }
        crossed::wait_to_show(self, me);
        self.depth.set(1);
        kavach_runtime_core::tasks::hold(true);
    }

    /// Lets go once, and gives how many times its owner still holds it,
    /// worked out before the lock is free: from then on another core may
    /// take it and write `depth`, so the caller never reads it again.
    pub(super) fn unlock(&self) -> u32 {
        let depth = self.depth.get() - 1;
        self.depth.set(depth);
        if depth == 0 {
            kavach_runtime_core::tasks::hold(false);
            self.owner.store(0, std::sync::atomic::Ordering::Release);
        }
        depth
    }

    /// Whether the running task holds the lock.
    pub(super) fn mine(&self) -> bool {
        let me = crate::rt_tasks::me() + 1;
        self.owner.load(std::sync::atomic::Ordering::Acquire) == me
    }
}

/// A value going in or out of a `Shared`: with several workers, a copy
/// that shares no object with the task that gave it (as for channels).
fn crossing(v: u64, ty: Type) -> u64 {
    if !kavach_runtime_core::tasks::many_workers() || !ty.is_ref() || v == 0 {
        return v;
    }
    copy(v, ty)
}

// SAFETY: a `Shared` cell's `value` and `depth` are read and written
// only by the task holding its lock: `owner` is taken with an Acquire
// compare-exchange and given back with a Release store, so what one
// owner wrote is seen by the next, on any core. `unlock` reads `depth`
// before that store and never after (unsafe audit (a) 2). `owner`
// itself, and the `Arc`'s count, are atomic.
#[allow(unsafe_code)]
unsafe impl Send for SharedCell {}
#[allow(unsafe_code)]
unsafe impl Sync for SharedCell {}

/// `Shared(v)` (`v` owned) of type `ty`. With tasks on several cores the
/// cell holds a copy of `v`: other cores reach the value under the lock,
/// while the task that made it may still hold `v`'s objects in its own
/// variables, outside the lock.
pub fn new_shared(v: u64, ty: Type, line: i32) -> i64 {
    new_shared_on(kavach_runtime_core::tasks::many_workers(), v, ty, line)
}

/// `new_shared`, with tasks on several cores (`many`) or not.
pub(super) fn new_shared_on(many: bool, v: u64, ty: Type, line: i32) -> i64 {
    let inner = match shape(ty) {
        Shape::Shared(t) => *t,
        _ => Type::Unit,
    };
    let given = if many && inner.is_ref() && v != 0 {
        let given = copy(v, inner);
        release_slot(v as i64, inner);
        given
    } else {
        v
    };
    new_shared_cell(given, inner, ty, line)
}

/// A `Shared` object of type `ty` around a new cell holding `v` (owned),
/// of type `item`.
fn new_shared_cell(v: u64, item: Type, ty: Type, line: i32) -> i64 {
    let cell = Arc::new(SharedCell {
        value: Cell::new(v),
        item,
        lent: Cell::new(false),
        owner: std::sync::atomic::AtomicUsize::new(0),
        depth: Cell::new(0),
    });
    if crate::rt::kv_free_at_exit.load(std::sync::atomic::Ordering::Relaxed) != 0 {
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        made.push((Arc::downgrade(&cell), line));
    }
    alloc(ty, Data::Shared(cell))
}

/// With the leak check on (`KAVACH_CHECK_LEAKS`), every `Shared` cell
/// made and the line that made it, so one never freed is reported with
/// its place (spec 6.2).
static MADE: std::sync::Mutex<Vec<(std::sync::Weak<SharedCell>, i32)>> =
    std::sync::Mutex::new(Vec::new());

/// The lines of the `Shared` values still alive, with how many each: at
/// the end of a program whose objects were all freed (`kv_free_at_exit`),
/// only a cycle keeps one alive.
pub fn leaked_shared() -> Vec<(i32, usize)> {
    let made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    // In the order they were made; a leak is rare, so a scan is enough.
    let mut counted: Vec<(i32, usize)> = Vec::new();
    for (_, line) in made.iter().filter(|(cell, _)| cell.strong_count() > 0) {
        match counted.iter_mut().find(|(l, _)| l == line) {
            Some((_, n)) => *n += 1,
            None => counted.push((*line, 1)),
        }
    }
    counted
}

/// Runs `f` on the cell of `Shared` object `p` (borrowed), under its lock.
fn with_cell<R>(p: i64, line: i32, f: impl FnOnce(&SharedCell) -> R) -> Option<R> {
    match &*data(p).borrow() {
        Data::Shared(c) => {
            c.lock(line);
            let r = f(c);
            c.unlock();
            Some(r)
        }
        _ => None,
    }
}

/// The value in `Shared` object `p` (borrowed), of type `ty`, as a value
/// of its own (owned): a copy when tasks run on several cores.
pub fn shared_value(p: i64, ty: Type, line: i32) -> u64 {
    with_cell(p, line, |c| {
        let v = c.value.get();
        if kavach_runtime_core::tasks::many_workers() {
            return crossing(v, ty);
        }
        if ty.is_ref() && v != 0 {
            crate::heap::retain(v as i64);
        }
        v
    })
    .unwrap_or(0)
}

/// The value in `Shared` object `p`, lent to the `update` that holds its
/// lock and whose function ends with one change (spec 6.2): the cell's
/// own count goes with it, so the change is made in place, when nothing
/// else holds the value. The cell keeps pointing at it until
/// `set_shared`, for a `get` before the change. A panic leaves the value
/// as it was, and gives the cell a count again (`keep_lent`). With tasks
/// on several cores too: only this task reaches the value while it holds
/// the lock, and `set_shared` puts a copy back when something outside the
/// cell holds a part of it by then.
pub fn lend_shared(p: i64, ty: Type, line: i32) -> u64 {
    if !ty.is_ref() {
        return shared_value(p, ty, line);
    }
    with_cell(p, line, |c| {
        c.lent.set(true);
        c.value.get()
    })
    .unwrap_or(0)
}

/// `s.get().a.b` (`RtOp::SharedField`): the field at `path` of the value
/// in `Shared` object `p` (borrowed), as a value of its own (owned). The
/// path gives each field's number plus one, 16 bits each, the first in
/// the lowest. The records on the way are read under the lock, with no
/// count changed; only the field is copied, as `shared_value` copies the
/// whole value, so no object in the cell reaches another task.
pub fn shared_field(p: i64, path: u64, line: i32) -> u64 {
    with_cell(p, line, |c| {
        let (mut slot, mut ty, mut rest) = (c.value.get() as i64, Type::Unit, path);
        while rest != 0 {
            let at = (rest & 0xFFFF) as usize - 1;
            (slot, ty) = crate::shapes::slot_at(crate::shapes::innermost(slot), at);
            rest >>= 16;
        }
        let v = slot as u64;
        if kavach_runtime_core::tasks::many_workers() {
            return crossing(v, ty);
        }
        if ty.is_ref() && v != 0 {
            crate::heap::retain(v as i64);
        }
        v
    })
    .unwrap_or(0)
}

/// Puts `v` (owned), of type `ty`, in `Shared` object `p`; gives the old
/// value (owned). With several workers, a `v` nothing else holds goes in
/// as it is (`send::sole`, as for one-sender channels): no object of it
/// stays with this task, so only the cell reaches them, under its lock.
pub fn set_shared(p: i64, v: u64, ty: Type, line: i32) -> u64 {
    let many = kavach_runtime_core::tasks::many_workers();
    let given = if many && !super::sole(v, ty) {
        crossing(v, ty)
    } else {
        v
    };
    if given != v {
        release_slot(v as i64, ty);
    }
    with_cell(p, line, |c| {
        let old = c.value.replace(given);
        // A lent value's count went to the `update`'s function.
        if c.lent.replace(false) { 0 } else { old }
    })
    .unwrap_or(given)
}

/// Runs `f` on the value in `Shared` object `p`, borrowed, under its lock:
/// for printing it, with no copy.
pub fn with_shared_value<R>(p: i64, f: impl FnOnce(u64) -> R) -> Option<R> {
    match &*data(p).borrow() {
        Data::Shared(c) => {
            c.lock_to_read();
            let r = f(c.value.get());
            c.unlock();
            Some(r)
        }
        _ => None,
    }
}

// `s.weak()` and `w.shared()`, apart from `kv_rt`, so a program without a
// `Weak` doesn't link them (decision 0024).
crate::rt_data::entry!(kv_rt_weak, |op, a, _b, _c, code, _line| {
    weak_op(op == kavach_kir::RtOp::WeakMake, a, code)
});

/// `s.weak()` (`make`): a `Weak` around `Shared` object `a`'s cell; or
/// `w.shared()`: the `Shared` that `Weak` object `a` points to, or `none`
/// once it was freed (spec 6.2). `code` is the result's type; `a` is
/// released.
fn weak_op(make: bool, a: i64, code: i64) -> i64 {
    let ty = crate::rt::type_of(code);
    let made = match &*data(a).borrow() {
        Data::Shared(c) if make => Some((ty, Data::Weak(Arc::downgrade(c)))),
        Data::Weak(w) if !make => w.upgrade().map(|c| {
            // `Shared<T>?`: the optional of an object is the object or 0.
            let shared = match shape(ty) {
                Shape::Optional(t) => *t,
                _ => ty,
            };
            (shared, Data::Shared(c))
        }),
        _ => None,
    };
    crate::heap::release(a);
    made.map_or(0, |(t, d)| alloc(t, d))
}

/// Whether object `p`, of a `Shared` type, is a `Weak`.
pub fn is_weak(p: i64) -> bool {
    matches!(&*data(p).borrow(), Data::Weak(_))
}

/// Runs `f` on the value `Weak` object `p` points to, while it lives.
pub fn with_weak_value<R>(p: i64, f: impl FnOnce(u64) -> R) -> Option<R> {
    let cell = match &*data(p).borrow() {
        Data::Weak(w) => w.upgrade(),
        _ => None,
    }?;
    cell.lock_to_read();
    let r = f(cell.value.get());
    cell.unlock();
    Some(r)
}
