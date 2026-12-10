// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select { … }` (spec 9.10): each arm waits on a channel with
//! `receive.take()` or `send.put(v)`, or is `after d` or `else`. Every wait
//! is checked first, as the `select` works them out at its start; then
//! each arm's pattern and body, as a `match` arm's. Each of its own
//! mistakes has the code `select` (spec 13.6).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind, Pattern, PatternKind, SelectArm, SelectWait, Span};

impl Checker<'_> {
    /// Checks the arms of a `select`, pushing the type each arm gives.
    pub(crate) fn select_arms(
        &mut self,
        arms: &[SelectArm],
        span: Span,
        expected: Option<&Ty>,
        want_value: bool,
        types: &mut Vec<Ty>,
    ) {
        let mut given = Vec::new();
        let (mut waits, mut item_arms) = (0, 0);
        let (mut after, mut otherwise): (Option<Span>, Option<Span>) = (None, None);
        for arm in arms {
            let t = match &arm.wait {
                SelectWait::Call { pattern, call } => {
                    waits += 1;
                    let t = self.value(call, None);
                    self.select_wait(call, pattern.as_ref());
                    item_arms += usize::from(pattern.as_ref().is_some_and(item_pattern));
                    Some(t)
                }
                SelectWait::After(d) => {
                    self.second_arm(&mut after, arm.body.span, "after");
                    let duration = self.builtin_ty("Duration");
                    self.check_expect(d, &duration);
                    None
                }
                SelectWait::Else => {
                    self.second_arm(&mut otherwise, arm.body.span, "else");
                    None
                }
            };
            given.push(t);
        }
        if waits == 0 {
            self.error(
                span,
                Code::Select,
                "a `select` waits on at least one channel: `Taken.Item(v) = receive.take() => …` or `send.put(v) => …` (spec 9.10)",
            );
        }
        if let (Some(at), 0) = (otherwise, item_arms) {
            self.error(
                at,
                Code::Select,
                "this `else` never runs: it runs when every `Taken.Item(…) = receive.take()` arm is left out, and this `select` has none (spec 9.10)",
            );
        }
        for (arm, t) in arms.iter().zip(given) {
            if let (
                SelectWait::Call {
                    pattern: Some(p), ..
                },
                Some(t),
            ) = (&arm.wait, &t)
            {
                self.bind(p, t);
            }
            types.push(self.branch(&arm.body, expected, want_value));
        }
    }

    /// A second `after` or `else` is an error.
    fn second_arm(&mut self, seen: &mut Option<Span>, at: Span, word: &str) {
        if seen.is_some() {
            self.error(
                at,
                Code::Select,
                format!("a `select` has at most one `{word}` arm (spec 9.10)"),
            );
        }
        seen.get_or_insert(at);
    }

    /// The wait of an arm must be `receive.take()` or `send.put(v)`, and
    /// only a `take` gives something its pattern can take apart.
    fn select_wait(&mut self, call: &Expr, pattern: Option<&Pattern>) {
        let ExprKind::Call { callee, args, .. } = &call.kind else {
            return self.not_a_wait(call.span);
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return self.not_a_wait(call.span);
        };
        let recv = (self.expr_types.iter().rev())
            .find(|(s, _)| *s == base.span)
            .map(|(_, t)| self.inf.resolve(t));
        let end = match recv {
            Some(Ty::Builtin(end @ ("Receiver" | "Sender"), _)) => end,
            Some(Ty::Error) => return,
            _ => return self.not_a_wait(call.span),
        };
        match (end, name.name.as_str(), args.len()) {
            ("Receiver", "take", 0) => {}
            ("Sender", "put", 1) => {
                if let Some(p) = pattern {
                    self.error(
                        p.span,
                        Code::Select,
                        "a `put` gives nothing to take apart: write the arm without `… =` (spec 9.10)",
                    );
                }
                return;
            }
            _ => return self.not_a_wait(call.span),
        }
        if let Some(p) = pattern.filter(|p| !every_taken(p)) {
            self.error(
                p.span,
                Code::Select,
                "this pattern may not match what `take()` gives: write a name, `_`, or `Taken.Item(p)` where `p` matches every value (spec 9.10)",
            );
        }
    }

    fn not_a_wait(&mut self, span: Span) {
        self.error(
            span,
            Code::Select,
            "a `select` arm waits with `receive.take()` or `send.put(v)` on a channel's end (spec 9.10)",
        );
    }
}

/// `Taken.Item(…)` (or `Item(…)`): an arm left out once its channel is
/// closed and empty.
fn item_pattern(p: &Pattern) -> bool {
    match &p.kind {
        PatternKind::Variant { path, .. } => path.segments.last().is_some_and(|s| s.name == "Item"),
        _ => false,
    }
}

/// A pattern for what `take()` gives: one every `Taken<T>` matches, or
/// `Taken.Item(p)` with `p` matching every value.
fn every_taken(p: &Pattern) -> bool {
    match &p.kind {
        PatternKind::Variant { fields, .. } if item_pattern(p) => {
            fields.iter().flatten().all(|f| matches_all(&f.pattern))
        }
        _ => matches_all(p),
    }
}

/// A pattern every value of its type matches (spec 1.12).
fn matches_all(p: &Pattern) -> bool {
    match &p.kind {
        PatternKind::Wildcard | PatternKind::Binding(_) => true,
        PatternKind::Tuple(items) => items.iter().all(matches_all),
        PatternKind::Record(fields) => fields.iter().all(|f| matches_all(&f.pattern)),
        _ => false,
    }
}
