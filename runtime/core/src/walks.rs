// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Walks over a value, part by part: printing, comparing, hashing,
//! copying it and writing it as JSON. A program can build a value millions
//! of levels deep, and a walk calls itself for each level, so it asks
//! `too_deep` at each record: past this thread's limit it goes no deeper.
//! It notes why and ends with a result nobody reads: what started the walk
//! asks `take_stopped` and panics (spec 3.8, 5.6), with no deep stack left
//! to unwind. Letting go of a value never panics: it asks `past_limit` and
//! then goes on without calling itself.

use std::cell::Cell;

/// The most bytes of JSON text made in one go (spec 5.6).
pub const MAX_JSON_TEXT: usize = crate::text_methods::MAX_REPEAT;

/// The most bytes of text a value is shown as, by `print` or a template
/// (spec 5.6).
pub const MAX_SHOWN_TEXT: usize = crate::text_methods::MAX_REPEAT;

/// Why a walk stopped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stopped {
    /// The value is nested too deeply for this thread's stack.
    TooDeep,
    /// The value's JSON text is past `MAX_JSON_TEXT`.
    LongJson,
    /// The text the value is shown as is past `MAX_SHOWN_TEXT`.
    LongText,
}

impl Stopped {
    /// What the program panics with.
    pub fn message(self) -> &'static str {
        match self {
            Stopped::TooDeep => "stack overflow: calls are nested too deeply (spec 3.8)",
            Stopped::LongJson => {
                "out of memory: JSON text of more than 1 GB: write the value in parts, \
                 one at a time (spec 2.12)"
            }
            Stopped::LongText => {
                "out of memory: a value shown as text of more than 1 GB: print it in \
                 parts, one at a time (spec 5.6)"
            }
        }
    }
}

thread_local! {
    /// The lowest stack address a walk may reach on this thread; 0 when
    /// the thread has no limit.
    pub static LIMIT: Cell<usize> = const { Cell::new(0) };
    static STOPPED: Cell<Option<Stopped>> = const { Cell::new(None) };
}

/// Whether this thread's stack is past its limit.
#[inline]
pub fn past_limit() -> bool {
    let here = 0u8;
    (std::ptr::addr_of!(here) as usize) < LIMIT.get()
}

/// Whether a walk must go no deeper: then why is noted.
#[inline]
pub fn too_deep() -> bool {
    let past = past_limit();
    if past {
        stop(Stopped::TooDeep);
    }
    past
}

/// Whether showing a value, `len` bytes of text so far, goes no further:
/// its text is past `MAX_SHOWN_TEXT` (then why is noted), or was already.
#[inline]
pub fn too_long(len: usize) -> bool {
    let past = len > MAX_SHOWN_TEXT;
    if past {
        stop(Stopped::LongText);
    }
    past || STOPPED.get() == Some(Stopped::LongText)
}

/// Appends `text` to a value's text `out`, unless that would pass
/// `MAX_SHOWN_TEXT`: then the walk stops, and `out` never takes more.
#[inline]
pub fn push_shown(out: &mut String, text: &str) {
    if !too_long(out.len() + text.len()) {
        out.push_str(text);
    }
}

/// After a value is shown as `out`: past `MAX_SHOWN_TEXT`, what it made
/// is let go of at once, as only a panic follows.
#[inline]
pub fn end_shown(out: &mut String) {
    if too_long(out.len()) {
        *out = String::new();
    }
}

/// The walk under way stops: the first reason is kept.
#[cold]
pub fn stop(why: Stopped) {
    if STOPPED.get().is_none() {
        STOPPED.set(Some(why));
    }
}

/// Whether the walk under way stopped.
#[inline]
pub fn stopped() -> bool {
    STOPPED.get().is_some()
}

/// Why the walk that just ended stopped, if it did, for its panic.
#[inline]
pub fn take_stopped() -> Option<Stopped> {
    let why = STOPPED.get();
    if why.is_some() {
        STOPPED.set(None);
    }
    why
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_past_the_limit_is_noted_once() {
        assert!(!too_deep());
        LIMIT.set(usize::MAX);
        assert!(past_limit() && !stopped());
        assert!(too_deep());
        stop(Stopped::LongJson);
        LIMIT.set(0);
        assert_eq!(take_stopped(), Some(Stopped::TooDeep));
        assert_eq!(take_stopped(), None);
    }
}
