// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A module constant that hides state (spec 1.13): `module_consts.rs`
//! refuses a `Shared` its type shows. A function's type and an
//! interface's don't show what a value of them keeps, so this follows
//! how the constant is made: the functions its value calls, and the
//! lambdas there that keep a variable holding state.

use crate::capabilities::Need;
use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr, walk_item, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

/// What a function does that a constant made by it may hide.
#[derive(PartialEq)]
enum Does {
    /// A lambda keeps a variable that holds state.
    Keeps(String),
    /// A lambda keeps a variable of a type parameter's type.
    KeepsAny,
    /// Makes state: `Shared(…)`, `Channel<T>(…)`, `spawn`.
    Makes(String),
    /// Makes a record or a union that holds state.
    Fills(String),
}

/// Expressions, by where they start and end.
type Spans = HashSet<(u32, u32)>;

/// How a lambda is used where it is written.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// Given to a built-in method, which calls it and keeps nothing.
    Called,
    /// Given to a function, or named: it may be called, and kept.
    Either,
    /// Only kept: what it does, it does later.
    Later,
}

struct Finds<'c, 'r> {
    c: &'c Checker<'r>,
    /// The calls of functions and methods the program writes.
    calls: Spans,
    /// The enclosing lambdas.
    lambdas: Vec<(Span, Use)>,
    /// The values given to a call, or named by a statement.
    uses: HashMap<(u32, u32), Use>,
    /// Calls that run later, and functions named but not called.
    idle: Spans,
    found: Vec<(u32, Does)>,
}

impl Finds<'_, '_> {
    /// Whether the code here runs only when a lambda is called later.
    fn later(&self) -> bool {
        self.lambdas.iter().any(|(_, u)| *u == Use::Later)
    }

    /// A variable of type `ty` made at `from` is read at `at`: each
    /// lambda between the two keeps it.
    fn read(&mut self, at: u32, from: u32, ty: &Ty) {
        let inside = |l: &Span| l.start <= from && from < l.end;
        // Made when the lambda is called: each call has its own.
        if (self.lambdas.iter()).any(|(l, u)| *u == Use::Later && inside(l))
            || !(self.lambdas.iter()).any(|(l, u)| *u != Use::Called && !inside(l))
        {
            return;
        }
        let ty = self.c.inf.resolve(ty);
        if let Some(what) = self.c.held_state(&ty, &mut HashSet::new()) {
            self.found.push((at, Does::Keeps(what)));
        } else if self.c.hides(&ty, true, &mut HashSet::new()) == Some(Hides::Any) {
            self.found.push((at, Does::KeepsAny));
        }
    }

    /// A call: what its arguments are used for, and the state it makes.
    fn call(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let here = (e.span.start, e.span.end);
        let built_in = matches!(callee.kind, ExprKind::Field { .. }) && !self.calls.contains(&here);
        let makes_value = match &callee.kind {
            ExprKind::Name(id) => (self.c.res.uses.get(&id.span.start)).is_some_and(|&d| {
                let kind = &self.c.res.defs[d].kind;
                matches!(kind, DefKind::Type | DefKind::Variant { .. })
            }),
            _ => false,
        };
        if !makes_value {
            let how = if built_in { Use::Called } else { Use::Either };
            let spans = args.iter().map(|a| (a.value.span.start, a.value.span.end));
            self.uses.extend(spans.map(|s| (s, how)));
        }
        if self.later() {
            self.idle.insert(here);
            return;
        }
        let ty = self.c.type_at(e.span).map(|t| self.c.inf.resolve(&t));
        if let Some(ty) = ty
            && let Some(what) = self.c.held_state(&ty, &mut HashSet::new())
        {
            self.found.push(match ty {
                Ty::Adt(..) => (here.0, Does::Fills(what)),
                _ => (here.0, Does::Makes(what)),
            });
        }
    }

    fn name(&mut self, e: &Expr, id: &Ident) {
        let here = (e.span.start, e.span.end);
        let Some(&d) = self.c.res.uses.get(&id.span.start) else {
            return;
        };
        match &self.c.res.defs[d].kind {
            DefKind::Fn if self.later() || !self.uses.contains_key(&here) => {
                self.idle.insert(here);
            }
            DefKind::Param | DefKind::Local { .. } if !self.c.res.module_consts.contains(&d) => {
                if let (Some(ty), Some(from)) = (self.c.locals.get(&d), self.c.res.defs[d].span) {
                    self.read(here.0, from.start, &ty.clone());
                }
            }
            _ => {}
        }
    }
}

impl VisitMut for Finds<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Let { value, .. } = &s.kind {
            let here = (value.span.start, value.span.end);
            self.uses.insert(here, Use::Either);
        }
        walk_stmt(self, s);
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Call { callee, args, .. } => self.call(e, callee, args),
            ExprKind::Spawn(..) if !self.later() => {
                self.found
                    .push((e.span.start, Does::Makes("a task".into())));
            }
            ExprKind::Name(id) => self.name(e, id),
            ExprKind::SelfValue => {
                if let Some(ty) = self.c.type_at(e.span) {
                    self.read(e.span.start, 0, &ty);
                }
            }
            _ => {}
        }
        let lambda = matches!(e.kind, ExprKind::Lambda { .. } | ExprKind::DotLambda(_));
        if lambda {
            let how = self.uses.get(&(e.span.start, e.span.end));
            self.lambdas
                .push((e.span, how.copied().unwrap_or(Use::Later)));
        }
        walk_expr(self, e);
        if lambda {
            self.lambdas.pop();
        }
    }
}

/// What a type doesn't show of its values.
#[derive(Clone, Copy, PartialEq)]
enum Hides {
    /// A function: what it keeps.
    Function,
    /// An interface or `Unknown`: the value itself.
    Value,
    /// A type parameter: anything.
    Any,
}

impl Checker<'_> {
    /// Refuses each module constant that keeps state its type hides.
    pub(crate) fn check_const_state(&mut self, file: &mut File) {
        let mut consts: Vec<(DefId, Hides)> = (self.res.module_consts.iter())
            .filter_map(|&d| {
                let ty = self.inf.resolve(self.locals.get(&d)?);
                Some((d, self.hides(&ty, false, &mut HashSet::new())?))
            })
            .collect();
        if consts.is_empty() {
            return;
        }
        consts.sort_unstable_by_key(|(d, _)| *d);
        let (does, idle) = self.what_functions_do(file);
        for (def, hides) in consts {
            let reached = self.reached_from(def, &idle);
            let all = || {
                (does.iter())
                    .filter(|(f, _)| reached.contains(f))
                    .map(|(_, d)| d)
            };
            let made = || {
                all().find_map(|d| match d {
                    Does::Makes(w) | Does::Fills(w) => Some(w.clone()),
                    _ => None,
                })
            };
            let kept = all().find_map(|d| match d {
                Does::Keeps(w) => Some(w.clone()),
                Does::KeepsAny => made(),
                Does::Fills(w) if hides == Hides::Value => Some(w.clone()),
                _ => None,
            });
            if let Some(what) = kept {
                self.refuse_hidden_state(def, hides, &what);
            }
        }
    }

    fn refuse_hidden_state(&mut self, def: DefId, hides: Hides, what: &str) {
        let Some(span) = self.res.defs[def].span else {
            return;
        };
        let holder = match hides {
            Hides::Function => "a function that keeps",
            _ => "a value that may keep",
        };
        let instead = match self.script_candidates.contains(&def) {
            true => "declare it with `let`",
            false => "create it in `main`",
        };
        let name = &self.res.defs[def].name;
        self.error(
            span,
            Code::WrongPlace,
            format!("`{name}` is a module constant, one value for the whole program, so it can't hold {holder} {what} (spec 1.13): {instead} and pass it to the functions that use it"),
        );
    }

    /// Constant `def` and the functions working its value out may call:
    /// all but those in `idle`.
    fn reached_from(&self, def: DefId, idle: &Spans) -> HashSet<DefId> {
        let mut reached = HashSet::from([def]);
        let mut todo = vec![def];
        while let Some(f) = todo.pop() {
            for n in self.needs.get(&f).into_iter().flatten() {
                if let Need::Fn(g) = n.need
                    && !idle.contains(&(n.span.start, n.span.end))
                    && reached.insert(g)
                {
                    todo.push(g);
                }
            }
        }
        reached
    }

    /// What each function and module constant of `file` does, and the
    /// calls in it that don't run when it does.
    fn what_functions_do(&self, file: &mut File) -> (Vec<(DefId, Does)>, Spans) {
        let mut owners: Vec<(u32, DefId)> = (self.decl.iter())
            .filter(|(_, d)| {
                self.res.defs[**d].kind == DefKind::Fn || self.res.module_consts.contains(d)
            })
            .map(|(at, d)| (*at, *d))
            .collect();
        owners.sort_unstable();
        let calls = (self.needs.values().flatten())
            .filter(|n| matches!(n.need, Need::Fn(_)))
            .map(|n| (n.span.start, n.span.end))
            .collect();
        let mut finds = Finds {
            c: self,
            calls,
            lambdas: Vec::new(),
            uses: HashMap::new(),
            idle: HashSet::new(),
            found: Vec::new(),
        };
        let mut out = Vec::new();
        for item in &mut file.items {
            let start = item.span.start;
            match &mut item.kind {
                // The constant's own value: a lambda there is only kept.
                ItemKind::Stmt(Stmt {
                    kind: StmtKind::Let { value, .. },
                    ..
                }) => finds.expr(value),
                _ => walk_item(&mut finds, item),
            }
            for (at, does) in finds.found.drain(..) {
                // The function it is in: the last name before it.
                let i = owners.partition_point(|(s, _)| *s <= at);
                let owner = i.checked_sub(1).map(|i| owners[i]);
                if let Some((_, f)) = owner.filter(|(s, _)| *s >= start) {
                    out.push((f, does));
                }
            }
        }
        (out, finds.idle)
    }

    /// What type `t` doesn't show of its values, if anything: the worst
    /// of its parts. A type parameter counts only with `params`.
    fn hides(&self, t: &Ty, params: bool, seen: &mut HashSet<DefId>) -> Option<Hides> {
        let mut parts: Vec<Ty> = Vec::new();
        match self.inf.shallow(t) {
            Ty::Fn(..) => return Some(Hides::Function),
            Ty::Param(_) if params => return Some(Hides::Any),
            t if t.is_unknown() => return Some(Hides::Value),
            Ty::Adt(def, args) => {
                if self.res.defs[def].kind == DefKind::Interface {
                    return Some(Hides::Value);
                }
                parts.extend(args);
                if seen.insert(def) {
                    match self.types.get(&def).map(|t| &t.shape) {
                        Some(crate::decl_info::Shape::Record(fs)) => {
                            parts.extend(fs.iter().map(|f| f.ty.clone()))
                        }
                        Some(crate::decl_info::Shape::Union(vs)) => {
                            let fields = vs.iter().flat_map(|v| &v.fields);
                            parts.extend(fields.map(|f| f.ty.clone()))
                        }
                        _ => {}
                    }
                }
            }
            Ty::Builtin(_, ts) | Ty::Tuple(ts) | Ty::Union(ts) => parts.extend(ts),
            Ty::List(t) | Ty::Optional(t) | Ty::Set(t) => parts.push(*t),
            Ty::Sized(t, ..) | Ty::Frozen(t, ..) => parts.push(*t),
            Ty::Map(k, v) | Ty::Result(k, v) => parts.extend([*k, *v]),
            Ty::Anon(fields, _) => parts.extend(fields.into_iter().map(|(_, t)| t)),
            _ => {}
        }
        let all: Vec<Hides> = (parts.iter())
            .filter_map(|t| self.hides(t, params, seen))
            .collect();
        let worst = |h: Hides| all.contains(&h).then_some(h);
        (worst(Hides::Any).or(worst(Hides::Value))).or(worst(Hides::Function))
    }
}
