// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block's built-in fakes (spec 11.8): `with Fs = fake`, and
//! `with Window = fake(events: [...])`, whose events are checked as a
//! list of `std.window`'s `Event`s.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind, Ident};

impl Checker<'_> {
    /// Checks the arguments of each `fake(...)` a test gives.
    pub(crate) fn check_test_fakes(&mut self, with: &[(Ident, Expr)]) {
        for (capability, value) in with {
            let ExprKind::Call { callee, args, .. } = &value.kind else {
                continue;
            };
            if !matches!(&callee.kind, ExprKind::Name(n) if n.name == "fake") {
                continue;
            }
            if capability.name != "Window" {
                let shown = &capability.name;
                self.error(
                    value.span,
                    Code::Arguments, format!("only `Window`'s fake takes arguments: write `with {shown} = fake` (spec 11.8)"),
                );
                continue;
            }
            let event = self.res.builtin_type("std.window", "Event");
            for a in args {
                match (&a.name, event) {
                    (Some(n), Some(def)) if n.name == "events" => {
                        let list = Ty::List(Box::new(Ty::Adt(def, Vec::new())));
                        self.check_expect(&a.value, &list);
                    }
                    _ => self.error(
                        a.value.span,
                        Code::Arguments,
                        "`fake` takes `events:`, a list of `std.window`'s `Event`s (spec 11.8)",
                    ),
                }
            }
        }
    }
}
