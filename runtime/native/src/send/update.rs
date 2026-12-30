// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `update`'s hold on a `Shared` value's lock while its function runs
//! (decision 0052), and letting go of it after a panic (decision 0065).

use super::{SharedCell, crossed};
use crate::heap::{Data, data};
use std::sync::Arc;

thread_local! {
    /// The values whose `update` this thread's task is running: a panic
    /// in the function unwinds past the end of the `update` (decision
    /// 0065), so the task's start lets go of them (`let_go_after_panic`).
    /// A cell joins at its first take and leaves when its lock is free, so
    /// the list never holds more than the `update`s running inside each
    /// other.
    pub(super) static UPDATING: std::cell::RefCell<Vec<Arc<SharedCell>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// `update` takes (`true`) or lets go of `Shared` object `p`'s lock: it
/// holds it while its function runs (decision 0052).
pub fn shared_lock(p: i64, taken: bool, line: i32) {
    if let Data::Shared(c) = &*data(p).borrow() {
        if taken {
            take_for_update(c, line);
        } else {
            let_go_for_update(c);
        }
    }
}

/// `update` takes `c`'s lock; at the first take, `c` joins this thread's
/// list. `depth` is read under the lock, where only its owner writes it.
/// An `update` of `c` inside its own `update` panics (spec 6.2): its
/// change would be lost when the outer one stores its value. Another
/// task's `update` of `c` waits for the lock instead.
pub(super) fn take_for_update(c: &Arc<SharedCell>, line: i32) {
    if c.mine() && UPDATING.with(|u| u.borrow().iter().any(|x| Arc::ptr_eq(x, c))) {
        crate::rt::panic_with("`update` was called inside its own `update`", line);
    }
    crossed::arm();
    c.lock(line);
    if c.depth.get() == 1 {
        UPDATING.with(|u| u.borrow_mut().push(Arc::clone(c)));
    }
}

/// `update` lets go of `c`'s lock; once it is free, `c` leaves this
/// thread's list. The depth comes from `unlock`: read again after it, it
/// could be another core's, which took the lock meanwhile.
pub(super) fn let_go_for_update(c: &Arc<SharedCell>) {
    if c.unlock() == 0 {
        UPDATING.with(|u| u.borrow_mut().retain(|x| !Arc::ptr_eq(x, c)));
    }
}

/// A panic starts: each value this task's `update`s were lent
/// (`lend_shared`) gets a count of the cell's own again, before the
/// unwinding frames let go of theirs (decision 0160).
#[cold]
pub(crate) fn keep_lent() {
    UPDATING.with(|u| {
        for c in u.borrow().iter().filter(|c| c.mine()) {
            if c.lent.replace(false) && c.value.get() != 0 {
                crate::heap::retain(c.value.get() as i64);
            }
        }
    });
}

/// A panic unwound out of `update`s, whose functions never stored their
/// results: their values let go, as they were (spec 9.1). Only the locks
/// this task still holds: one it let go of may be another task's by now.
/// Unwinding may have let go of the last `Shared` around a cell, which
/// left its value here, as this list still held the cell.
pub(crate) fn let_go_after_panic() {
    for c in UPDATING.with(|u| std::mem::take(&mut *u.borrow_mut())) {
        if c.mine() {
            c.depth.set(1);
            c.unlock();
        }
        if let Some(last) = Arc::into_inner(c) {
            crate::rc::release_slot(last.value.get() as i64, last.item);
        }
    }
}
