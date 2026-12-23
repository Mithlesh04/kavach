// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The program's variables, for debuggers (spec 10.5, decision 0322).
//! Each named local of a number, `Bool` or `Char` type gets a marker line
//! `;D <slot> <arg> <type> <name>` after the stack slots, which
//! `debug::attach` turns into a variable description at its slot.
//!
//! Text lives in an object whose layout is the runtime's own, which a
//! debugger can't read. So in a build for a debugger (`--debug`) each text
//! variable also has a copy of its first bytes on the stack, ended by a
//! zero byte, which `kv_debug_text` refreshes each time the variable is
//! given a value; the debugger reads the copy as C text. An optimized build
//! has no copy, and doesn't describe text.

use crate::func::FnEmit;
use kavach_kir::{Local, Shape, Type};
use std::collections::HashSet;
use std::fmt::Write;

/// The start of a marker line.
pub(crate) const VAR: &str = ";D ";

/// The most bytes of text a debugger is shown, the zero byte included.
const SHOWN: usize = 128;

impl FnEmit<'_> {
    /// Whether local `l` is text a debugger sees through a copy.
    fn shown_text(&self, l: Local) -> bool {
        let text = |id: u32| self.shapes.get(id as usize) == Some(&Shape::Str);
        // A board's runtime has no `kv_debug_text`.
        self.m.debug
            && self.m.board.is_none()
            && !self.text_views[l as usize]
            && matches!(self.f.locals[l as usize], Type::Ref(id) if text(id))
    }

    /// After `v` is stored in local `l`: the copy of its text, if it has
    /// one. A value moved out leaves 0 behind, and the copy as it was, so
    /// the debugger still shows the variable's last text.
    pub(crate) fn shown(&mut self, l: Local, v: &str) {
        if v != "0" && self.shown_text(l) && self.f.names.iter().any(|(n, _)| *n == l) {
            let args = [
                ("i64", v.to_string()),
                ("ptr", format!("%l{l}.text")),
                ("i64", SHOWN.to_string()),
            ];
            self.call_rt("kv_debug_text", "void", &args, false);
        }
    }

    /// The marker of each named local a debugger can show, and the copies
    /// of text: stack slots, in the entry block.
    pub(crate) fn variables(&self) -> String {
        let (mut out, mut seen) = (String::new(), HashSet::new());
        for (l, name) in &self.f.names {
            // A local bound twice (as `it` and a name) is shown once.
            if !seen.insert(*l) || *l as usize >= self.f.locals.len() {
                continue;
            }
            let arg = (self.f.params.iter().position(|p| p == l)).map_or(0, |i| i + 1);
            let (slot, ty) = match self.f.locals[*l as usize] {
                _ if self.shown_text(*l) => {
                    let _ = writeln!(out, "  %l{l}.text = alloca [{SHOWN} x i8]");
                    let _ = writeln!(out, "  store i8 0, ptr %l{l}.text");
                    let _ = writeln!(out, "  %l{l}.shown = alloca ptr");
                    let _ = writeln!(out, "  store ptr %l{l}.text, ptr %l{l}.shown");
                    (format!("%l{l}.shown"), "String")
                }
                Type::Ref(_) | Type::Unit => continue,
                t => (format!("%l{l}"), t.kavach_name()),
            };
            let _ = writeln!(out, "{VAR}{slot} {arg} {ty} {name}");
        }
        out
    }
}
