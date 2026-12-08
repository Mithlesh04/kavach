// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A stream is read once (spec 2.22): each use of a variable that holds
//! one reads it or gives it away, and a second use is an error, as is a
//! use in a loop that comes round again. Only paths that can run one
//! after the other count: a use in each arm of an `if` is one use. A
//! lambda or a task can't use one, and a list, dict, set or tuple can't
//! hold one, for now.

use crate::checker::Checker;
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_item, walk_stmt};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

impl Checker<'_> {
    pub(crate) fn check_streams_once(&mut self, file: &File) {
        let streams: HashSet<(u32, u32)> = (self.expr_types.iter())
            .filter(|(_, t)| crate::streams::is_stream(&self.inf.resolve(t)))
            .map(|(s, _)| (s.start, s.end))
            .collect();
        if streams.is_empty() {
            return;
        }
        let mut once = Once {
            checker: self,
            streams,
            read: HashMap::new(),
            loops: Vec::new(),
            later: None,
            errors: Vec::new(),
        };
        for item in &mut file.clone().items {
            walk_item(&mut once, item);
            if !matches!(item.kind, ItemKind::Stmt(_)) {
                once.read.clear();
            }
        }
        for (span, code, message) in std::mem::take(&mut once.errors) {
            self.error(span, code, message);
        }
    }
}

struct Once<'c, 'r> {
    checker: &'c Checker<'r>,
    /// The spans of the expressions whose value is a stream.
    streams: HashSet<(u32, u32)>,
    /// The stream variables read so far on this path.
    read: HashMap<DefId, Span>,
    /// The loops around what is visited: what each runs again.
    loops: Vec<Span>,
    /// The lambda or task around what is visited.
    later: Option<Span>,
    errors: Vec<(Span, Code, String)>,
}

impl Once<'_, '_> {
    fn is_stream(&self, e: &Expr) -> bool {
        self.streams.contains(&(e.span.start, e.span.end))
    }

    fn declared_in(&self, def: DefId, around: Span) -> bool {
        (self.checker.res.defs[def].span)
            .is_some_and(|d| d.start >= around.start && d.end <= around.end)
    }

    /// A use of stream variable `id`: it is read, or given away.
    fn used(&mut self, id: &Ident, at: Span) {
        let Some(&def) = self.checker.res.uses.get(&id.span.start) else {
            return;
        };
        let keep = format!("keep it with `const kept = {}.to_list()`", id.name);
        let (code, message) = if self.later.is_some_and(|l| !self.declared_in(def, l)) {
            let message = format!(
                "`{}` is a stream, which a lambda or a task can't use for now: {keep} (spec 2.22)",
                id.name
            );
            (Code::WrongPlace, message)
        } else if self.read.contains_key(&def) {
            let message = format!(
                "`{}` was read before, and a stream is read once: {keep} (spec 2.22)",
                id.name
            );
            (Code::ReadOnce, message)
        } else if self
            .loops
            .last()
            .is_some_and(|l| !self.declared_in(def, *l))
        {
            let message = format!(
                "`{}` is read in a loop that comes round again, and a stream is read once: {keep} (spec 2.22)",
                id.name
            );
            (Code::ReadOnce, message)
        } else {
            self.read.insert(def, at);
            return;
        };
        self.read.insert(def, at);
        self.errors.push((at, code, message));
    }

    /// Visits `b` from the reads in `before`: the reads after it, or none
    /// when it never ends normally.
    fn branch(&mut self, before: &HashMap<DefId, Span>, b: &mut Block) -> HashMap<DefId, Span> {
        self.read = before.clone();
        walk_block(self, b);
        if ends_early(b) {
            return before.clone();
        }
        std::mem::take(&mut self.read)
    }

    fn arm(&mut self, before: &HashMap<DefId, Span>, e: &mut Expr) -> HashMap<DefId, Span> {
        self.read = before.clone();
        self.expr(e);
        std::mem::take(&mut self.read)
    }
}

/// Whether block `b` always leaves before its end: `return`, `fail`,
/// `break`, `continue` or `panic(…)` last.
fn ends_early(b: &Block) -> bool {
    let Some(Stmt {
        kind: StmtKind::Expr(e),
        ..
    }) = b.stmts.last()
    else {
        return false;
    };
    match &e.kind {
        ExprKind::Return(_) | ExprKind::Fail(_) | ExprKind::Break(_) | ExprKind::Continue(_) => {
            true
        }
        ExprKind::Call { callee, .. } => {
            matches!(&callee.kind, ExprKind::Name(f) if f.name == "panic")
        }
        _ => false,
    }
}

impl VisitMut for Once<'_, '_> {
    fn stmt(&mut self, s: &mut Stmt) {
        match &mut s.kind {
            StmtKind::For { iter, body, .. } => {
                self.expr(iter);
                self.loops.push(body.span);
                walk_stmt_body(self, s);
                self.loops.pop();
            }
            StmtKind::While { .. } => {
                self.loops.push(s.span);
                walk_stmt(self, s);
                self.loops.pop();
            }
            // A new stream in the variable: it can be read again.
            StmtKind::Assign { target, value, .. } => {
                self.expr(value);
                match &target.kind {
                    ExprKind::Name(id) => {
                        if let Some(d) = self.checker.res.uses.get(&id.span.start) {
                            self.read.remove(d);
                        }
                    }
                    _ => self.expr(target),
                }
            }
            _ => walk_stmt(self, s),
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        let (stream, at) = (self.is_stream(e), e.span);
        match &mut e.kind {
            ExprKind::Name(id) if stream => {
                let id = id.clone();
                self.used(&id, at);
            }
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.expr(cond);
                let before = self.read.clone();
                let mut after = self.branch(&before, then);
                if let Some(o) = otherwise {
                    after.extend(self.arm(&before, o));
                } else {
                    after.extend(before);
                }
                self.read = after;
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                let before = self.read.clone();
                let mut after = HashMap::new();
                for a in arms {
                    if let Some(g) = &mut a.guard {
                        self.expr(g);
                    }
                    after.extend(self.arm(&before, &mut a.body));
                }
                self.read = after;
            }
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Spawn(..) => {
                let outer = self.later.replace(e.span);
                let loops = std::mem::take(&mut self.loops);
                walk_expr(self, e);
                self.loops = loops;
                self.later = outer;
            }
            ExprKind::List(xs) | ExprKind::ListOf(xs) | ExprKind::Tuple(xs) => {
                let held = xs.iter().find(|x| self.is_stream(x)).map(|x| x.span);
                walk_expr(self, e);
                if let Some(at) = held {
                    self.errors.push((at, Code::WrongPlace, "a list, set or tuple can't hold a stream for now (spec 2.22): keep its items with `.to_list()`".to_string()));
                }
            }
            ExprKind::Map(kvs) => {
                let held = kvs
                    .iter()
                    .find(|(_, v)| self.is_stream(v))
                    .map(|(_, v)| v.span);
                walk_expr(self, e);
                if let Some(at) = held {
                    self.errors.push((at, Code::WrongPlace, "a dict can't hold a stream for now (spec 2.22): keep its items with `.to_list()`".to_string()));
                }
            }
            _ => walk_expr(self, e),
        }
    }
}

/// A `for` statement's pattern and body, its head visited already.
fn walk_stmt_body(v: &mut Once, s: &mut Stmt) {
    if let StmtKind::For { pattern, body, .. } = &mut s.kind {
        v.pattern(pattern);
        walk_block(v, body);
    }
}
