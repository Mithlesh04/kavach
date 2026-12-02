// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): a `hook fn` is called only in straight-line code,
//! never as a function value; `site_id()` only in a hook's own body. Each
//! place a hook is called gets a number, 1, 2, 3 and on, in the order
//! written, which the interpreter and KIR give the hook as its id.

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
    "call it once, before the loop: each place keeps one id, so a hook can't run once per round",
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

impl Checker<'_> {
    /// Checks every call of a hook and of `site_id()`, and gives each
    /// place a hook is called its number, by the call's span.
    pub(crate) fn check_hooks(&mut self, file: &File) -> HashMap<(u32, u32), i64> {
        let hooks: HashSet<DefId> = (file.items.iter())
            .filter_map(|i| match &i.kind {
                ItemKind::Fn(f) if f.is_hook => self.decl.get(&f.name.span.start).copied(),
                _ => None,
            })
            .collect();
        let site_id =
            (self.res.defs.iter()).position(|d| d.kind == DefKind::Builtin && d.name == "site_id");
        if hooks.is_empty() && !site_id.is_some_and(|s| self.res.uses.values().any(|d| *d == s)) {
            return HashMap::new();
        }
        let mut walk = Walk {
            c: self,
            hooks,
            under: None,
            in_hook: false,
            sites: Vec::new(),
        };
        for item in &mut file.clone().items {
            walk.item(item);
        }
        let mut sites = walk.sites;
        sites.sort();
        sites.dedup();
        (sites.into_iter().zip(1..)).collect()
    }
}

struct Walk<'c, 'r> {
    c: &'c mut Checker<'r>,
    hooks: HashSet<DefId>,
    under: Under,
    /// In a hook's own body, not inside a lambda or `spawn` in it.
    in_hook: bool,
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
            _ => walk_item(self, item),
        }
    }

    /// A function: its body is straight-line code, and the rest of its
    /// signature isn't.
    fn function(&mut self, f: &mut FnDecl) {
        let body = f.body.take();
        self.within(OUTSIDE, false, |w| walk_fn(w, f));
        if let Some(mut b) = body {
            self.within(None, f.is_hook, |w| walk_block(w, &mut b));
            f.body = Some(b);
        }
    }

    fn within(&mut self, under: Under, in_hook: bool, walk: impl FnOnce(&mut Self)) {
        let outer = (self.under, self.in_hook);
        self.under = under.or(self.under);
        self.in_hook = in_hook;
        walk(self);
        (self.under, self.in_hook) = outer;
    }

    fn is_hook(&self, id: &Ident) -> bool {
        (self.c.res.uses.get(&id.span.start)).is_some_and(|d| self.hooks.contains(d))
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
                    match self.under {
                        Some((place, help)) => self.c.error(id.span, Code::WrongPlace, format!("`{}` is a hook, so it can't be called {place}: a hook's call runs every time the code around it runs (spec 3.11)\nhelp: {help}", id.name)),
                        None => self.sites.push((span.start, span.end)),
                    }
                    args.iter_mut().for_each(|a| self.expr(&mut a.value));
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
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => {
                self.within(LAMBDA, false, |w| walk_expr(w, e))
            }
            ExprKind::Spawn(..) => self.within(SPAWN, false, |w| walk_expr(w, e)),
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
