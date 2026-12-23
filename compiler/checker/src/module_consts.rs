// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Module constants (spec 1.13): `const count = 10` at the top level of a
//! file, read by every function of its module. Each is checked before the
//! functions, as a function of its own, so what it needs is known, and it
//! may need no capability: it is worked out before `main` starts. In a
//! script (an entry file with no `fn main`), one that uses a capability
//! or `try` stays a statement of `main` instead, as 1.3 has it.

use crate::checker::{Checker, Shape};
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Code, Expr, ExprKind, File, Ident, ItemKind, Stmt, StmtKind};
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// A stream is read once (spec 2.22), and a constant as often as it is
/// named.
const STREAM: &str = "a stream, which is read once";

/// Finds a `try` in a constant's value.
struct FindsTry(bool);

impl VisitMut for FindsTry {
    fn expr(&mut self, e: &mut Expr) {
        self.0 |= matches!(e.kind, ExprKind::Try { .. });
        walk_expr(self, e);
    }
}

/// Finds the module constants a constant's value reads as it is worked
/// out, and with `lambdas` those its lambdas read too.
struct ReadsConsts<'r> {
    lambdas: bool,
    consts: &'r HashSet<DefId>,
    uses: &'r HashMap<u32, DefId>,
    at: Vec<(Ident, DefId)>,
}

impl VisitMut for ReadsConsts<'_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) if !self.lambdas => return,
            ExprKind::Name(id) => {
                if let Some(d) = (self.uses.get(&id.span.start)).filter(|d| self.consts.contains(d))
                {
                    self.at.push((id.clone(), *d));
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}

impl Checker<'_> {
    /// Checks each module constant of `file`, after those it names.
    pub(crate) fn check_module_consts(&mut self, file: &File) {
        let script = !file.items.iter().any(|i| {
            matches!(&i.kind, ItemKind::Fn(f) if f.name.name == "main"
                && self.res.module_at(f.name.span.start) == 0)
        });
        for (def, s) in self.named_first(file) {
            // A script's constant is checked as `main`'s code is: it may
            // pass errors on with `try`.
            let in_script = script && self.res.module_at(s.span.start) == 0;
            let errors = in_script.then(crate::items::error_ty);
            if in_script {
                self.script_candidates.insert(def);
                if let StmtKind::Let { value, .. } = &s.kind {
                    let mut finds = FindsTry(false);
                    finds.expr(&mut value.clone());
                    if finds.0 {
                        self.script_consts.insert(def);
                    }
                }
            }
            if let StmtKind::Let { value, .. } = &s.kind {
                self.refuse_later_consts(def, value);
            }
            let outer = self.current_fn.replace(def);
            self.with_ctx("a module constant", Ty::Unit, errors, None, |c| c.stmt(s));
            self.current_fn = outer;
            self.refuse_held_state(def, in_script);
        }
    }

    /// The module constants of `file`, each after those its value names.
    /// A lambda may name one written below it (spec 1.13), whose type must
    /// be known to check the lambda: `const f = (n: Int) => n + fee`.
    fn named_first<'f>(&self, file: &'f File) -> Vec<(DefId, &'f Stmt)> {
        let consts: Vec<(DefId, &Stmt)> = (file.items.iter())
            .filter_map(|i| match &i.kind {
                ItemKind::Stmt(s) => self.module_const_def(s).map(|d| (d, s)),
                _ => None,
            })
            .collect();
        let at: HashMap<DefId, usize> = (consts.iter().enumerate())
            .map(|(i, (d, _))| (*d, i))
            .collect();
        let mut order = Vec::new();
        let mut seen = HashSet::new();
        // The last first, as each is taken off the end.
        let mut todo: Vec<(usize, bool)> = (0..consts.len()).rev().map(|i| (i, false)).collect();
        while let Some((i, named)) = todo.pop() {
            if named {
                order.push(i);
                continue;
            }
            if !seen.insert(i) {
                continue;
            }
            todo.push((i, true));
            if let StmtKind::Let { value, .. } = &consts[i].1.kind {
                let found = self.consts_read(value, true);
                let below = found.iter().filter_map(|(_, d)| at.get(d));
                todo.extend(below.rev().map(|&b| (b, false)));
            }
        }
        order.into_iter().map(|i| consts[i]).collect()
    }

    /// The module constants `value` names; those only its lambdas name
    /// with `lambdas`.
    fn consts_read(&self, value: &Expr, lambdas: bool) -> Vec<(Ident, DefId)> {
        let mut found = ReadsConsts {
            lambdas,
            consts: &self.res.module_consts,
            uses: &self.res.uses,
            at: Vec::new(),
        };
        found.expr(&mut value.clone());
        found.at
    }

    /// A constant's value reads only constants written before it, as they
    /// are worked out in that order (spec 1.13). A lambda in it reads
    /// them when it is called, so it may name any.
    fn refuse_later_consts(&mut self, def: DefId, value: &Expr) {
        let Some(own) = self.res.defs[def].span else {
            return;
        };
        for (id, read) in self.consts_read(value, false) {
            let later = (self.res.defs[read].span).is_some_and(|s| {
                s.start >= own.start && self.res.module_at(s.start) == self.res.module_at(own.start)
            });
            if later {
                let name = &id.name;
                let message = match read == def {
                    true => format!(
                        "`{name}` isn't defined yet: its own value can't read it (spec 1.13)"
                    ),
                    false => format!(
                        "`{name}` isn't defined yet: module constants are worked out in the order they are written, so move it above `{}` (spec 1.13)",
                        self.res.defs[def].name
                    ),
                };
                self.error(id.span, Code::UnknownName, message);
            }
        }
    }

    /// A module constant is one value for the whole program, so it can't
    /// hold state that lives or changes: a `Shared`, a task, a channel, a
    /// stream or a value of a type that implements `Drop` (spec 1.13). A function is
    /// fine when it keeps none (`const_state.rs`).
    fn refuse_held_state(&mut self, def: DefId, in_script: bool) {
        let Some(ty) = self.locals.get(&def).map(|t| self.inf.resolve(t)) else {
            return;
        };
        let Some(what) = self.held_state(&ty, &mut HashSet::new()) else {
            return;
        };
        // A script's statement may open a stream with `try` (spec 1.3).
        if what == STREAM && self.script_consts.contains(&def) {
            return;
        }
        let Some(span) = self.res.defs[def].span else {
            return;
        };
        let name = &self.res.defs[def].name;
        let instead = match in_script {
            true => "declare it with `let`",
            false => "create it in `main`",
        };
        self.error(
            span,
            Code::WrongPlace,
            format!("`{name}` is a module constant, one value for the whole program, so it can't hold {what} (spec 1.13): {instead} and pass it to the functions that use it"),
        );
    }

    /// What in a value of type `t` a module constant can't hold, if any.
    pub(crate) fn held_state(&self, t: &Ty, seen: &mut HashSet<DefId>) -> Option<String> {
        match self.inf.shallow(t) {
            Ty::Builtin("Shared", _) => Some("a `Shared`".into()),
            Ty::Builtin("Task", _) => Some("a task".into()),
            Ty::Builtin("Tasks", _) => Some("a `Tasks`".into()),
            Ty::Builtin("Sender" | "Receiver", _) => Some("a channel".into()),
            Ty::Builtin("Stream", _) => Some(STREAM.into()),
            Ty::Adt(def, _) if self.implements_drop(def) => Some(format!(
                "a `{}`, which implements `Drop`",
                self.res.defs[def].name
            )),
            Ty::Adt(def, args) => {
                if let Some(w) = self.held_in(&args, seen) {
                    return Some(w);
                }
                if !seen.insert(def) {
                    return None;
                }
                match self.types.get(&def).map(|t| &t.shape) {
                    Some(Shape::Record(fields)) => self.held_in(fields.iter().map(|f| &f.ty), seen),
                    Some(Shape::Union(variants)) => {
                        let fields = variants.iter().flat_map(|v| &v.fields);
                        self.held_in(fields.map(|f| &f.ty), seen)
                    }
                    _ => None,
                }
            }
            Ty::Builtin(_, ts) | Ty::Tuple(ts) | Ty::Union(ts) => self.held_in(&ts, seen),
            Ty::List(t) | Ty::Optional(t) | Ty::Set(t) => self.held_state(&t, seen),
            Ty::Sized(t, ..) | Ty::Frozen(t, ..) => self.held_state(&t, seen),
            Ty::Map(k, v) | Ty::Result(k, v) => self.held_in([&*k, &*v], seen),
            Ty::Anon(fields, _) => self.held_in(fields.iter().map(|(_, t)| t), seen),
            _ => None,
        }
    }

    /// The first thing a module constant can't hold, in any of `ts`.
    fn held_in<'t>(
        &self,
        ts: impl IntoIterator<Item = &'t Ty>,
        seen: &mut HashSet<DefId>,
    ) -> Option<String> {
        ts.into_iter().find_map(|t| self.held_state(t, seen))
    }

    /// The definition of module constant `s`, or `None` for any other
    /// top-level statement.
    pub(crate) fn module_const_def(&self, s: &Stmt) -> Option<DefId> {
        let id = kavach_resolver::module_const(s)?;
        let def = *self.decl.get(&id.span.start)?;
        self.res.module_consts.contains(&def).then_some(def)
    }

    /// After capabilities are known: each module constant that uses one
    /// is a script's statement, or an error; and a script's statement is
    /// read by no function.
    pub(crate) fn settle_module_consts(
        &mut self,
        file: &File,
        caps: &dyn Fn(DefId) -> Option<String>,
    ) {
        let mut consts: Vec<DefId> = self.res.module_consts.iter().copied().collect();
        consts.sort_unstable();
        for d in consts {
            let Some(first) = caps(d) else {
                continue;
            };
            if self.script_candidates.contains(&d) {
                self.script_consts.insert(d);
                continue;
            }
            if let Some(span) = self.res.defs[d].span {
                let name = &self.res.defs[d].name;
                self.error(
                    span,
                    Code::Capability, format!("`{name}` is a module constant, worked out before `main` starts, so it can't use a capability, and this uses `{first}` (spec 1.13): declare it with `let`, or work it out in `main`"),
                );
            }
        }
        let fns: Vec<(u32, u32)> = (file.items.iter())
            .filter(|i| matches!(i.kind, ItemKind::Fn(_)))
            .map(|i| (i.span.start, i.span.end))
            .collect();
        let mut late: Vec<(u32, DefId)> = (self.res.uses.iter())
            .filter(|(at, d)| {
                self.script_consts.contains(d) && fns.iter().any(|&(s, e)| **at >= s && **at < e)
            })
            .map(|(at, d)| (*at, *d))
            .collect();
        late.sort_unstable();
        for (at, d) in late {
            let name = self.res.defs[d].name.clone();
            let span = kavach_ast::Span {
                start: at,
                end: at + name.len() as u32,
            };
            self.error(
                span,
                Code::Capability, format!("`{name}` is worked out by the script's own code, as it uses a capability or `try`, so a function can't read it (spec 1.13): pass it as an argument"),
            );
        }
    }
}
