// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The program's variables, for debuggers (spec 10.5, decisions 0322 and
//! 0325).
//! Each named local of a number, `Bool` or `Char` type gets a marker line
//! `;D <slot> <arg> <type> <name>` after the stack slots, which
//! `debug::attach` turns into a variable description at its slot.
//!
//! Text, lists, maps, records, unions and optionals live in objects
//! whose layout is the runtime's own, which a debugger can't read. So in a
//! build for a debugger (`--debug`) each such variable also has a slot
//! beside it that points to the value's text (text as it is, the rest as
//! `print` writes it inside a list, spec 1.11), ended by a zero byte. `kv_debug_show` writes it each
//! time the variable is given a value; the debugger reads it as C text. An
//! optimized build has no slot, and doesn't describe these variables.
//!
//! A local that holds a secret (spec 8.7) is never described by its own
//! value: in a build for a debugger its slot points to `<secret>`, whatever
//! its type, and no text is made from it; an optimized build leaves it out.

use crate::func::FnEmit;
use kavach_kir::{Local, Type};
use std::collections::HashSet;
use std::fmt::Write;

/// The start of a marker line.
pub(crate) const VAR: &str = ";D ";

impl FnEmit<'_> {
    /// Whether this build has slots of text beside its variables.
    fn texts(&self) -> bool {
        // A board's runtime has no `kv_debug_show`.
        self.m.debug && self.m.board.is_none()
    }

    /// Whether local `l` holds an object a debugger sees through its text.
    fn shown_value(&self, l: Local) -> bool {
        self.texts()
            && !self.text_views[l as usize]
            && matches!(self.f.locals[l as usize], Type::Ref(_))
    }

    /// Whether `kv_debug_show` writes the text of local `l`: a named one
    /// that holds an object and no secret.
    fn shows_text(&self, l: Local) -> bool {
        self.shown_value(l) && self.f.names.iter().any(|(n, _, _)| *n == l) && !self.secret(l)
    }

    /// Whether local `l` holds a secret (spec 8.7), under any of its names.
    fn secret(&self, l: Local) -> bool {
        self.f.names.iter().any(|(n, _, secret)| *n == l && *secret)
    }

    /// After `v` is stored in local `l`: its text, if it has one. `none`
    /// is 0 too, so a value moved out empties the variable another way
    /// (`empty_local`), and the debugger still shows its last value.
    pub(crate) fn shown(&mut self, l: Local, v: &str) {
        let Type::Ref(ty) = self.f.locals[l as usize] else {
            return;
        };
        if self.shows_text(l) {
            let args = [
                ("i64", v.to_string()),
                ("i64", ty.to_string()),
                ("ptr", format!("%l{l}.shown")),
            ];
            self.call_rt("kv_debug_show", "void", &args, false);
        }
    }

    /// A `for` variable given `view`, a view of an item of a flat list
    /// (`width` slots), which has no header to make text from: the text
    /// is made from a boxed copy.
    pub(crate) fn store_view(&mut self, l: Local, view: &str, width: usize) {
        self.ins(format!("store i64 {view}, ptr %l{l}"));
        if self.shows_text(l) {
            let boxed = self.flat_box(view, self.f.locals[l as usize], width);
            self.shown(l, &boxed);
            self.release(&boxed);
        }
    }

    /// The marker of each named local a debugger can show, and the copies
    /// of text: stack slots, in the entry block.
    pub(crate) fn variables(&self) -> String {
        let (mut out, mut seen) = (String::new(), HashSet::new());
        for (l, name, _) in &self.f.names {
            // A local bound twice (as `it` and a name) is shown once.
            if !seen.insert(*l) || *l as usize >= self.f.locals.len() {
                continue;
            }
            let arg = (self.f.params.iter().position(|p| p == l)).map_or(0, |i| i + 1);
            let (slot, ty) = match self.f.locals[*l as usize] {
                _ if self.secret(*l) && !self.texts() => continue,
                _ if self.secret(*l) => {
                    let _ = writeln!(out, "  %l{l}.text = alloca [9 x i8]");
                    let _ = writeln!(out, "  store [9 x i8] c\"<secret>\\00\", ptr %l{l}.text");
                    let _ = writeln!(out, "  %l{l}.shown = alloca ptr");
                    let _ = writeln!(out, "  store ptr %l{l}.text, ptr %l{l}.shown");
                    (format!("%l{l}.shown"), "String")
                }
                _ if self.shown_value(*l) => {
                    let _ = writeln!(out, "  %l{l}.text = alloca i8");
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
