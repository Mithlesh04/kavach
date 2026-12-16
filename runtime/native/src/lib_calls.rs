// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls into a library made by `kavach build --lib` (decision 0026),
//! from any thread, several at once (decision 0035).
//!
//! A library built through LLVM has a pool and a stack limit per thread,
//! so its calls compute at the same time: a call takes the library lock
//! only at its first effect another call could see (`turn`, from
//! `rt_tasks::turn`), and keeps it until it returns. A library built with
//! Cranelift takes objects from the one global pool, so each call takes
//! the lock as it enters.
//!
//! The lock is held per thread: a C callback that calls back into the
//! library from the same call goes on instead of waiting.

use crate::rt;
use std::cell::{Cell, RefCell};
use std::sync::{Condvar, Mutex};

/// The stack a library function may use below where it was called: the
/// calling thread's stack size is unknown (often 1 MB), so a deep
/// recursion panics well before it could run out (decision 0026).
const LIB_STACK: usize = 256 * 1024;

/// Whether some thread holds the library lock.
static BUSY: Mutex<bool> = Mutex::new(false);
static FREE: Condvar = Condvar::new();

thread_local! {
    /// Library calls running on this thread: more than one when a C
    /// callback called back in.
    static CALLS: Cell<u32> = const { Cell::new(0) };
    /// Whether this thread holds the library lock.
    static HELD: Cell<bool> = const { Cell::new(false) };
    /// The stack limit each running call found when it began, innermost
    /// last: a call that a C callback made inside another puts the outer
    /// call's limit back as it leaves, so the outer call's deep recursion
    /// still panics instead of reaching the guard page.
    static OUTER: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    /// The depth of calls (`CALLS`) whose exported function catches a
    /// panic (`kv_lib_guard`), or 0: a panic unwinds only when the
    /// innermost call does, never through a C caller's frames.
    static GUARD: Cell<u32> = const { Cell::new(0) };
}

/// Whether a panic here unwinds to the innermost library call's
/// exported function, which gives it to C as an error (decision 0221).
pub(crate) fn guarded() -> bool {
    let guard = GUARD.get();
    guard != 0 && guard == CALLS.get()
}

/// Runs the body of an exported function that can fail, catching a panic in it: 1 when it panicked, its text then kept
/// for `<package>_last_error` (spec 10.10, decision 0221); 0 when it
/// returned.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_guard(body: extern "C-unwind" fn(*mut u8), env: *mut u8) -> i32 {
    let outer = GUARD.replace(CALLS.get());
    let here = 0u8;
    let began = crate::call_places::start_at(&here, false);
    let ran = std::panic::catch_unwind(|| body(env));
    crate::call_places::swap_start(began);
    GUARD.set(outer);
    match ran {
        Ok(()) => 0,
        Err(payload) => {
            let why = crate::rt_task_errors::lib_call_panicked(payload);
            crate::rt_ptr::set_last_error(why);
            1
        }
    }
}

fn lock() {
    let mut busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    while *busy {
        busy = FREE.wait(busy).unwrap_or_else(|e| e.into_inner());
    }
    *busy = true;
    HELD.set(true);
}

fn unlock() {
    *BUSY.lock().unwrap_or_else(|e| e.into_inner()) = false;
    HELD.set(false);
    FREE.notify_one();
}

/// Whether this thread is inside a call of the library's functions, so
/// may run Kavach code (`rt_c_threads.rs`).
pub(crate) fn inside() -> bool {
    CALLS.get() > 0
}

/// Before an effect other calls could see: a library call that runs
/// without the lock waits for it.
pub(crate) fn turn() {
    if CALLS.get() > 0 && !HELD.get() {
        lock();
    }
}

/// Sets up the runtime on the first call: the library's path and shape
/// table, as `kv_main` does for a program.
///
/// # Safety
/// As for `kv_lib_enter`.
unsafe fn begin(path: *const u8, path_len: usize, shapes: *const u8, shapes_len: usize) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        // SAFETY: the caller's promise.
        let (path, shapes) = unsafe { (rt::text(path, path_len), rt::text(shapes, shapes_len)) };
        let path = path.to_string();
        let shapes =
            kavach_kir::decode_shapes(shapes).expect("the compiler wrote a valid shape table");
        crate::start(&path, shapes);
    });
    enter_stack();
}

/// Counts a call on this thread and gives it `LIB_STACK` bytes below
/// here, keeping the limit it found.
fn enter_stack() {
    CALLS.set(CALLS.get() + 1);
    OUTER.with_borrow_mut(|o| o.push(crate::rt_tasks::LIMIT.get()));
    rt::set_stack_use(LIB_STACK);
}

/// Ends a call on this thread and puts back the limit it found. Gives
/// the calls still running on this thread.
fn leave_stack() -> u32 {
    let calls = CALLS.get().saturating_sub(1);
    CALLS.set(calls);
    if let Some(limit) = OUTER.with_borrow_mut(Vec::pop) {
        crate::rt_tasks::LIMIT.set(limit);
        rt::restore_stack_limit(limit, !rt::parallel());
    }
    calls
}

/// Before an exported function of a library built with Cranelift runs:
/// sets up the runtime and the thread's stack limit, and takes the lock.
///
/// # Safety
/// `path` and `shapes` point to `path_len` and `shapes_len` bytes of
/// UTF-8 that live as long as the program: the library's own constants.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_lib_enter(
    path: *const u8,
    path_len: usize,
    shapes: *const u8,
    shapes_len: usize,
) {
    if !HELD.get() {
        lock();
    }
    // SAFETY: the caller's promise above.
    unsafe { begin(path, path_len, shapes, shapes_len) };
}

/// Before an exported function of a library built through LLVM runs:
/// as `kv_lib_enter`, with the module's per-thread stack limit
/// (`rt::set_limit_slot`), and the lock left for the call's first effect.
///
/// # Safety
/// As for `kv_lib_enter`; `limit_slot` gives the address of the calling
/// thread's stack limit.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_lib_enter_ahead(
    path: *const u8,
    path_len: usize,
    shapes: *const u8,
    shapes_len: usize,
    limit_slot: extern "C-unwind" fn() -> *mut usize,
) {
    static SLOT: std::sync::Once = std::sync::Once::new();
    SLOT.call_once(|| rt::set_limit_slot(limit_slot));
    // SAFETY: the caller's promise above.
    unsafe { begin(path, path_len, shapes, shapes_len) };
}

/// After an exported function of a library returns: when it holds the
/// lock, what it printed is written out, and the thread's outermost call
/// gives the lock back.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_leave() {
    let calls = leave_stack();
    // The thread's outermost call lets go of the constants it kept (spec
    // 1.13): a C program's threads come and go.
    if calls == 0 {
        crate::rt_consts::forget_thread();
    }
    crate::live::flush_live();
    if HELD.get() {
        rt::flush();
        if calls == 0 {
            unlock();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[inline(never)]
    fn inner_call() -> usize {
        let pad = std::hint::black_box([0u8; 4096]);
        enter_stack();
        let inner = crate::rt_tasks::LIMIT.get();
        assert_eq!(leave_stack(), 1);
        inner + pad[0] as usize
    }

    #[test]
    fn a_call_from_a_callback_puts_the_outer_limit_back() {
        enter_stack();
        let outer = crate::rt_tasks::LIMIT.get();
        let inner = inner_call();
        assert!(inner < outer, "the inner call starts deeper");
        assert_eq!(crate::rt_tasks::LIMIT.get(), outer);
        assert_eq!(leave_stack(), 0);
    }
}
