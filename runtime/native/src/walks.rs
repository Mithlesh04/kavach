// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Walks over a value in native code (`kavach_runtime_core::walks`): the
//! runtime call that started one panics here when the value was nested too
//! deeply for the stack. Freeing a value never panics: past the limit its
//! parts wait in a list instead.

use kavach_runtime_core::walks::{Stopped, take_stopped};
pub use kavach_runtime_core::walks::{past_limit, too_deep};
use std::cell::RefCell;

/// After a walk: panics at `line` when it stopped. With 0 for `line`, at
/// the line of the program's call that runs now.
#[inline]
pub fn check(line: i32) {
    if let Some(why) = take_stopped() {
        stopped(why, line);
    }
}

#[cold]
fn stopped(why: Stopped, line: i32) -> ! {
    let line = match line {
        0 => crate::call_places::here(),
        n => n,
    };
    crate::rt::panic_with(why.message(), line)
}

thread_local! {
    /// The objects that wait to be freed, while `free_flat` runs.
    static WAITING: RefCell<Option<Vec<i64>>> = const { RefCell::new(None) };
}

/// Frees `p` with `free`, which would call itself for what `p` holds but
/// comes here instead, as the stack is past its limit.
#[cold]
pub(crate) fn free_flat(p: i64, free: fn(i64)) {
    let first = WAITING.with_borrow_mut(|w| match w {
        Some(waiting) => {
            waiting.push(p);
            false
        }
        None => {
            *w = Some(vec![p]);
            true
        }
    });
    if !first {
        return;
    }
    while let Some(p) = WAITING.with_borrow_mut(|w| w.as_mut().and_then(Vec::pop)) {
        free(p);
    }
    WAITING.set(None);
}
