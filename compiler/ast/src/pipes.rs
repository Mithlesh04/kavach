// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How a call was written: `f(x)`, or `x |> f()` (spec 1.8). Only what
//! shows or rewrites a program's text needs to know.

use crate::{Expr, ExprKind};

impl Expr {
    /// Whether this is a call written `x |> f()`: its first argument
    /// stands before what it calls.
    pub fn is_piped(&self) -> bool {
        match &self.kind {
            ExprKind::Call { callee, args, .. } => {
                (args.first()).is_some_and(|a| a.value.span.start < callee.span.start)
            }
            _ => false,
        }
    }

    /// Whether the text of this has a `|>` outside any brackets, so it
    /// needs brackets before a `.` or an operator: `x |> f()`, and
    /// `x |> f().name`.
    pub fn is_open_pipe(&self) -> bool {
        // A part that starts later has a bracket before it.
        let open = |e: &Expr| e.span.start == self.span.start && e.is_open_pipe();
        match &self.kind {
            ExprKind::Call { args, .. } if self.is_piped() => {
                args[0].value.span.start == self.span.start
            }
            // `x |> try f()`: the call's own text is `f()` alone.
            ExprKind::Try { expr, .. } => match &expr.kind {
                ExprKind::Call { args, .. } if expr.is_piped() => {
                    args[0].value.span.start == self.span.start
                }
                _ => false,
            },
            ExprKind::Call { callee: e, .. }
            | ExprKind::Field { base: e, .. }
            | ExprKind::TupleField { base: e, .. }
            | ExprKind::Index { base: e, .. }
            | ExprKind::With { base: e, .. }
            | ExprKind::IfLet { value: e, .. } => open(e),
            _ => false,
        }
    }
}
