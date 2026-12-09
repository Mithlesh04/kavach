// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Native tasks that are coroutines as Tracy fibers, one row per task
//! (decision 0175). `rt_coroutines.rs` calls `enter` just before a
//! coroutine resumes and `leave` just after it suspends or ends, on the
//! thread that resumes it. The two calls into Tracy here are this crate's
//! only `unsafe` code (AGENTS.md section 8).

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::sync::{Mutex, OnceLock};
use tracy_client::Client;

thread_local! {
    /// The task this thread runs as a fiber now, if any.
    static FIBER: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The task this thread runs as a fiber now: `None` outside coroutines.
pub(crate) fn current() -> Option<usize> {
    FIBER.get()
}

/// Task `task`'s fiber name, `task 7`: made once and never freed, as
/// Tracy keeps only the pointer, names the fiber by it, and may read the
/// text after the task has ended. A task always gets the same pointer,
/// and two tasks never share one.
fn name(task: usize) -> &'static CStr {
    static NAMES: OnceLock<Mutex<HashMap<usize, &'static CStr>>> = OnceLock::new();
    let mut names = NAMES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    names.entry(task).or_insert_with(|| {
        // A number's digits hold no zero byte.
        let text = CString::new(format!("task {task}")).unwrap_or_default();
        Box::leak(text.into_boxed_c_str())
    })
}

/// Task `task` begins running on this thread: its spans go on its row.
pub(crate) fn enter(task: usize) {
    if Client::running().is_none() {
        return;
    }
    let fiber = name(task);
    FIBER.set(Some(task));
    // SAFETY: Tracy's client is running (checked above; `manual-lifetime`
    // makes a call before `start` undefined). `name` is a null-terminated
    // string that lives for the rest of the program, as Tracy reads it
    // later. `rt_coroutines::resume` calls `leave` on this thread right
    // after the coroutine returns to it, and a coroutine never resumes
    // another, so fibers never nest and each enter has its leave.
    #[allow(unsafe_code)]
    unsafe {
        tracy_client::sys::___tracy_fiber_enter(fiber.as_ptr());
    }
}

/// The task `enter` named stopped running on this thread.
pub(crate) fn leave() {
    // No fiber entered (the client wasn't running then): nothing to leave.
    if FIBER.take().is_none() {
        return;
    }
    // SAFETY: `enter` ran on this thread with Tracy's client running, which
    // stays running for the rest of the program, and entered the fiber
    // this leaves; no other fiber call ran on this thread between them.
    #[allow(unsafe_code)]
    unsafe {
        tracy_client::sys::___tracy_fiber_leave();
    }
}

#[cfg(test)]
mod tests {
    /// A task keeps one name for good, and no two tasks share one, as
    /// Tracy tells fibers apart by the name's address.
    #[test]
    fn each_task_has_one_name_of_its_own() {
        let (a, b) = (super::name(7), super::name(8));
        assert_eq!(a.to_str(), Ok("task 7"));
        assert!(std::ptr::eq(a, super::name(7)));
        assert!(!std::ptr::eq(a, b));
    }

    /// With no client running, `enter` and `leave` do nothing.
    #[test]
    fn without_tracy_no_fiber_is_entered() {
        super::enter(3);
        assert_eq!(super::current(), None);
        super::leave();
    }
}
