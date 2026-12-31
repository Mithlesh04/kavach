// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A name the language itself has, written where a value goes (spec 1.4):
//! `const x = Int`, `xs.each(print)`, `Fs.read_text(path)`. None of them
//! is a value, and the error says what to write.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Expr, ExprKind, Ident};
use kavach_resolver::DefKind;

/// How the work of a built-in capability is asked for, where one call
/// shows it best.
const CALLS: [(&str, &str); 9] = [
    ("Fs", "`fs.read_text(path)`"),
    ("Net", "`http.get(url)`"),
    ("Env", "`env(\"NAME\")`"),
    ("Clock", "`time.now()`"),
    ("Random", "`random.int(1..=6)`"),
    ("Console", "`print(text)`"),
    ("Ai", "`ask<T>(prompt)`"),
    ("Process", "`process.run(…)`"),
    ("Clipboard", "`clipboard.read_text()`"),
];

impl Checker<'_> {
    /// Whether `e` is only a built-in's name, `Int`.
    pub(crate) fn names_built_in(&self, e: &Expr) -> bool {
        let ExprKind::Name(id) = &e.kind else {
            return false;
        };
        let def = self.res.uses.get(&id.span.start);
        def.is_some_and(|d| self.res.defs[*d].kind == DefKind::Builtin)
    }

    /// The built-in `id` used as a value: an error.
    pub(crate) fn builtin_value(&mut self, id: &Ident) -> Ty {
        let name = &id.name;
        let why = if kavach_resolver::CAPABILITIES.contains(&name.as_str()) {
            let call = (CALLS.iter().find(|(cap, _)| cap == name))
                .map_or(String::new(), |(_, call)| format!(", like {call}"));
            format!(
                "a capability, not a value: it is named after `uses` and `can`, and the standard library's functions use it{call} (spec 8.1)"
            )
        } else if Prim::from_name(name).is_some() {
            format!(
                "a type, not a value: `{name}(x)` converts a value to it, and as a function that is `x => {name}(x)` (spec 2.1)"
            )
        } else if name == "env" {
            "a function: `env(\"PORT\")` reads the variable, a secret that may not be set, so its text is `reveal(env(\"PORT\") catch \"3000\")` (spec 10.13)".to_string()
        } else if name.starts_with(char::is_uppercase) {
            "a type, not a value".to_string()
        } else {
            format!(
                "built in, and is only called: as a function value, write `x => {name}(x)` (spec 3.4)"
            )
        };
        self.error(id.span, Code::WrongPlace, format!("`{name}` is {why}"));
        Ty::Error
    }
}
