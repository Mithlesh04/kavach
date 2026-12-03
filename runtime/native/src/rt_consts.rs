// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Module constants kept once per thread in native code (spec 1.13). A
//! constant whose value is data made at run time (a table built by a
//! call) is worked out at its first read on each thread and kept there,
//! so later reads share it instead of making it again. Reference counts
//! aren't shared between threads (decision 0048), so each thread keeps a
//! copy of its own: values never change, so every copy is the same value.
//!
//! Every kept value is also listed in `ALL`, so the end of the program
//! lets go of each thread's (a freeing hook, `rt_end`), for the leak
//! check. A task's own thread lets go of its copies when the task ends,
//! and a library call's thread when its outermost call returns
//! (`forget_thread`), so threads that come and go keep nothing.

use crate::heap::{release, retain};
use kavach_kir::RtOp;
use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

crate::rt_data::entry!(kv_rt_consts, |op, a, b, c, code, line| match op {
    RtOp::ConstHas => has(a) as i64,
    RtOp::ConstGet => get(a, by_ref(code)),
    RtOp::ConstKeep => keep(a, b, by_ref(code)),
    _ => {
        let _ = (c, line);
        0
    }
});

/// Whether values of the type with code `code` are held by reference.
fn by_ref(code: i64) -> bool {
    crate::rt::type_of(code).is_ref()
}

/// This thread's kept values, by constant number; the program run they
/// belong to; and the thread's own number in `ALL` (0 before it keeps
/// one).
struct Kept {
    run: u64,
    me: u64,
    values: Vec<Option<i64>>,
}

thread_local! {
    static KEPT: RefCell<Kept> = const {
        RefCell::new(Kept {
            run: 0,
            me: 0,
            values: Vec::new(),
        })
    };
}

/// The program run kept values belong to. The end of a run lets go of
/// every thread's and moves on to the next: a thread's copies from an
/// earlier run in the same process (the JIT's) are gone.
static RUN: AtomicU64 = AtomicU64::new(1);

/// The next thread's number.
static THREADS: AtomicU64 = AtomicU64::new(1);

/// Every kept value, on every thread: its thread's number, the value,
/// and whether it is held by reference.
static ALL: Mutex<Vec<(u64, i64, bool)>> = Mutex::new(Vec::new());

/// Whether the end of the run lets go of the kept values: set by the
/// first value kept, so a program that keeps none never reaches here.
static HOOKED: AtomicBool = AtomicBool::new(false);

/// `f` with this thread's kept values, emptied first when they are an
/// earlier run's, let go of at its end.
fn with_kept<T>(f: impl FnOnce(&mut Kept) -> T) -> T {
    KEPT.with_borrow_mut(|k| {
        let run = RUN.load(Ordering::Acquire);
        if k.run != run {
            k.values.clear();
            k.run = run;
        }
        f(k)
    })
}

/// `ConstHas`: whether this thread keeps constant `i`'s value.
fn has(i: i64) -> bool {
    with_kept(|k| k.values.get(i as usize).is_some_and(Option::is_some))
}

/// `ConstGet`: constant `i`'s kept value, owned.
fn get(i: i64, by_ref: bool) -> i64 {
    let value = with_kept(|k| k.values.get(i as usize).copied().flatten());
    let value = value.unwrap_or(0);
    if by_ref {
        retain(value);
    }
    value
}

/// `ConstKeep`: keeps `value` (owned) as constant `i`'s on this thread,
/// and gives it back, owned.
fn keep(i: i64, value: i64, by_ref: bool) -> i64 {
    let me = with_kept(|k| {
        let i = i as usize;
        if k.values.len() <= i {
            k.values.resize(i + 1, None);
        }
        k.values[i] = Some(value);
        if k.me == 0 {
            k.me = THREADS.fetch_add(1, Ordering::Relaxed);
        }
        k.me
    });
    if !HOOKED.swap(true, Ordering::AcqRel) {
        crate::rt_end::free_at_end(forget_all);
    }
    all().push((me, value, by_ref));
    if by_ref {
        retain(value);
    }
    value
}

fn all() -> std::sync::MutexGuard<'static, Vec<(u64, i64, bool)>> {
    ALL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Lets go of this thread's kept values: its task ended, or its
/// library call returned. Called while the thread may still change
/// objects: in a task, before it gives up its turn.
pub(crate) fn forget_thread() {
    if !HOOKED.load(Ordering::Acquire) {
        return;
    }
    let me = with_kept(|k| {
        k.values.clear();
        k.me
    });
    if me == 0 {
        return;
    }
    let mut mine = Vec::new();
    all().retain(|&(owner, value, by_ref)| {
        if owner == me && by_ref {
            mine.push(value);
        }
        owner != me
    });
    for value in mine {
        release(value);
    }
}

/// Lets go of every thread's kept values when `main` returns, for the
/// leak check: a freeing hook (`rt_end`), which runs only after `main`
/// waited for every task, so no other thread runs the program's code.
fn forget_all() {
    HOOKED.store(false, Ordering::Release);
    RUN.fetch_add(1, Ordering::AcqRel);
    let kept = std::mem::take(&mut *all());
    for (_, value, by_ref) in kept {
        if by_ref {
            release(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::heap::{alloc_fixed, obj, release, retain};
    use kavach_kir::Type;

    /// A kept value is shared by later reads on its thread; another
    /// thread keeps its own and lets go of it as it ends; the end of the
    /// run lets go of the rest. One test, as the kept values are the
    /// process's own.
    #[test]
    fn a_value_is_kept_once_per_thread_until_its_end() {
        crate::send::tests::set_shapes();
        // The test types' `Pair`, a record of two words.
        let pair = Type::Ref(6);
        let value = alloc_fixed(pair, 0, 2);
        // Not left to `rt_end`'s hooks, which other tests run: let go of
        // below.
        super::HOOKED.store(true, std::sync::atomic::Ordering::Release);
        assert!(!super::has(0));
        assert_eq!(super::keep(0, value, true), value);
        assert!(super::has(0));
        assert_eq!(super::get(0, true), value);
        // The two reads' references, and the one kept.
        assert_eq!(obj(value).rc, 3);
        release(value);
        release(value);
        std::thread::spawn(move || {
            assert!(!super::has(0), "another thread keeps its own");
            let theirs = alloc_fixed(pair, 0, 2);
            super::keep(0, theirs, true);
            release(theirs);
            retain(theirs);
            super::forget_thread();
            assert!(!super::has(0));
            assert_eq!(obj(theirs).rc, 1, "let go of as the thread ends");
            release(theirs);
        })
        .join()
        .expect("the thread ends");
        assert!(super::has(0), "this thread's is still kept");
        retain(value);
        super::forget_all();
        assert_eq!(obj(value).rc, 1, "let go of at the end");
        assert!(!super::has(0), "a new run keeps nothing yet");
        release(value);
    }
}
