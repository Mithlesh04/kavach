// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a panic is shown (spec 5.6): a panic in the standard library's
//! own code points at the program's call into it, the line a person can
//! change, with the library's line under it, as native code does
//! (`passes/src/caller_lines.rs`). Under it come the calls that led
//! there, kept only while a panic leaves them (decision 0293). An error
//! `main` returns shows the `try`s it passed, its error trace (5.8).

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{FnDecl, Span};

/// How many of the calls that led to a panic are shown at each end: of a
/// deep recursion, those between are only counted.
const SHOWN: usize = 10;

/// What a panic leaves behind for its report (spec 5.6, 14.30).
#[derive(Default)]
pub(crate) struct PanicTrail {
    /// The functions it left, innermost first, each `name (file:line)`.
    pub(crate) calls: Vec<String>,
    /// For a panic in the standard library's code: the program's call it
    /// shows, and where in the library it happened.
    pub(crate) inside: Option<(Span, Span)>,
    /// The last failed contract's message, and the values it shows after
    /// it (spec 7.4): ` (amount = 80, balance = 50)`.
    pub(crate) values: Option<(String, String)>,
    /// The program's calls the panic left, innermost first, each with the
    /// call depth it was made at.
    places: Vec<(usize, Span)>,
    /// The error trace: the last error a `try` passed on, by its hash,
    /// and each `try` it passed, innermost first, with its call depth.
    pub(crate) error: u64,
    pub(crate) tries: Vec<(usize, Span)>,
}

impl PanicTrail {
    /// The program's call the last panic left first.
    pub(crate) fn innermost(&self) -> Option<Span> {
        self.places.first().map(|(_, call)| *call)
    }
}

impl<'a> Interp<'a> {
    /// The result of a call of `f` at `call`, as its caller sees it. A
    /// panic leaving it adds `f` to the functions a crash report lists
    /// (14.30); one from the standard library's code, leaving it for the
    /// program's own code, now points at `call`.
    pub(crate) fn left_call(&mut self, f: &'a FnDecl, result: Eval<'a>, call: Span) -> Eval<'a> {
        let Err(Flow::Panic(message, at)) = result else {
            return result;
        };
        let (path, line) = self.c.shown_location(f.name.span.start);
        (self.panic_trail.calls).push(format!("{} ({path}:{line})", f.name.name));
        let ours = self.c.in_std(at.start) && !self.c.in_std(call.start);
        let message = match ours {
            true => self.hide_secrets(message, call),
            false => message,
        };
        if ours {
            self.panic_trail.inside = Some((call, at));
        } else if call != f.name.span {
            // Not `main`'s own start, which no line of the program calls.
            self.note_call(call);
        }
        Err(Flow::Panic(message, if ours { call } else { at }))
    }

    /// A panic leaves the call at `call`: a line of its report, unless the
    /// call is in the standard library's code. One from no shallower a
    /// call than the last is another panic's, and starts anew.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_call(&mut self, call: Span) {
        if self.c.in_std(call.start) {
            return;
        }
        let depth = self.frames.len();
        let places = &mut self.panic_trail.places;
        if places.last().is_some_and(|(d, _)| *d <= depth) {
            places.clear();
        }
        places.push((depth, call));
    }

    /// A panic of a stream's step leaves the reading of the stream at
    /// `at` (spec 2.22): a line of its report, as a call is. The step was
    /// called from here, so its line, at the same call depth, stays.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_reading(&mut self, at: Span) {
        let depth = self.frames.len();
        let places = &mut self.panic_trail.places;
        if !self.c.in_std(at.start) && places.last().is_none_or(|(d, _)| *d >= depth) {
            places.push((depth, at));
        }
    }

    /// `try` at `at` passes `err` on: a place of its error trace, unless
    /// it is in the standard library's code. Another error, or the same
    /// one again from no deeper a call, starts a new trace.
    pub(crate) fn note_try(&mut self, err: &Value<'a>, at: Span) {
        if self.c.in_std(at.start) {
            return;
        }
        let (depth, error) = (self.frames.len(), trace_hash(err));
        let t = &mut self.panic_trail;
        if t.error != error || t.tries.last().is_none_or(|(d, _)| *d <= depth) {
            t.tries.clear();
        }
        t.error = error;
        t.tries.push((depth, at));
    }

    /// A `catch` handles `err`: its error trace ends (spec 5.8).
    pub(crate) fn caught(&mut self, err: &Value<'a>) {
        let t = &self.panic_trail;
        if !t.tries.is_empty() && t.error == trace_hash(err) {
            self.panic_trail.error = 0;
            self.panic_trail.tries.clear();
        }
    }

    /// The error trace `main` prints under `err`: `  at file:line` for
    /// each `try` it passed, innermost first.
    pub(crate) fn trace_lines(&self, err: &Value<'a>) -> String {
        if self.panic_trail.error != trace_hash(err) {
            return String::new();
        }
        let line = |at: &Span| {
            let (path, line) = self.c.shown_location(at.start);
            format!("  at {path}:{line}\n")
        };
        self.panic_trail
            .tries
            .iter()
            .map(|(_, at)| line(at))
            .collect()
    }

    /// The lines a panic at `at` prints: `panic: …`, `  at file:line`,
    /// `  inside std/…:line` when it happened in the library's code, and
    /// `  at file:line` for each call that led there, innermost first.
    pub(crate) fn panic_lines(&mut self, message: &str, at: Span) -> String {
        let (path, line) = self.c.shown_location(at.start);
        let secret = (self.c.made.secret_panics).contains(&(at.start, at.end));
        let values = (self.panic_trail.values.take())
            .filter(|(of, _)| of == message && !secret)
            .map_or(String::new(), |(_, values)| values);
        let mut shown = format!("panic: {message}{values}\n  at {path}:{line}\n");
        if let Some((call, lib)) = self.panic_trail.inside.take()
            && call == at
        {
            let (path, line) = self.c.shown_location(lib.start);
            shown.push_str(&format!("  inside {path}:{line}\n"));
        }
        let calls = std::mem::take(&mut self.panic_trail.places);
        let mut above = (path, line);
        for (i, (_, call)) in calls.iter().enumerate() {
            let left_out = calls.len().saturating_sub(2 * SHOWN);
            if left_out > 0 && i == SHOWN {
                shown.push_str(&format!("  … {left_out} more calls\n"));
            }
            if (SHOWN..SHOWN + left_out).contains(&i) {
                continue;
            }
            // Calls on one line, as a lambda in a chain, are one place.
            let at = self.c.shown_location(call.start);
            if at != above {
                shown.push_str(&format!("  at {}:{}\n", at.0, at.1));
                above = at;
            }
        }
        shown
    }
}

/// Error `err` as its trace knows it: itself, past any `context`, also
/// once a `try` made it a member of an inline union (spec 5.2).
fn trace_hash(err: &Value<'_>) -> u64 {
    match err {
        Value::Context(_, inner) => trace_hash(inner),
        Value::Member(_, inner) => trace_hash(inner),
        err => crate::map::key_hash(err),
    }
}
