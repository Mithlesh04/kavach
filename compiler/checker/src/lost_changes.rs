// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A change that is lost (spec 6.1): a `let` takes a copy out of a list,
//! dict or field, the copy is changed, and nothing reads it after that.
//! In JavaScript or Python the change would reach the list. A warning
//! that says how to change the value in its place.
//!
//! It never warns where the copy may still be read: later in the code,
//! anywhere in a loop around the change, in a lambda or a task, or by the
//! value's own `drop`.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_expr, walk_item, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};
use written::place;
pub(crate) use written::{piece, shown, whole, written};

mod written;

/// A variable set to a copy of what a place holds.
struct Copied {
    name: String,
    /// The place, `todos[0]`, or the call that finds the item,
    /// `todos.find(t => t.id == 2)`.
    from: Expr,
    /// Whether `?? default` follows it.
    default: bool,
    /// Where its declaration ends.
    declared: u32,
    changes: Vec<Change>,
    /// Where it is read.
    reads: Vec<u32>,
    /// Used where the order of the code doesn't say when: a lambda, a
    /// task; or set to another value, so it is no copy any more.
    unclear: bool,
}

/// A statement that changes the copy.
struct Change {
    span: Span,
    /// The outermost loop around it that the declaration is outside of.
    inside: Option<Span>,
    /// What it changes, `t.done`, and the code after it: ` = true`.
    target: Expr,
    rest: Option<String>,
}

impl Checker<'_> {
    /// Warns about each copy that is changed and never read again.
    pub(crate) fn check_lost_changes(&mut self, file: &File) {
        let mut walk = Walk {
            types: (self.expr_types.iter())
                .map(|(s, t)| ((s.start, s.end), t))
                .collect(),
            c: self,
            copies: HashMap::new(),
            consts: HashSet::new(),
            loops: Vec::new(),
            apart: Vec::new(),
        };
        for item in &file.items {
            // Warnings in a dependency are its authors' to fix.
            let module = &self.res.modules[self.res.module_at(item.span.start)];
            if !module.name.starts_with("std.") && module.package.is_empty() {
                walk_item(&mut walk, &mut item.clone());
            }
        }
        let (copies, consts) = (walk.copies, walk.consts);
        let mut lost: Vec<(Span, String)> = (copies.values())
            .filter_map(|c| Some((c.lost()?.target.span, self.lost_message(c, &consts)?)))
            .collect();
        // `first.lines` is frozen: that error says it all (spec 2.20).
        lost.retain(|(at, _)| {
            !(self.errors.iter()).any(|e| at.start < e.span.end && e.span.start < at.end)
        });
        lost.sort_by_key(|(span, _)| span.start);
        for (span, message) in lost {
            self.warn(span, Code::Check, &message);
        }
    }

    fn lost_message(&self, c: &Copied, consts: &HashSet<DefId>) -> Option<String> {
        let change = c.lost()?;
        let name = &c.name;
        let from = shown(&c.from);
        // The change, written on `place` instead of the copy.
        let there = |at: &str| {
            let rest = change.rest.as_deref().unwrap_or(" …");
            place(&change.target, at).map(|t| format!("{t}{rest}"))
        };
        let back = format!("put the copy back after it: `{from} = {name}`");
        let fix = match &c.from.kind {
            ExprKind::Call { callee, args, .. } => {
                let ExprKind::Field { base, name, .. } = &callee.kind else {
                    return None;
                };
                let xs = written(base)?;
                match name.name.as_str() {
                    "first" => format!("write `{}`", there(&format!("{xs}[0]"))?),
                    "last" => format!("write `{}`", there(&format!("{xs}[#1]"))?),
                    find => {
                        let test = args.first().and_then(|a| written(&a.value));
                        let test = test.unwrap_or_else(|| "…".to_string());
                        let index = find
                            .replace("find", "find_index")
                            .replace("index_last", "last_index");
                        format!(
                            "find its position, and change it there: `if let i = {xs}.{index}({test}) {{ {} }}`",
                            there(&format!("{xs}[i]"))?
                        )
                    }
                }
            }
            _ if c.default => back,
            _ => there(&from).map_or(back, |t| format!("write `{t}`")),
        };
        let root = root(&c.from);
        let fix = match &root.kind {
            // `self.items`: a method can't change `self` (spec 2.4).
            ExprKind::SelfValue => match &c.from.kind {
                ExprKind::Field { base, name: f, .. }
                    if matches!(base.kind, ExprKind::SelfValue) =>
                {
                    format!(
                        "give back a changed copy of `self` after it: `self with {{ {}: {name} }}`",
                        f.name
                    )
                }
                _ => format!("use `{name}` after it, or give it back"),
            },
            ExprKind::Name(id) => {
                let def = self.res.uses.get(&id.span.start)?;
                match self.res.defs[*def].kind {
                    DefKind::Local { mutable: true } => fix,
                    _ if consts.contains(def) => {
                        format!("declare `{}` with `let`, and {fix}", id.name)
                    }
                    _ => format!("use `{name}` after it, or give it back"),
                }
            }
            _ => return None,
        };
        Some(format!(
            "`{name}` is a copy of `{from}`, and nothing reads it after this change, so the change is lost: {fix} (spec 6.1)"
        ))
    }
}

impl Copied {
    /// The change nothing reads the copy after.
    fn lost(&self) -> Option<&Change> {
        let first = self.changes.first().filter(|_| !self.unclear)?;
        let read = |at: &u32| {
            *at >= first.span.end || (first.inside).is_some_and(|l| l.start <= *at && *at < l.end)
        };
        (!self.reads.iter().any(read)).then_some(first)
    }
}

/// The name a place starts at: `todos` of `todos[0].tags`, or of
/// `todos.find(…)`.
fn root(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Field { base, .. }
        | ExprKind::TupleField { base, .. }
        | ExprKind::Index { base, .. } => root(base),
        ExprKind::Call { callee, .. } => root(callee),
        _ => e,
    }
}

struct Walk<'c, 'r> {
    c: &'c Checker<'r>,
    types: HashMap<(u32, u32), &'c Ty>,
    copies: HashMap<DefId, Copied>,
    /// The names `const` declares, which `let` would let change.
    consts: HashSet<DefId>,
    /// The loops around the code being read, outermost first.
    loops: Vec<Span>,
    /// Where each lambda or task around it starts.
    apart: Vec<u32>,
}

impl Walk<'_, '_> {
    fn ty(&self, e: &Expr) -> Option<Ty> {
        let t = match &e.kind {
            ExprKind::Name(id) => {
                let def = self.c.res.uses.get(&id.span.start)?;
                self.c.locals.get(def)
            }
            _ => None,
        };
        let t = t.or_else(|| self.types.get(&(e.span.start, e.span.end)).copied())?;
        Some(self.c.inf.resolve(t))
    }

    /// Whether `e` is a place in a value: a variable, or `self`, then
    /// fields and items of lists and dicts. A `Ptr` or another handle on
    /// the way leads to what isn't a copy.
    fn in_value(&self, e: &Expr) -> bool {
        let (base, ok): (_, fn(&Ty) -> bool) = match &e.kind {
            ExprKind::Name(id) => {
                return (self.c.res.uses.get(&id.span.start)).is_some_and(|d| {
                    matches!(
                        self.c.res.defs[*d].kind,
                        DefKind::Local { .. } | DefKind::Param
                    )
                });
            }
            ExprKind::SelfValue => return true,
            ExprKind::Field {
                base,
                optional: false,
                ..
            } => (base, |t| matches!(t, Ty::Adt(..) | Ty::Anon(..))),
            ExprKind::TupleField { base, .. } => (base, |t| matches!(t, Ty::Tuple(_))),
            ExprKind::Index { base, index }
                if !matches!(index.kind, ExprKind::Part { .. } | ExprKind::Dims(_)) =>
            {
                (base, |t| {
                    matches!(t, Ty::List(_) | Ty::Map(..) | Ty::Prim(Prim::Bytes))
                })
            }
            _ => return false,
        };
        self.ty(base).is_some_and(|t| ok(&t)) && self.in_value(base)
    }

    /// What `value` copies out of a place, and whether a default follows.
    fn copied(&self, value: &Expr) -> Option<(Expr, bool)> {
        let (from, default) = match &value.kind {
            ExprKind::Binary(BinaryOp::Default, l, _) => (&**l, true),
            _ => (value, false),
        };
        let found = match &from.kind {
            ExprKind::Field { .. } | ExprKind::TupleField { .. } | ExprKind::Index { .. } => {
                self.in_value(from)
            }
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Field {
                    base,
                    name,
                    optional: false,
                } => {
                    matches!(name.name.as_str(), "find" | "find_last" | "first" | "last")
                        && matches!(self.ty(base), Some(Ty::List(_)))
                        && self.in_value(base)
                }
                _ => false,
            },
            _ => false,
        };
        found.then(|| (from.clone(), default))
    }

    /// Notes that `target`, a place in a copy, is changed by the
    /// statement at `span`. Whether it is one.
    fn changed(&mut self, target: &Expr, span: Span, rest: Option<String>) -> bool {
        let ExprKind::Name(id) = &root(target).kind else {
            return false;
        };
        let Some(def) = self.c.res.uses.get(&id.span.start) else {
            return false;
        };
        if !self.copies.contains_key(def) || !self.in_value(target) {
            return false;
        }
        self.keys(target);
        let Some(copy) = self.copies.get_mut(def) else {
            return false;
        };
        copy.unclear |= self.apart.iter().any(|at| *at > copy.declared);
        let inside = (self.loops.iter()).find(|l| l.start > copy.declared);
        copy.changes.push(Change {
            span,
            inside: inside.copied(),
            target: target.clone(),
            rest,
        });
        true
    }

    /// Reads the keys of a place: `i` of `t.rows[i]`.
    fn keys(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => self.keys(base),
            ExprKind::Index { base, index } => {
                self.keys(base);
                self.expr(&mut index.clone());
            }
            _ => {}
        }
    }
}

impl VisitMut for Walk<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        match &mut s.kind {
            StmtKind::Let {
                mutable,
                pattern,
                value,
                ..
            } => {
                let found = self.copied(value);
                self.expr(value);
                let PatternKind::Binding(id) = &pattern.kind else {
                    return;
                };
                let Some(&def) = self.c.decl.get(&id.span.start) else {
                    return;
                };
                if !*mutable {
                    self.consts.insert(def);
                } else if let Some((from, default)) = found
                    && let Some(t) = self.c.locals.get(&def)
                    && !self.c.holds_drop(&self.c.defaulted(t))
                {
                    let copy = Copied {
                        name: id.name.clone(),
                        from,
                        default,
                        declared: s.span.end,
                        changes: Vec::new(),
                        reads: Vec::new(),
                        unclear: false,
                    };
                    self.copies.insert(def, copy);
                }
            }
            StmtKind::Assign { target, op, value } => {
                self.expr(value);
                // `t = other`: no copy of the place any more.
                if *op == AssignOp::Set
                    && let ExprKind::Name(id) = &target.kind
                {
                    let def = self.c.res.uses.get(&id.span.start);
                    if let Some(copy) = def.and_then(|d| self.copies.get_mut(d)) {
                        copy.unclear = true;
                    }
                    return;
                }
                let rest = written(value).map(|v| match op.binary() {
                    Some(op) => format!(" {}= {v}", op.as_str()),
                    None => format!(" = {v}"),
                });
                if !self.changed(target, s.span, rest) {
                    self.expr(target);
                }
            }
            StmtKind::Expr(e) => {
                // `t.tags.push(x)`, which gives nothing.
                if let ExprKind::Call { callee, args, .. } = &mut e.kind
                    && let ExprKind::Field { base, name, .. } = &callee.kind
                    && matches!(self.types.get(&(e.span.start, e.span.end)), Some(Ty::Unit))
                    && (self.ty(base))
                        .is_some_and(|t| crate::catalog::changes_in_place(&t, &name.name))
                {
                    args.iter_mut().for_each(|a| self.expr(&mut a.value));
                    let given: Option<Vec<String>> = (args.iter())
                        .map(|a| written(&a.value).filter(|_| a.name.is_none()))
                        .collect();
                    let given = given.map_or("…".to_string(), |g| g.join(", "));
                    let rest = Some(format!(".{}({given})", name.name));
                    if !self.changed(base, s.span, rest) {
                        self.expr(&mut callee.clone());
                    }
                    return;
                }
                walk_stmt(self, s);
            }
            StmtKind::For { .. } | StmtKind::While { .. } => {
                self.loops.push(s.span);
                walk_stmt(self, s);
                self.loops.pop();
            }
            StmtKind::Assert(_) => walk_stmt(self, s),
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Name(id) => {
                let def = self.c.res.uses.get(&id.span.start);
                if let Some(copy) = def.and_then(|d| self.copies.get_mut(d)) {
                    copy.unclear |= self.apart.iter().any(|at| *at > copy.declared);
                    copy.reads.push(id.span.start);
                }
            }
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Spawn(..) => {
                self.apart.push(e.span.start);
                walk_expr(self, e);
                self.apart.pop();
            }
            ExprKind::ItemsFor { .. } => {
                self.loops.push(e.span);
                walk_expr(self, e);
                self.loops.pop();
            }
            _ => walk_expr(self, e),
        }
    }
}
