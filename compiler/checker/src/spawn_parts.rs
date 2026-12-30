// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The parts of a spawned call worked out before its task starts (spec
//! 9.1): its arguments, the value a method is called on, and a function
//! worked out from an expression, as Go's `go f(x)` does. And a call
//! given a time limit, `x.timeout(d)`, which runs as a spawned task
//! (9.6). The interpreter and code generation both read the
//! parts found here, so they work out the same ones.
//!
//! A part whose value is the same wherever it is worked out (a name, a
//! literal, a lambda, a field path the method is called on) is left to
//! the task: it can't fail, panic or change anything, and the task gets
//! the variable it names anyway.

use crate::checker::{Checker, Ctx};
use crate::infer::VarKind;
use crate::ty::Ty;
use kavach_ast::{Arg, Code, Expr, ExprKind, Span, StrPart};
use kavach_resolver::DefId;
use std::collections::HashSet;

/// What finding the parts needs, kept while a program is checked.
#[derive(Default)]
pub(crate) struct SpawnParts {
    /// The arguments given to `inout` parameters (spec 3.9): places, not
    /// values, so the task works them out.
    pub(crate) inout_args: HashSet<(u32, u32)>,
    /// The `inout` parameters declared, whose values go back to the caller.
    pub(crate) inout_params: HashSet<DefId>,
    /// Those of `inout_args` nothing reads once their call has failed (`inout.rs`).
    pub(crate) unread_on_failure: HashSet<(u32, u32)>,
    /// The parts worked out at the spawn, by span.
    pub(crate) parts: HashSet<(u32, u32)>,
    /// The calls given a time limit, `x` in `x.timeout(d)`, which run as
    /// spawned tasks (9.6), by span.
    pub(crate) timed: HashSet<(u32, u32)>,
}

impl Checker<'_> {
    /// The type of what `spawn` runs. In a block, `return`, `try` and
    /// `fail` end the task, not the function around it: `return` gives the
    /// task's value, and an error comes out of `.wait()` (spec 9.1).
    pub(crate) fn spawned(&mut self, x: &Expr) -> Ty {
        if !matches!(x.kind, ExprKind::Block(_)) {
            return self.infer(x, None);
        }
        let returned = self.fresh();
        let outer = self.ctx.replace(Ctx {
            name: "this task".into(),
            ret: returned.clone(),
            result: Ty::Error,
            // What may be returned of a secret stays the function's rule.
            ret_secret: self.ctx.as_ref().is_some_and(|c| c.ret_secret),
            errors: Some(Ty::Builtin("Error", Vec::new())),
            self_ty: self.ctx.as_ref().and_then(|c| c.self_ty.clone()),
            self_inout: false,
        });
        let failed = self.lambda_failed;
        let last = match self.infer(x, None) {
            Ty::Result(ok, _) => *ok,
            t => t,
        };
        self.ctx = outer;
        self.lambda_failed = failed;
        let no_return = matches!(self.inf.shallow(&returned), Ty::Var(v)
            if self.inf.kind(v) == VarKind::Any);
        if no_return || matches!(self.inf.shallow(&last), Ty::Error) {
            return last;
        }
        if !matches!(self.inf.shallow(&last), Ty::Never)
            && !self.fits(&last, &returned, crate::fits::Flow::Typed)
        {
            let (want, got) = (self.show(&returned), self.show(&last));
            self.error(
                x.span,
                Code::TypeMismatch,
                format!("this task's `return` gives `{want}`, but its last value is `{got}`"),
            );
        }
        returned
    }
}

impl Checker<'_> {
    /// Notes the parts of spawned `x` worked out before its task starts.
    /// `x` that is not a call runs whole in the task, and so does a call
    /// through `?.` (its arguments may never be worked out, 2.7) and a
    /// wait with a time limit, `w.timeout(d)` (9.6).
    pub(crate) fn note_spawn_parts(&mut self, x: &Expr) {
        // Its error goes to the task that waits (spec 8.7).
        self.check_secret_error(x, "spawn");
        let ExprKind::Call { callee, args, .. } = &x.kind else {
            return;
        };
        let mut parts: Vec<&Expr> = Vec::new();
        if let ExprKind::Field {
            base,
            name,
            optional,
        } = &callee.kind
        {
            let wait = name.name == "timeout" && matches!(base.kind, ExprKind::Call { .. });
            if *optional || wait {
                return;
            }
            // A place a method changes, `inout self`'s too (2.5).
            let place = (self.spawns.inout_args).contains(&(base.span.start, base.span.end));
            if !same_anywhere(base)
                && !field_path(base)
                && !place
                && !self.changes_receiver(base, &name.name)
            {
                parts.push(base);
            }
        } else if !same_anywhere(callee) {
            // A function worked out from an expression, first (9.1).
            parts.push(callee);
        }
        for a in args {
            let span = (a.value.span.start, a.value.span.end);
            if !same_anywhere(&a.value) && !self.spawns.inout_args.contains(&span) {
                parts.push(&a.value);
            }
        }
        for p in parts {
            self.spawns.parts.insert((p.span.start, p.span.end));
        }
    }

    /// `x.timeout(d)` on a call `x` that is no built-in wait (spec 9.6):
    /// `(spawn x within d).wait()`, so `x` is checked as a spawned call,
    /// and it gives `T ! Error`. `inferred` is `x`'s type when it was
    /// worked out already. `None` when `x`'s value has a `timeout` method
    /// of its own, which it then calls.
    pub(crate) fn timed_call(
        &mut self,
        x: &Expr,
        inferred: Option<Ty>,
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        let t = match inferred {
            Some(t) => t,
            None => {
                self.copies.push((x.span.start, "task"));
                self.own_thread.push(false);
                let outer_loops = std::mem::take(&mut self.loops);
                let t = self.infer(x, None);
                self.loops = outer_loops;
                self.copies.pop();
                self.own_thread.pop();
                t
            }
        };
        let ok = match t {
            Ty::Result(ok, _) => *ok,
            t => t,
        };
        if self.has_own_timeout(&ok) {
            return None;
        }
        self.spawns.timed.insert((x.span.start, x.span.end));
        self.timeout_arg(args, span);
        // It waits for its task (spec 6.2).
        self.no_wait_in_update(span, "`.timeout` on a call");
        self.refuse_timed_change(x);
        self.note_spawn_parts(x);
        Some(Ty::Result(Box::new(ok), Box::new(self.error_ty())))
    }

    /// Whether values of type `t` have a method named `timeout`.
    fn has_own_timeout(&self, t: &Ty) -> bool {
        let has = |m: Option<&std::collections::HashMap<String, crate::checker::FnSig>>| {
            m.is_some_and(|m| m.contains_key("timeout"))
        };
        match self.inf.resolve(t) {
            Ty::Adt(def, _) => has(self.methods.get(&def)),
            Ty::Param(p) => {
                (self.bounds.get(&p)).is_some_and(|bs| bs.iter().any(|b| has(self.methods.get(b))))
            }
            Ty::Prim(p) => has(self.ext_methods.get(p.name())),
            r => self.collection_ext(&r, "timeout").is_some(),
        }
    }

    /// A call given a time limit runs as a task, which changes only its
    /// own copy (spec 9.6): one that changes a place is refused.
    fn refuse_timed_change(&mut self, x: &Expr) {
        let ExprKind::Call { callee, args, .. } = &x.kind else {
            return;
        };
        let inout = args
            .iter()
            .find(|a| (self.spawns.inout_args).contains(&(a.value.span.start, a.value.span.end)))
            .map(|a| a.value.span);
        let changed = inout.or(match &callee.kind {
            ExprKind::Field { base, name, .. }
                if self.changes_receiver(base, &name.name)
                    || (self.spawns.inout_args).contains(&(base.span.start, base.span.end)) =>
            {
                Some(base.span)
            }
            _ => None,
        });
        if let Some(at) = changed {
            self.error(
                at,
                Code::CannotChange,
                "a call given a time limit runs as a task, which changes only its own copy: `.timeout` can't be given a call that changes a place (an `inout` argument, or the list, dict or set a changing method is called on). Give the value back instead (spec 9.6)",
            );
        }
    }

    /// Whether `base.name(…)` is a built-in method that changes `base` in
    /// place (spec 2.2): it is a place, not a value.
    fn changes_receiver(&self, base: &Expr, name: &str) -> bool {
        let span = base.span;
        let ty = self.expr_types.iter().rev().find(|(s, _)| *s == span);
        ty.is_some_and(|(_, t)| crate::catalog::changes_in_place(&self.inf.resolve(t), name))
    }
}

/// Whether `e` gives the same value wherever it is worked out: a name, a
/// literal or a lambda.
fn same_anywhere(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Str(parts) => parts.iter().all(|p| matches!(p, StrPart::Text(_))),
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Char(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::Infinity
        | ExprKind::Name(_)
        | ExprKind::SelfValue
        | ExprKind::It
        | ExprKind::Lambda { .. }
        | ExprKind::DotLambda(_) => true,
        _ => false,
    }
}

/// Whether `e` is `a.b`, or a longer path of fields, on a name or `self`:
/// reading it can't fail or change anything.
fn field_path(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Field {
            base,
            optional: false,
            ..
        } => matches!(base.kind, ExprKind::Name(_) | ExprKind::SelfValue) || field_path(base),
        _ => false,
    }
}
