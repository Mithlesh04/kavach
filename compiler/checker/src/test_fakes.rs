// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block's built-in fakes (spec 11.8): `with Fs = fake`, and
//! `with Window = fake(events: [...])` and `with System = fake(events:
//! [...])`, whose events are checked as a list of `std.window`'s `Event`s
//! and of `std.system`'s `SystemEvent`s, and a fake `Window`'s `tray:`
//! clicks, a list of `std.app`'s `TrayEvent`s, or its `frames:`, a list
//! of lists of `Event`s; `with Ai = real`; `with Env = fake(vars:
//! {...})`, a dict of text by name; and an implementation of the
//! program's own capability, `with Payments = FakePayments()`.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind, Ident};
use kavach_resolver::{DefId, DefKind};

impl Checker<'_> {
    /// Checks the arguments of each `fake(...)` a test gives.
    pub(crate) fn check_test_fakes(&mut self, with: &[(Ident, Expr)]) {
        self.check_same_names(with);
        for (capability, value) in with {
            // `with Ai = real`, `with Env = real`: the others have no
            // real one to choose.
            if matches!(&value.kind, ExprKind::Name(n) if n.name == "real")
                && !matches!(capability.name.as_str(), "Ai" | "Env")
            {
                self.error(
                    value.span,
                    Code::Arguments,
                    "only `Ai` and `Env` take `real`: a test asks a real model with `with Ai = real`, and reads the real environment with `with Env = real` (spec 11.8)",
                );
                continue;
            }
            let named =
                |e: &Expr, word: &str| matches!(&e.kind, ExprKind::Name(n) if n.name == word);
            if named(value, "fake") || named(value, "real") {
                continue;
            }
            let args = match &value.kind {
                ExprKind::Call { callee, args, .. } if named(callee, "fake") => args,
                _ => {
                    self.check_test_implementation(capability, value);
                    continue;
                }
            };
            // `with Ai = fake(answers: [...])`: each answer of its own type.
            if capability.name == "Ai" {
                self.check_answers(args);
                continue;
            }
            if capability.name == "Env" {
                self.check_vars(args, value.span);
                continue;
            }
            // Each fake that takes events, and the type of its events.
            let (module, ty, shown) = match capability.name.as_str() {
                "Window" => ("std.window", "Event", "std.window"),
                "System" => ("std.system.parts", "SystemEvent", "std.system"),
                other => {
                    self.error(
                        value.span,
                        Code::Arguments,
                        format!("only `Window`'s, `System`'s, `Ai`'s and `Env`'s fakes take arguments: write `with {other} = fake` (spec 11.8)"),
                    );
                    continue;
                }
            };
            let event = self.res.builtin_type(module, ty);
            // A fake `Window`'s tray clicks (spec 14.30).
            let tray = (capability.name == "Window")
                .then(|| self.res.builtin_type("std.app.tray", "TrayEvent"))
                .flatten();
            let named = |n: &str| {
                args.iter()
                    .any(|a| a.name.as_ref().is_some_and(|x| x.name == n))
            };
            let window = capability.name == "Window";
            if window && named("events") && named("frames") {
                self.error(
                    value.span,
                    Code::Arguments,
                    "a fake `Window` takes `events:`, one an `events()` call, or `frames:`, a list of them a call, not both (spec 11.8)",
                );
            }
            for a in args {
                match (&a.name, event, tray) {
                    (Some(n), Some(def), _) if n.name == "events" => {
                        let list = Ty::List(Box::new(Ty::Adt(def, Vec::new())));
                        self.check_expect(&a.value, &list);
                    }
                    // A fake `Window`'s events, frame by frame.
                    (Some(n), Some(def), _) if window && n.name == "frames" => {
                        let list = Ty::List(Box::new(Ty::Adt(def, Vec::new())));
                        self.check_expect(&a.value, &Ty::List(Box::new(list)));
                    }
                    (Some(n), _, Some(def)) if n.name == "tray" => {
                        let list = Ty::List(Box::new(Ty::Adt(def, Vec::new())));
                        self.check_expect(&a.value, &list);
                    }
                    // `tray:` is named even before `use std.app` makes it
                    // usable (spec 14.30).
                    _ if window => {
                        let app = if tray.is_none() {
                            ", with `use std.app`"
                        } else {
                            ""
                        };
                        self.error(
                            a.value.span,
                            Code::Arguments,
                            format!("a fake `Window` takes `events:`, a list of `std.window`'s `Event`s, or `frames:`, a list of lists of them, and `tray:`, a list of `std.app`'s `TrayEvent`s{app} (spec 11.8)"),
                        )
                    }
                    _ => self.error(
                        a.value.span,
                        Code::Arguments,
                        format!(
                            "`fake` takes `events:`, a list of `{shown}`'s `{ty}`s (spec 11.8)"
                        ),
                    ),
                }
            }
        }
    }
}

impl Checker<'_> {
    /// `with Payments = FakePayments()` (spec 11.8): a value that
    /// implements the capability, one the program declares.
    fn check_test_implementation(&mut self, capability: &Ident, value: &Expr) {
        let t = self.value(value, None);
        // `pay.Payments`: the capability's name is linked (spec 11.8).
        let at = kavach_resolver::with_parts(capability)
            .capability
            .span
            .start;
        let cap = (self.res.uses.get(&at).copied())
            .filter(|d| self.res.defs[*d].kind == DefKind::Capability);
        match cap {
            Some(cap) => self.check_implements(&t, cap, &capability.name, value.span),
            None => {
                let name = &capability.name;
                self.error(
                    value.span,
                    Code::Arguments,
                    format!("a test gives an implementation only for a capability the program declares: for `{name}`, write `with {name} = fake` (spec 11.8)"),
                );
            }
        }
    }

    /// `fake(vars: {...})` of `Env` (spec 11.8): its variables by name.
    fn check_vars(&mut self, args: &[kavach_ast::Arg], span: kavach_ast::Span) {
        let text = || Box::new(Ty::Prim(crate::ty::Prim::String));
        match args {
            [a] if a.name.as_ref().is_some_and(|n| n.name == "vars") => {
                self.check_expect(&a.value, &Ty::Map(text(), text()));
            }
            _ => self.error(
                span,
                Code::Arguments,
                "`Env`'s fake takes `vars:`, the test's variables by name: `fake(vars: {\"PORT\": \"3000\"})` (spec 11.8)",
            ),
        }
    }

    /// `fake(answers: [...])` of `Ai` (spec 11.8): a list written in the
    /// test, each answer checked on its own, as each is for its own `ask`.
    fn check_answers(&mut self, args: &[kavach_ast::Arg]) {
        for a in args {
            match (&a.name, &a.value.kind) {
                (Some(n), ExprKind::List(items)) if n.name == "answers" => {
                    for item in items {
                        let any = self.fresh();
                        self.check_expect(item, &any);
                    }
                }
                _ => self.error(
                    a.value.span,
                    Code::Arguments,
                    "`Ai`'s fake takes `answers:`, a list written in the test: `fake(answers: [a, b])` (spec 11.8)",
                ),
            }
        }
    }
}

impl Checker<'_> {
    /// Two capabilities of one name, from two modules, in one test: not
    /// built yet, as a test's implementations go by the name (spec 11.8).
    fn check_same_names(&mut self, with: &[(Ident, Expr)]) {
        let mut given: Vec<(String, DefId)> = Vec::new();
        for (capability, _) in with {
            let parts = kavach_resolver::with_parts(capability);
            let at = parts.capability.span.start;
            let Some(def) = (self.res.uses.get(&at).copied())
                .filter(|d| self.res.defs[*d].kind == DefKind::Capability)
            else {
                continue;
            };
            let name = parts.capability.name;
            match given.iter().find(|(n, d)| *n == name && *d != def) {
                Some((_, first)) => {
                    let (first, second) = (self.qualified(*first), self.qualified(def));
                    self.error(
                        capability.span,
                        Code::Arguments,
                        format!("this test already gives `{first}`; giving `{second}` too in one test is not built yet (spec 11.8)"),
                    );
                }
                None => given.push((name, def)),
            }
        }
    }

    /// `pay.Payments`: capability `def` through its module.
    fn qualified(&self, def: DefId) -> String {
        let d = &self.res.defs[def];
        let module = d
            .span
            .map(|s| self.res.modules[self.res.module_at(s.start)].name.as_str());
        match module {
            Some(m) => format!("{}.{}", m.rsplit('.').next().unwrap_or(m), d.name),
            None => d.name.clone(),
        }
    }
}

/// The capability a `with` gives, by name: `Payments`, also when written
/// through its module, `pay.Payments` (spec 11.8).
pub(crate) fn cap_name(with: &Ident) -> String {
    kavach_resolver::with_parts(with).capability.name
}

/// Whether a `with`'s value is `fake`, `fake(…)` or `real`, not an
/// implementation of the program's own capability.
pub(crate) fn is_fake_word(value: &Expr) -> bool {
    let word =
        |e: &Expr| matches!(&e.kind, ExprKind::Name(n) if n.name == "fake" || n.name == "real");
    match &value.kind {
        ExprKind::Call { callee, .. } => word(callee),
        _ => word(value),
    }
}
