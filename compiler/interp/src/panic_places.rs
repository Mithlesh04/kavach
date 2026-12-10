// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a panic is shown (spec 5.6): a panic in the standard library's
//! own code points at the program's call into it, the line a person can
//! change, with the library's line under it, as native code does
//! (`passes/src/caller_lines.rs`). An error `main` returns shows the
//! `try`s it passed through, its error trace (spec 5.8).

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{FnDecl, Span};

/// What a panic leaves behind for its report (spec 5.6, 14.30).
#[derive(Default)]
pub(crate) struct PanicTrail {
    /// The functions it left, innermost first, each `name (file:line)`.
    pub(crate) calls: Vec<String>,
    /// For a panic in the standard library's code: the program's call it
    /// shows, and where in the library it happened.
    pub(crate) inside: Option<(Span, Span)>,
    /// The error trace: the last error a `try` passed on, by its hash,
    /// and each `try` it passed, innermost first, with its call depth.
    pub(crate) error: u64,
    pub(crate) tries: Vec<(usize, Span)>,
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
        if ours {
            self.panic_trail.inside = Some((call, at));
        }
        Err(Flow::Panic(message, if ours { call } else { at }))
    }

    /// `try` at `at` passes `err` on: a place of its error trace, unless
    /// it is in the standard library's code. Another error, or the same
    /// one again from no deeper a call, starts a new trace.
    pub(crate) fn note_try(&mut self, err: &Value<'a>, at: Span) {
        if self.c.in_std(at.start) {
            return;
        }
        let (depth, error) = (self.frames.len(), crate::map::key_hash(err));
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
        if !t.tries.is_empty() && t.error == crate::map::key_hash(err) {
            self.panic_trail.error = 0;
            self.panic_trail.tries.clear();
        }
    }

    /// The error trace `main` prints under `err`: `  at file:line` for
    /// each `try` it passed, innermost first.
    pub(crate) fn trace_lines(&self, err: &Value<'a>) -> String {
        if self.panic_trail.error != crate::map::key_hash(err) {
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
    /// and `  inside std/…:line` when it happened in the library's code.
    pub(crate) fn panic_lines(&mut self, message: &str, at: Span) -> String {
        let (path, line) = self.c.shown_location(at.start);
        let mut shown = format!("panic: {message}\n  at {path}:{line}\n");
        if let Some((call, lib)) = self.panic_trail.inside.take()
            && call == at
        {
            let (path, line) = self.c.shown_location(lib.start);
            shown.push_str(&format!("  inside {path}:{line}\n"));
        }
        shown
    }
}
