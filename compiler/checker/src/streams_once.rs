// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A stream is read once (spec 2.22): each use of a variable that holds
//! one, or of a record's field that does (`feed.items`), reads it or
//! gives it away, and a second use is an error, as is a use in a loop
//! that comes round again, and as is reading the field after the whole
//! record was given away. Only paths that can run one after the other
//! count: a use in each arm of an `if` is one use. A lambda or a task
//! can't use one, and a list, dict, set or tuple can't hold one, for now.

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

/// Where a stream is held: a variable (`None` for `self`), and the path
/// of the field in it, `.all`, empty for the variable itself.
type Place = (Option<DefId>, String);

/// Ends the path of a field given a new value, in `Once::read`: the
/// record around it may have been given away before.
const NEW: &str = "!";

struct Once<'c, 'r> {
    checker: &'c Checker<'r>,
    /// The spans of the expressions whose value is a stream.
    streams: HashSet<(u32, u32)>,
    /// The streams read so far on this path, and the whole records given
    /// away, which a stream in them goes with.
    read: HashMap<Place, Span>,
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

    fn declared_in(&self, def: Option<DefId>, around: Span) -> bool {
        def.and_then(|d| self.checker.res.defs[d].span)
            .is_some_and(|d| d.start >= around.start && d.end <= around.end)
    }

    /// The place `e` names, a variable or a field in one, and how it is
    /// written; `None` for any other expression.
    fn place(&self, e: &Expr) -> Option<(Place, String)> {
        match &e.kind {
            ExprKind::Name(id) => {
                let def = *self.checker.res.uses.get(&id.span.start)?;
                Some(((Some(def), String::new()), id.name.clone()))
            }
            ExprKind::SelfValue => Some(((None, String::new()), "self".to_string())),
            ExprKind::Field { base, name, .. } => {
                let ((def, path), shown) = self.place(base)?;
                let place = (def, format!("{path}.{}", name.name));
                Some((place, format!("{shown}.{}", name.name)))
            }
            _ => None,
        }
    }

    /// A use of the stream at `place`, written `shown`: it is read, or
    /// given away.
    fn used(&mut self, place: Place, shown: &str, at: Span) {
        let keep = format!("keep it with `const kept = {shown}.to_list()`");
        let (code, why) = if self.later.is_some_and(|l| !self.declared_in(place.0, l)) {
            let why = "is a stream, which a lambda or a task can't use for now";
            (Code::WrongPlace, why)
        } else if self.read.contains_key(&place) {
            let why = "was read before, and a stream is read once";
            (Code::ReadOnce, why)
        } else if let Some(record) = self.given(&place, shown) {
            let message = format!(
                "`{shown}` was given away with `{record}` before, and a stream is read once: {keep} first (spec 2.22)"
            );
            self.errors.push((at, Code::ReadOnce, message));
            return;
        } else if (self.loops.last()).is_some_and(|l| !self.declared_in(place.0, *l)) {
            let why = "is read in a loop that comes round again, and a stream is read once";
            (Code::ReadOnce, why)
        } else {
            self.read.insert(place, at);
            return;
        };
        self.read.insert(place, at);
        let message = format!("`{shown}` {why}: {keep} (spec 2.22)");
        self.errors.push((at, code, message));
    }

    /// The record around `place`, as it is written, that was given away
    /// whole; `None` when the field got a new value since.
    fn given(&self, place: &Place, shown: &str) -> Option<String> {
        let (def, mut path) = (place.0, place.1.as_str());
        let mut record = shown;
        while let Some((around, _)) = path.rsplit_once('.') {
            if self.read.contains_key(&(def, format!("{path}{NEW}"))) {
                return None;
            }
            (path, record) = (around, record.rsplit_once('.')?.0);
            if self.read.contains_key(&(def, path.to_string())) {
                return Some(record.to_string());
            }
        }
        None
    }

    /// `e` gets a name of its own, or goes to a function or a record: if
    /// it is a variable or a field, the streams in it go with it.
    fn give(&mut self, e: &Expr) {
        if !self.is_stream(e)
            && let Some((place, _)) = self.place(e)
        {
            self.renewed(e);
            self.read.insert(place, e.span);
        }
    }

    /// Whether the caller of `callee` keeps its arguments: `print`,
    /// `debug` and a standard library module's functions, as `json.of`,
    /// only show a record, and an `inout` argument comes back.
    fn keeps(&self, callee: &Expr) -> bool {
        let (f, in_module) = match &callee.kind {
            ExprKind::Name(f) => (f, false),
            ExprKind::Field { base, .. } => match &base.kind {
                ExprKind::Name(m) => (m, true),
                _ => return false,
            },
            _ => return false,
        };
        let Some(def) = self.checker.res.uses.get(&f.span.start) else {
            return false;
        };
        if in_module {
            return self.checker.std_modules.contains_key(def);
        }
        matches!(f.name.as_str(), "print" | "debug")
            || (self.checker.fns.get(def)).is_some_and(|sig| sig.params.iter().any(|p| p.inout))
    }

    /// `target` is given a new value: the streams in it can be read
    /// again.
    fn renewed(&mut self, target: &Expr) {
        if let Some(((def, path), _)) = self.place(target) {
            let inside = format!("{path}.");
            self.read
                .retain(|(d, p), _| *d != def || (*p != path && !p.starts_with(&inside)));
            if !path.is_empty() {
                self.read.insert((def, format!("{path}{NEW}")), target.span);
            }
        }
    }

    /// Visits `b` from the reads in `before`: the reads after it, or none
    /// when it never ends normally.
    fn branch(&mut self, before: &HashMap<Place, Span>, b: &mut Block) -> HashMap<Place, Span> {
        self.read = before.clone();
        walk_block(self, b);
        if ends_early(b) {
            return before.clone();
        }
        std::mem::take(&mut self.read)
    }

    fn arm(&mut self, before: &HashMap<Place, Span>, e: &mut Expr) -> HashMap<Place, Span> {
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
                if self.place(target).is_none() {
                    self.expr(target);
                }
                self.give(value);
                self.renewed(target);
            }
            StmtKind::Let { .. } => {
                walk_stmt(self, s);
                if let StmtKind::Let { value, .. } = &s.kind {
                    self.give(value);
                }
            }
            _ => walk_stmt(self, s),
        }
    }

    fn expr(&mut self, e: &mut Expr) {
        if self.is_stream(e)
            && let Some((place, shown)) = self.place(e)
        {
            return self.used(place, &shown, e.span);
        }
        match &mut e.kind {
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
            ExprKind::Call { .. } => {
                walk_expr(self, e);
                if let ExprKind::Call { callee, args, .. } = &e.kind
                    && !self.keeps(callee)
                {
                    args.iter().for_each(|a| self.give(&a.value));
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
