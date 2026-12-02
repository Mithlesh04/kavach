// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a panic is shown (spec 5.6): a panic in the standard library's
//! own code points at the program's call into it, the line a person can
//! change, with the library's line under it, as native code does
//! (`passes/src/caller_lines.rs`).

use crate::interp::Interp;
use crate::value::{Eval, Flow};
use kavach_ast::{FnDecl, Span};

/// What a panic leaves behind for its report (spec 5.6, 14.30).
#[derive(Default)]
pub(crate) struct PanicTrail {
    /// The functions it left, innermost first, each `name (file:line)`.
    pub(crate) calls: Vec<String>,
    /// For a panic in the standard library's code: the program's call it
    /// shows, and where in the library it happened.
    pub(crate) inside: Option<(Span, Span)>,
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
