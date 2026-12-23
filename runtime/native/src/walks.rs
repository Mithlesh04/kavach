// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Walks over a value in native code (`kavach_runtime_core::walks`): the
//! runtime call that started one panics here when the value was nested too
//! deeply for the stack. Freeing a value never panics: past the limit its
//! parts wait in a list instead.

pub use kavach_runtime_core::walks::past_limit;
use kavach_runtime_core::walks::{self, Stopped};
use std::cell::RefCell;
use std::sync::OnceLock;

/// How `check` panics, set by what may stop a walk (`stop`, `arm`): a
/// program that walks no value doesn't link the panic's code (decision
/// 0024).
static PANIC: OnceLock<fn(Stopped, i32) -> !> = OnceLock::new();

/// Whether a walk must go no deeper: then why is noted, for `check`.
#[inline]
pub fn too_deep() -> bool {
    let past = past_limit();
    if past {
        stop(Stopped::TooDeep);
    }
    past
}

/// Whether showing a value, `len` bytes of text so far, goes no further:
/// its text is past 1 GB (spec 5.6; then why is noted, for `check`), or
/// was already.
#[inline]
pub fn too_long(len: usize) -> bool {
    if len > walks::MAX_SHOWN_TEXT {
        arm();
    }
    walks::too_long(len)
}

/// Appends `text` to a value's text `out`, unless that would pass 1 GB:
/// then the walk stops, and `out` never takes more.
pub(crate) fn push_shown(out: &mut String, text: &str) {
    if !too_long(out.len() + text.len()) {
        out.push_str(text);
    }
}

/// After a value is shown as `out`: past 1 GB, what it made is let go of
/// at once, as only a panic follows.
pub(crate) fn end_shown(out: &mut String) {
    if too_long(out.len()) {
        *out = String::new();
    }
}

/// The walk under way stops; `check` panics with `why`.
#[cold]
pub(crate) fn stop(why: Stopped) {
    arm();
    walks::stop(why);
}

/// What follows may stop a walk in the runtime's core (`json::write`).
pub(crate) fn arm() {
    PANIC.get_or_init(|| panic_at);
}

/// After a walk: panics at `line` when it stopped. With 0 for `line`, at
/// the line of the program's call that runs now.
#[inline]
pub fn check(line: i32) {
    if let Some(why) = walks::take_stopped() {
        fail(why, line);
    }
}

/// A panic ends the walk under way, if any: it leaves no note.
pub(crate) fn forget() {
    let _ = walks::take_stopped();
}

#[cold]
fn fail(why: Stopped, line: i32) {
    if let Some(panic) = PANIC.get() {
        panic(why, line);
    }
}

fn panic_at(why: Stopped, line: i32) -> ! {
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
