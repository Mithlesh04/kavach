// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `7 // 2`, Python's whole-number division (spec 1.2): in Kavach the `//`
//! starts a comment, so the value is `7`. A warning, as the program runs.

use crate::resolver::Resolver;
use crate::{DefKind, Diagnostic};
use kavach_ast::{Code, Expr};

impl Resolver {
    /// Warns when `e` is a value whose comment looks like a divisor. A name
    /// in the comment counts only when it is a value here.
    pub(crate) fn floor_division(&mut self, e: &Expr) {
        let Some(i) = (self.floor_divisions.iter()).position(|d| d.after == e.span.end) else {
            return;
        };
        let d = self.floor_divisions.remove(i);
        let number = d.by.starts_with(|c: char| c.is_ascii_digit());
        let value = self.lookup(&d.by).is_some_and(|id| {
            matches!(
                self.res.defs[id].kind,
                DefKind::Local { .. } | DefKind::Param | DefKind::Field
            )
        });
        if !number && !value {
            return;
        }
        let (a, b) = (&d.value, &d.by);
        self.res.warnings.push(Diagnostic {
            code: Code::Check,
            message: format!(
                "`//` starts a comment, so this is only `{a}`: to divide, write `{a} / {b}`, which is a whole number when both are; if it is a note, say more than `{b}` (spec 1.2, 1.8)"
            ),
            span: d.span,
        });
    }
}
