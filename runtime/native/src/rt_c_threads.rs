// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Callbacks on C's own threads (spec 10.7): Kavach code runs only on
//! the threads that run the program, which mark themselves here. The
//! function C calls for a callback checks the mark first, and ends the
//! program on a thread C started itself, before any Kavach code runs
//! there.

use std::cell::Cell;

thread_local! {
    /// Whether this thread runs Kavach code: the program's, a task's, a
    /// worker's, a loop helper's or the one that runs the end hooks.
    static OURS: Cell<bool> = const { Cell::new(false) };
}

/// Marks this thread as one that runs Kavach code.
pub(crate) fn mark_ours() {
    OURS.set(true);
}

/// Whether this thread may run Kavach code: marked, or inside a call of
/// a library's functions (`lib_calls.rs`).
fn ours() -> bool {
    OURS.get() || crate::lib_calls::inside()
}

/// The start of the function C calls for callback `name`, passed to C at
/// `line`: ends the program when C calls it from a thread of its own.
/// Nothing of Kavach's runs on that thread: no end hook, no task's
/// panic, only the message and the exit.
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live as long as the
/// program: a text constant the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_callback_thread(ptr: *const u8, len: usize, line: i32) {
    if ours() {
        return;
    }
    // SAFETY: the caller's promise above.
    let name = unsafe { crate::rt::text(ptr, len) };
    let (path, line) = crate::rt::location(line);
    eprintln!("panic: {}\n  at {path}:{line}", message(name));
    crate::rt_end::end_now(101)
}

/// What the panic says for callback `name`.
fn message(name: &str) -> String {
    format!(
        "C called the callback `{name}` from a thread of its own, where Kavach code can't run \
         (spec 10.7): have C put the event in a queue it keeps, and take it out on Kavach's thread"
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_marked_threads_are_ours() {
        let other = std::thread::spawn(|| {
            let before = super::ours();
            super::mark_ours();
            (before, super::ours())
        });
        assert_eq!(other.join().unwrap(), (false, true));
        let fresh = std::thread::spawn(super::ours).join().unwrap();
        assert!(!fresh, "a new thread starts unmarked");
    }

    #[test]
    fn the_message_names_the_callback() {
        let m = super::message("on_contact");
        assert!(m.contains("`on_contact`"), "{m}");
        assert!(m.contains("queue"), "{m}");
    }
}
