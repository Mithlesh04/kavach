// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `Tasks` stays in the task that made it (spec 9.2, decision 0320): a
//! value that is or holds one can't go into another task, so a task can
//! never keep its own owner alive. Refused: such a value used inside a
//! spawned expression, a call given a time limit (9.6), or a lambda
//! given to `parallel_map` or `time.after`, when it comes from outside
//! it; one given to a task as a part of its call worked out at the spawn
//! (9.1); a task or a timed call that gives one; an agent's event that
//! takes or gives one (8.8); and a `Shared` or a channel made to hold
//! one. A module constant can't hold one either (`module_consts.rs`).

use crate::checker::{Checker, Shape};
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashSet;

const WHY: &str = "which stays in the task that made it (spec 9.2)";

impl Checker<'_> {
    /// Whether a value of type `t` is or holds a `Tasks`.
    pub(crate) fn holds_tasks(&self, t: &Ty) -> bool {
        self.tasks_in(t, &mut HashSet::new())
    }

    fn tasks_in(&self, t: &Ty, seen: &mut HashSet<DefId>) -> bool {
        match self.inf.shallow(t) {
            Ty::Builtin("Tasks", _) => true,
            Ty::Adt(def, args) => {
                if args.iter().any(|t| self.tasks_in(t, &mut seen.clone())) {
                    return true;
                }
                if !seen.insert(def) {
                    return false;
                }
                match self.types.get(&def).map(|t| &t.shape) {
                    Some(Shape::Record(fields)) => {
                        self.any_tasks(fields.iter().map(|f| &f.ty), seen)
                    }
                    Some(Shape::Union(variants)) => {
                        let fields = variants.iter().flat_map(|v| &v.fields);
                        self.any_tasks(fields.map(|f| &f.ty), seen)
                    }
                    _ => false,
                }
            }
            Ty::Builtin(_, ts) | Ty::Tuple(ts) | Ty::Union(ts) => self.any_tasks(&ts, seen),
            Ty::List(t) | Ty::Optional(t) | Ty::Set(t) | Ty::Sized(t, ..) | Ty::Frozen(t, ..) => {
                self.tasks_in(&t, seen)
            }
            Ty::Map(k, v) | Ty::Result(k, v) => self.any_tasks([&*k, &*v], seen),
            Ty::Anon(fields, _) => self.any_tasks(fields.iter().map(|(_, t)| t), seen),
            _ => false,
        }
    }

    fn any_tasks<'t>(
        &self,
        ts: impl IntoIterator<Item = &'t Ty>,
        seen: &mut HashSet<DefId>,
    ) -> bool {
        ts.into_iter().any(|t| self.tasks_in(t, seen))
    }

    pub(crate) fn check_owned_tasks(&mut self, file: &File) {
        self.events_hold_no_tasks(file);
        let made = (self.expr_types.iter())
            .any(|(_, t)| matches!(self.inf.resolve(t), Ty::Builtin("Tasks", _)));
        if !made {
            return;
        }
        let mut walk = Walk {
            c: self,
            bodies: Vec::new(),
            found: Vec::new(),
        };
        walk_file(&mut walk, &mut file.clone());
        for (span, message) in std::mem::take(&mut walk.found) {
            self.error(span, Code::WrongPlace, message);
        }
    }
}

impl Checker<'_> {
    /// An agent's event runs in the agent's own task (spec 8.8), so what
    /// it is sent and what it gives back can't hold a `Tasks`.
    fn events_hold_no_tasks(&mut self, file: &File) {
        let mut found = Vec::new();
        for item in &file.items {
            let ItemKind::Agent(a) = &item.kind else {
                continue;
            };
            let Some(sigs) = (self.decl.get(&a.name.span.start)).and_then(|d| self.methods.get(d))
            else {
                continue;
            };
            for m in &a.members {
                let AgentMember::On(f) = m else {
                    continue;
                };
                let Some(sig) = sigs.get(&f.name.name) else {
                    continue;
                };
                let params = f.params.iter().zip(&sig.params);
                let mut held: Vec<Span> = (params.filter(|(_, p)| self.holds_tasks(&p.ty)))
                    .map(|(p, _)| p.ty.as_ref().map_or(p.name.span, |t| t.span))
                    .collect();
                if let Some(ret) = f.ret.as_ref().filter(|_| self.holds_tasks(&sig.ret)) {
                    held.push(ret.span);
                }
                found.extend(held);
            }
        }
        for span in found {
            let text = format!(
                "an agent's event can't carry a value that holds a `Tasks`, {WHY}: the agent runs its events in a task of its own"
            );
            self.error(span, Code::WrongPlace, text);
        }
    }
}

struct Walk<'c, 'r> {
    c: &'c Checker<'r>,
    /// The code around what is visited that runs in another task:
    /// spawned expressions and the lambdas `parallel_map` and
    /// `time.after` run, innermost last.
    bodies: Vec<Span>,
    found: Vec<(Span, String)>,
}

impl Walk<'_, '_> {
    fn holds(&self, e: &Expr) -> bool {
        (self.c.type_at(e.span)).is_some_and(|t| self.c.holds_tasks(&self.c.inf.resolve(&t)))
    }

    /// A variable or `self` at the root of path `e` (`app.window.size`),
    /// if it comes from outside the innermost task: what such a path reads
    /// goes into the task. Gives whether `e` was such a path.
    fn path(&mut self, e: &Expr) -> bool {
        let Some(&body) = self.bodies.last() else {
            return false;
        };
        let mut root = e;
        while let ExprKind::Field { base, .. } = &root.kind {
            root = base;
        }
        let (outside, name) = match &root.kind {
            ExprKind::SelfValue => (true, "self".to_string()),
            ExprKind::Name(id) => {
                let Some(&def) = self.c.res.uses.get(&id.span.start) else {
                    return false;
                };
                let d = &self.c.res.defs[def];
                if !matches!(d.kind, DefKind::Param | DefKind::Local { .. }) {
                    return false;
                }
                let inside = d
                    .span
                    .is_some_and(|s| s.start >= body.start && s.end <= body.end);
                (!inside, id.name.clone())
            }
            _ => return false,
        };
        if outside && self.holds(e) {
            let what = if std::ptr::eq(root, e) {
                format!("`{name}`")
            } else {
                format!("`{}`, of `{name}`,", crate::number_advice::text(e))
            };
            self.found.push((
                e.span,
                format!("{what} holds a `Tasks`, {WHY}, so a task can't use it: give the task only what it works on"),
            ));
        }
        true
    }

    /// `spawn x`: a part of its call worked out at the spawn is the
    /// spawner's code, and its value goes into the task; the rest is the
    /// task's.
    fn spawned(&mut self, e: &mut Expr) {
        if let Some(Ty::Builtin("Task", of)) =
            self.c.type_at(e.span).map(|t| self.c.inf.resolve(&t))
            && of.iter().any(|t| self.c.holds_tasks(t))
        {
            self.found.push((
                e.span,
                format!("this task gives a value that holds a `Tasks`, {WHY}: make the `Tasks` where it is kept"),
            ));
        }
        let ExprKind::Spawn(_, x, within) = &mut e.kind else {
            return;
        };
        if let Some(d) = within {
            self.expr(d);
        }
        self.bodies.push(x.span);
        self.expr(x);
        self.bodies.pop();
    }

    /// `xs.parallel_map(f)` and `time.after(d, f)`: `f` runs in a task.
    fn runs_lambdas(&self, callee: &Expr) -> bool {
        match &callee.kind {
            ExprKind::Field { base, name, .. } => {
                name.name == "parallel_map"
                    || (name.name == "after"
                        && matches!(&base.kind, ExprKind::Name(m) if m.name == "time"))
            }
            _ => false,
        }
    }

    /// `Shared(v)` and `Channel<T>(…)` at `span`, made to hold a `Tasks`.
    fn made(&mut self, span: Span, callee: &Expr) {
        let ExprKind::Name(id) = &callee.kind else {
            return;
        };
        let what = match id.name.as_str() {
            "Shared" => "a `Shared`",
            "Channel" => "a channel",
            _ => return,
        };
        let held =
            (self.c.type_at(span)).is_some_and(|t| self.c.holds_tasks(&self.c.inf.resolve(&t)));
        if held {
            self.found.push((
                span,
                format!("{what} can't hold a `Tasks`, {WHY}: other tasks would use it"),
            ));
        }
    }

    /// A call: a method's receiver is a path of its own (`app.run()` in
    /// a task gives it `app`), and the lambdas `parallel_map` and
    /// `time.after` take run in tasks.
    fn call(&mut self, e: &mut Expr) {
        let span = e.span;
        let ExprKind::Call { callee, args, .. } = &mut e.kind else {
            return;
        };
        self.made(span, callee);
        let lambdas = self.runs_lambdas(callee);
        // `x.timeout(d)` runs the call `x` as a spawned task (9.6).
        if let ExprKind::Field { base, .. } = &mut callee.kind
            && (self.c.spawns.timed).contains(&(base.span.start, base.span.end))
        {
            let gives = self
                .c
                .type_at(base.span)
                .map(|t| match self.c.inf.resolve(&t) {
                    Ty::Result(ok, _) => *ok,
                    t => t,
                });
            if gives.is_some_and(|t| self.c.holds_tasks(&t)) {
                self.found.push((
                    base.span,
                    format!("this call gives a value that holds a `Tasks`, {WHY}, so it can't be given a time limit, which runs it as a task"),
                ));
            }
            self.bodies.push(base.span);
            self.expr(base);
            self.bodies.pop();
            for a in args {
                self.expr(&mut a.value);
            }
            return;
        }
        match &mut callee.kind {
            ExprKind::Field { base, .. } => {
                if !self.path(base) {
                    self.expr(base);
                }
            }
            _ => self.expr(callee),
        }
        for a in args {
            let lambda = lambdas && matches!(a.value.kind, ExprKind::Lambda { .. });
            if lambda {
                self.bodies.push(a.value.span);
            }
            self.expr(&mut a.value);
            if lambda {
                self.bodies.pop();
            }
        }
    }

    /// `e`, which is not a part of a spawned call.
    fn plain(&mut self, e: &mut Expr) {
        let (spawn, call) = match &e.kind {
            ExprKind::Spawn(..) => (true, false),
            ExprKind::Call { .. } => (false, true),
            ExprKind::Name(_) | ExprKind::SelfValue | ExprKind::Field { .. } if self.path(e) => {
                return;
            }
            _ => (false, false),
        };
        match (spawn, call) {
            (true, _) => self.spawned(e),
            (_, true) => self.call(e),
            _ => walk_expr(self, e),
        }
    }
}

impl VisitMut for Walk<'_, '_> {
    fn expr(&mut self, e: &mut Expr) {
        // A part of a spawned call (9.1): the spawner's code, whose value
        // goes into the task.
        if !self.bodies.is_empty() && (self.c.spawns.parts).contains(&(e.span.start, e.span.end)) {
            if self.holds(e) {
                self.found.push((
                    e.span,
                    format!("this value holds a `Tasks`, {WHY}, so it can't be given to a task"),
                ));
            }
            let inner = self.bodies.pop();
            self.plain(e);
            self.bodies.extend(inner);
            return;
        }
        self.plain(e);
    }
}
