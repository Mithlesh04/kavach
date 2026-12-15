// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Secrets in errors (spec 8.7). The error of `Int(card)` says what
//! `card` held, so it is a secret too: the name `catch` gives it is one,
//! and `try` and `spawn` can't pass it on. A function of the program
//! that fails checks its own errors, so theirs hold none.

use crate::checker::Checker;
use crate::secrets::Hit;
use crate::ty::Ty;
use kavach_ast::*;

impl Checker<'_> {
    /// The secrets the error of `e` may hold, when it fails: those a
    /// built-in function or a method of a built-in type works on.
    fn secrets_in_error(&self, e: &Expr) -> Vec<Hit> {
        let mut hits = Vec::new();
        for x in crate::failures::catch_operands(e)
            .into_iter()
            .chain(std::iter::once(e))
        {
            let ExprKind::Call { callee, args, .. } = &x.kind else {
                continue;
            };
            let here = (x.span.start, x.span.end);
            if self.secret.contains(&here) {
                continue;
            }
            match &callee.kind {
                // `reveal(…)` gives no secret, and never fails.
                ExprKind::Name(id) if id.name != "reveal" => {
                    if !self.secret_flow.checked.contains(&here) {
                        hits.extend(args.iter().flat_map(|a| self.secrets_in(&a.value)));
                    }
                }
                ExprKind::Field { base, name, .. }
                    if !self.method_calls.contains_key(&name.span.start)
                        && matches!(
                            self.type_at(base.span).map(|t| self.inf.resolve(&t)),
                            Some(Ty::Prim(_))
                        ) =>
                {
                    hits.extend(self.secrets_in(base))
                }
                _ => {}
            }
        }
        hits
    }

    /// `expr catch e => …`: `e` holds what the error does.
    pub(crate) fn flow_error(&mut self, e: kavach_resolver::DefId, expr: &Expr) {
        let (now, from) = crate::secret_flow::made_of(&self.secrets_in_error(expr));
        self.secret_flow.gets.push((e, now, from));
    }

    /// `try expr` passes the error of `expr` on, and `spawn expr` gives it
    /// to the task that waits: it may hold no secret.
    pub(crate) fn check_secret_error(&mut self, expr: &Expr, word: &str) {
        for hit in self.secrets_in_error(expr) {
            let message = format!(
                "`{}` is secret, and the error here would show it, so `{word}` can't pass it on: handle it here with `catch`, or use `reveal(…)` if you really mean to (spec 8.7)",
                hit.name
            );
            self.report_secret(hit, message);
        }
    }

    /// `fail x`, and `context x`: an error may hold a secret only in a
    /// `secret` field.
    pub(crate) fn check_secret_fail(&mut self, x: &Expr) {
        for hit in self.secrets_in(x) {
            let message = format!(
                "`{}` is secret, so it can't be an error; put it in a `secret` field of one, or use `reveal(…)` if you really mean to (spec 8.7)",
                hit.name
            );
            self.report_secret(hit, message);
        }
    }
}
