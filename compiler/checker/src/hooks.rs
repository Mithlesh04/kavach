// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): a `hook fn` is called only in straight-line code
//! that runs every time, never as a function value; `site_id()` only in a
//! hook's own body. A top-level function that calls a hook is one too,
//! and [`mark`] marks it so. Each place a hook is called gets a number,
//! 1, 2, 3 and on, in the order written, which the interpreter and KIR
//! give the hook as its id. A call with a key (`hook_keys.rs`) may also
//! be in a loop or a branch, as each key has its own id.

use crate::checker::Checker;
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_block, walk_expr, walk_fn, walk_item, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

/// What a hook's id is multiplied by before the number of a call it makes
/// is added, wrapping: the id of a hook called from a hook (spec 3.11).
pub const SITE_STEP: i64 = 1_000_003;

/// Where a call would run some other number of times than once: the
/// words for the error, and its help line.
type Under = Option<(&'static str, &'static str)>;

const IF: Under = Some((
    "inside `if`",
    "call it before the `if`, and use its value inside",
));
const MATCH: Under = Some((
    "inside a `match` arm",
    "call it before the `match`, and use its value in the arms",
));
const LOOP: Under = Some((
    "inside a loop",
    "call it once, before the loop, or give each round's call its own key, as in `use_row(item, key: item.id)`",
));
const LAMBDA: Under = Some((
    "inside a lambda",
    "call it in the function's own body, and give the lambda its value",
));
const SPAWN: Under = Some((
    "inside `spawn`",
    "call it before the `spawn`, and give the task its value",
));
const OUTSIDE: Under = Some((
    "in a contract, an `example` or a default",
    "call it in the function's body",
));
const RETURNED: Under = Some((
    "after an early `return`, `try` or `fail`",
    "call it before the first `return`, `try` or `fail`, so it runs every time the function does",
));
const SHORT: Under = Some((
    "on the right of `and`, `or` or `??`",
    "call it before, keep its value in a `const`, and use that on the right",
));
const CATCH: Under = Some((
    "inside a `catch` handler",
    "call it before the `catch`, and use its value in the handler",
));

/// Marks each function [`Checker::check_hooks`] found to be a hook, by its
/// name's start, so the interpreter and KIR give it an id (spec 3.11).
pub(crate) fn mark(file: &mut File, found: &HashSet<u32>) {
    for item in &mut file.items {
        if let ItemKind::Fn(f) = &mut item.kind
            && found.contains(&f.name.span.start)
        {
            f.is_hook = true;
        }
    }
}

impl Checker<'_> {
    /// Checks every call of a hook and of `site_id()`, and gives each
    /// place a hook is called its number, by the call's span. Also gives
    /// the functions found to be hooks because they call one, by their
    /// name's start.
    pub(crate) fn check_hooks(&mut self, file: &File) -> (HashMap<(u32, u32), i64>, HashSet<u32>) {
        let marked = (file.items.iter()).any(|i| matches!(&i.kind, ItemKind::Fn(f) if f.is_hook));
        let site_id =
            (self.res.defs.iter()).position(|d| d.kind == DefKind::Builtin && d.name == "site_id");
        if !marked && !site_id.is_some_and(|s| self.res.uses.values().any(|d| *d == s)) {
            self.check_keys::<()>(file, &HashMap::new());
            return Default::default();
        }
        let mut file = file.clone();
        let hooks = self.find_hooks(&mut file);
        self.check_keys(&file, &hooks);
        let keyed = (self.hook_keys.iter())
            .map(|(_, _, c)| (c.start, c.end))
            .collect();
        let found = (file.items.iter())
            .filter_map(|i| match &i.kind {
                ItemKind::Fn(f) if !f.is_hook => Some(f.name.span.start),
                _ => None,
            })
            .filter(|start| (self.decl.get(start)).is_some_and(|d| hooks.contains_key(d)))
            .collect();
        let mut walk = Walk {
            c: self,
            hooks,
            under: None,
            fixed: None,
            keyed,
            in_hook: false,
            returned: false,
            sites: Vec::new(),
        };
        for item in &mut file.items {
            walk.item(item);
        }
        let mut sites = walk.sites;
        sites.sort();
        sites.dedup();
        ((sites.into_iter().zip(1..)).collect(), found)
    }

    /// The hooks: each marked one, with no reason, and each top-level
    /// function but `main` that calls a hook, with the name of the hook
    /// it calls (spec 3.11).
    fn find_hooks(&self, file: &mut File) -> HashMap<DefId, Option<String>> {
        let mut hooks = HashMap::new();
        let mut callers = Vec::new();
        for item in &mut file.items {
            let ItemKind::Fn(f) = &mut item.kind else {
                continue;
            };
            let Some(&def) = self.decl.get(&f.name.span.start) else {
                continue;
            };
            if f.is_hook {
                hooks.insert(def, None);
            } else if f.name.name != "main"
                && let Some(body) = &mut f.body
            {
                let mut calls = Calls {
                    uses: &self.res.uses,
                    found: Vec::new(),
                };
                walk_block(&mut calls, body);
                callers.push((def, calls.found));
            }
        }
        let mut added = true;
        while added {
            added = false;
            for (def, calls) in &callers {
                if hooks.contains_key(def) {
                    continue;
                }
                if let Some((_, name)) = calls.iter().find(|(d, _)| hooks.contains_key(d)) {
                    hooks.insert(*def, Some(name.clone()));
                    added = true;
                }
            }
        }
        hooks
    }
}

/// The functions a body calls by name, with the names.
struct Calls<'u> {
    uses: &'u HashMap<u32, DefId>,
    found: Vec<(DefId, String)>,
}

impl VisitMut for Calls<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call { callee, .. } = &e.kind
            && let ExprKind::Name(id) = &callee.kind
            && let Some(&def) = self.uses.get(&id.span.start)
        {
            self.found.push((def, id.name.clone()));
        }
        walk_expr(self, e);
    }
}

struct Walk<'c, 'r> {
    c: &'c mut Checker<'r>,
    /// Each hook, with the hook it calls when it isn't marked.
    hooks: HashMap<DefId, Option<String>>,
    under: Under,
    /// Inside a lambda, a `spawn` or a function's signature, where even a
    /// call with a key can't be.
    fixed: Under,
    /// The calls with a key, by span.
    keyed: HashSet<(u32, u32)>,
    /// In a hook's own body, not inside a lambda or `spawn` in it.
    in_hook: bool,
    /// Past a `return`, `try` or `fail` of the function being walked.
    returned: bool,
    sites: Vec<(u32, u32)>,
}

impl Walk<'_, '_> {
    fn item(&mut self, item: &mut Item) {
        let methods = match &mut item.kind {
            ItemKind::Type(t) => match &mut t.body {
                TypeBody::Record(r) => std::mem::take(&mut r.methods),
                _ => Vec::new(),
            },
            ItemKind::Extend(e) => std::mem::take(&mut e.methods),
            ItemKind::Interface(i) => std::mem::take(&mut i.methods),
            ItemKind::Capability(c) => std::mem::take(&mut c.methods),
            _ => Vec::new(),
        };
        for mut m in methods {
            self.item(&mut m);
        }
        match &mut item.kind {
            ItemKind::Fn(f) => {
                if f.is_hook && f.name.name == "main" {
                    self.c.error(f.name.span, Code::WrongPlace, "`hook` is only for functions the program calls, and the system calls `main` (spec 3.11)");
                }
                self.function(f);
            }
            // A type's field defaults and invariants.
            ItemKind::Type(_) => self.within(OUTSIDE, false, |w| walk_item(w, item)),
            // Top-level statements run one after another, as a body does.
            ItemKind::Stmt(_) => walk_item(self, item),
            _ => {
                let outer = std::mem::take(&mut self.returned);
                walk_item(self, item);
                self.returned = outer;
            }
        }
    }

    /// A function: its body is straight-line code, and the rest of its
    /// signature isn't.
    fn function(&mut self, f: &mut FnDecl) {
        let body = f.body.take();
        self.within(OUTSIDE, false, |w| walk_fn(w, f));
        if let Some(mut b) = body {
            let is_hook =
                (self.c.decl.get(&f.name.span.start)).is_some_and(|d| self.hooks.contains_key(d));
            let outer = std::mem::take(&mut self.returned);
            self.within(None, is_hook, |w| walk_block(w, &mut b));
            self.returned = outer;
            f.body = Some(b);
        }
    }

    fn within(&mut self, under: Under, in_hook: bool, walk: impl FnOnce(&mut Self)) {
        let outer = (self.under, self.in_hook, self.fixed);
        self.under = under.or(self.under);
        if [LAMBDA, SPAWN, OUTSIDE].contains(&under) {
            self.fixed = self.fixed.or(under);
        }
        self.in_hook = in_hook;
        walk(self);
        (self.under, self.in_hook, self.fixed) = outer;
    }

    fn is_hook(&self, id: &Ident) -> bool {
        (self.c.res.uses.get(&id.span.start)).is_some_and(|d| self.hooks.contains_key(d))
    }

    /// Why a function that isn't marked is a hook: the hook it calls.
    fn reason(&self, id: &Ident) -> Option<&String> {
        let def = self.c.res.uses.get(&id.span.start)?;
        self.hooks.get(def)?.as_ref()
    }

    /// Walks a lambda or `spawn`, whose `return` leaves only itself.
    fn apart(&mut self, under: Under, walk: impl FnOnce(&mut Self)) {
        let outer = std::mem::take(&mut self.returned);
        self.within(under, false, walk);
        self.returned = outer;
    }

    fn is_site_id(&self, id: &Ident) -> bool {
        (self.c.res.uses.get(&id.span.start)).is_some_and(|d| {
            let def = &self.c.res.defs[*d];
            def.kind == DefKind::Builtin && def.name == "site_id"
        })
    }
}

impl VisitMut for Walk<'_, '_> {
    fn expr(&mut self, e: &mut Expr) {
        let span = e.span;
        let in_hook = self.in_hook;
        match &mut e.kind {
            ExprKind::Call { callee, args, .. } => match &callee.kind {
                ExprKind::Name(id) if self.is_hook(id) => {
                    args.iter_mut().for_each(|a| self.expr(&mut a.value));
                    let under = match self.keyed.contains(&(span.start, span.end)) {
                        true => self.fixed,
                        false => self.under.or(if self.returned { RETURNED } else { None }),
                    };
                    match under {
                        Some((place, help)) => {
                            let why = (self.reason(id)).map(|h| format!("`{}` calls the hook `{h}`, so it is one too; ", id.name));
                            let why = why.unwrap_or_default();
                            self.c.error(id.span, Code::WrongPlace, format!("`{}` is a hook, so it can't be called {place}: a hook's call runs every time the code around it runs (spec 3.11)\nhelp: {why}{help}", id.name));
                        }
                        None => self.sites.push((span.start, span.end)),
                    }
                }
                ExprKind::Name(id) if self.is_site_id(id) && !in_hook => {
                    self.c.error(id.span, Code::WrongPlace, "`site_id()` is only for a hook's own body (spec 3.11)\nhelp: mark the function `hook fn`; for a lambda inside a hook, keep the id in a `const` first");
                    walk_expr(self, e);
                }
                _ => walk_expr(self, e),
            },
            ExprKind::Name(id) if self.is_hook(id) => self.c.error(id.span, Code::WrongPlace, format!("`{}` is a hook, so it can't be a function value: a value could be called in a loop (spec 3.11)", id.name)),
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                self.expr(cond);
                self.within(IF, in_hook, |w| {
                    walk_block(w, then);
                    otherwise.iter_mut().for_each(|o| w.expr(o));
                });
            }
            ExprKind::IfLet {
                value,
                then,
                otherwise,
                ..
            } => {
                self.expr(value);
                self.within(IF, in_hook, |w| {
                    walk_block(w, then);
                    otherwise.iter_mut().for_each(|o| w.expr(o));
                });
            }
            ExprKind::Match { scrutinee, arms } => {
                self.expr(scrutinee);
                self.within(MATCH, in_hook, |w| {
                    for arm in arms {
                        w.pattern(&mut arm.pattern);
                        arm.guard.iter_mut().for_each(|g| w.expr(g));
                        w.expr(&mut arm.body);
                    }
                });
            }
            ExprKind::Binary(BinaryOp::And | BinaryOp::Or | BinaryOp::Default, left, right) => {
                self.expr(left);
                self.within(SHORT, in_hook, |w| w.expr(right));
            }
            ExprKind::Catch { expr, handler, .. } => {
                self.expr(expr);
                self.within(CATCH, in_hook, |w| w.expr(handler));
            }
            // Each can leave the function, so a hook after it may not run.
            ExprKind::Return(_) | ExprKind::Fail(_) => {
                walk_expr(self, e);
                self.returned = true;
            }
            ExprKind::Try { expr, context } => {
                self.expr(expr);
                self.returned = true;
                context.iter_mut().for_each(|c| self.expr(c));
            }
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => {
                self.apart(LAMBDA, |w| walk_expr(w, e))
            }
            ExprKind::Spawn(..) => self.apart(SPAWN, |w| walk_expr(w, e)),
            _ => walk_expr(self, e),
        }
    }

    fn stmt(&mut self, s: &mut Stmt) {
        let in_hook = self.in_hook;
        match &mut s.kind {
            StmtKind::For {
                place,
                pattern,
                iter,
                body,
                ..
            } => {
                (place.iter_mut()).for_each(|p| p.count.iter_mut().for_each(|n| self.expr(n)));
                self.expr(iter);
                self.within(LOOP, in_hook, |w| {
                    w.pattern(pattern);
                    walk_block(w, body);
                });
            }
            StmtKind::While { cond, body, .. } => self.within(LOOP, in_hook, |w| {
                w.expr(cond);
                walk_block(w, body);
            }),
            _ => walk_stmt(self, s),
        }
    }
}
