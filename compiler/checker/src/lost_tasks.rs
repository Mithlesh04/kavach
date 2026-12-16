// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tasks that are cancelled before they do their work, as a task ends
//! with the function that spawned it (spec 9.2): one a lambda spawns and
//! gives back (`ids.map(id => spawn load(id))`), and one nobody waits
//! for in a function that ends without waiting, stopped at its first
//! wait. Each is a warning that says what to write. The second looks
//! only at code that surely runs so: a wait it can see in the task, and
//! nothing after the `spawn` that could wait.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

impl Checker<'_> {
    pub(crate) fn check_lost_tasks(&mut self, file: &File) {
        let mut find = Find {
            checker: self,
            bodies: HashMap::new(),
            found: Vec::new(),
        };
        for item in &file.items {
            if let ItemKind::Fn(f) = &item.kind
                && let Some(body) = &f.body
                && let Some(&def) = find.checker.decl.get(&f.name.span.start)
            {
                find.bodies.insert(def, body);
            }
        }
        // A script's own statements end as a function's body does.
        let script: Vec<&Stmt> = (file.items.iter())
            .filter_map(|i| match &i.kind {
                ItemKind::Stmt(s) => Some(s),
                _ => None,
            })
            .collect();
        find.unfinished(&script, "the program", false);
        for item in &file.items {
            if let ItemKind::Fn(f) = &item.kind
                && let Some(body) = &f.body
            {
                let stmts: Vec<&Stmt> = body.stmts.iter().collect();
                find.unfinished(&stmts, &format!("`{}`", f.name.name), f.ret.is_some());
            }
        }
        walk_file(&mut find, &mut file.clone());
        for (span, message) in find.found {
            self.warn(span, Code::Check, &message);
        }
    }
}

struct Find<'c, 'r, 'f> {
    checker: &'c Checker<'r>,
    /// Each function's body, by its definition.
    bodies: HashMap<DefId, &'f Block>,
    found: Vec<(Span, String)>,
}

impl VisitMut for Find<'_, '_, '_> {
    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            // `ids.map(id => spawn load(id))`.
            ExprKind::Call { callee, args, .. } => {
                if let (ExprKind::Field { base, name, .. }, [arg]) = (&callee.kind, &args[..])
                    && name.name == "map"
                    && matches!(self.typed(base), Some(Ty::List(_) | Ty::Range(_)))
                    && let ExprKind::Lambda { params, body } = &arg.value.kind
                    && let Some(task) = given_task(body)
                {
                    let message = self.mapped(base, params, body, task);
                    self.found.push((task.span, message));
                }
            }
            ExprKind::Lambda { body, .. } => {
                if let Some(task) = given_task(body)
                    && !self.found.iter().any(|(at, _)| *at == task.span)
                {
                    self.found.push((
                        task.span,
                        format!(
                            "{CANCELLED}: spawn it in the function that waits for it, or run a function on each item at once with `xs.parallel_map(…)` (spec 9.2, 9.3)"
                        ),
                    ));
                }
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}

const CANCELLED: &str =
    "this task is cancelled when the lambda that spawned it returns, so `.wait()` on it fails";

/// The `spawn` whose task a lambda with this body gives back.
fn given_task(body: &Expr) -> Option<&Expr> {
    match &body.kind {
        ExprKind::Spawn(..) => Some(body),
        ExprKind::Block(b) => {
            let (last, before) = b.stmts.split_last()?;
            let StmtKind::Expr(e) = &last.kind else {
                return None;
            };
            let ExprKind::Name(id) = &e.kind else {
                return given_task(e);
            };
            // `const t = spawn f(n)`, then `t`.
            before.iter().rev().find_map(|s| match &s.kind {
                StmtKind::Let { pattern, value, .. } => {
                    let named =
                        matches!(&pattern.kind, PatternKind::Binding(n) if n.name == id.name);
                    (named && matches!(value.kind, ExprKind::Spawn(..))).then_some(value)
                }
                _ => None,
            })
        }
        _ => None,
    }
}

impl Checker<'_> {
    /// The standard library function `callee` names, as `time.after`: one
    /// written in Kavach comes as its own name (`http.get` as `get`).
    fn std_name(&self, callee: &Expr) -> Option<String> {
        if let ExprKind::Name(id) = &callee.kind {
            let d = &self.res.defs[*self.res.uses.get(&id.span.start)?];
            let module = &self.res.modules[self.res.module_at(d.span?.start)];
            let module = module.name.strip_prefix("std.")?;
            return Some(format!("{module}.{}", d.name));
        }
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return None;
        };
        let ExprKind::Name(module) = &base.kind else {
            return None;
        };
        let def = self.res.uses.get(&module.span.start)?;
        Some(format!("{}.{}", self.std_modules.get(def)?, name.name))
    }
}

impl<'f> Find<'_, '_, 'f> {
    /// The type `e` was checked to have.
    fn typed(&self, e: &Expr) -> Option<Ty> {
        let t = self.checker.type_at(e.type_span())?;
        Some(self.checker.inf.resolve(&t))
    }

    /// The warning for `base.map(params => body)`, where `body` gives the
    /// task `task`: with the `parallel_map` to write.
    fn mapped(&self, base: &Expr, params: &[LambdaParam], body: &Expr, task: &Expr) -> String {
        let ExprKind::Spawn(_, x, _) = &task.kind else {
            return String::new();
        };
        let mut look = self.look();
        look.expr(&mut x.as_ref().clone());
        let fails = look.leaves || matches!(self.typed(x), Some(Ty::Result(..)));
        let (param, lead) = (
            params.first().map_or("x", |p| p.name.name.as_str()),
            if fails { "try " } else { "" },
        );
        // A call is shown whole; a block, or a lambda that does more than
        // `spawn`, keeps its own lines.
        let (does, rest) = match written(x) {
            Some(call) if std::ptr::eq(body, task) => (format!("{lead}{call}"), ""),
            _ => ("{ … }".to_string(), ", with no `spawn` in it"),
        };
        let list = written(base).unwrap_or_else(|| "xs".into());
        format!(
            "{CANCELLED}: write `{lead}{list}.parallel_map({param} => {does})`{rest}, which runs them at the same time and gives their results in order (spec 9.2, 9.3)"
        )
    }

    /// Warns of each task in `stmts`, the whole body of `what`, that
    /// nobody waits for and that is stopped at its first wait, as nothing
    /// after it waits. `gives`: the body's last expression is its result.
    fn unfinished(&mut self, stmts: &[&'f Stmt], what: &str, gives: bool) {
        for (i, s) in stmts.iter().enumerate() {
            let after = &stmts[i + 1..];
            let task = match &s.kind {
                StmtKind::Let { pattern, value, .. } if self.unused(pattern) => value,
                StmtKind::Expr(e) if !(gives && after.is_empty()) => e,
                _ => continue,
            };
            let Some(wait) = self.first_wait(task) else {
                continue;
            };
            let mut look = self.look();
            after.iter().for_each(|s| look.stmt(&mut (*s).clone()));
            if look.may_wait {
                continue;
            }
            let shown = match &task.kind {
                ExprKind::Spawn(_, x, _) => {
                    let block = matches!(x.kind, ExprKind::Block(_));
                    let left_out = || if block { "{ … }" } else { "…" }.to_string();
                    format!("const task = spawn {}", written(x).unwrap_or_else(left_out))
                }
                _ => "const task = time.after(…)".into(),
            };
            let waited = match self.typed(task) {
                Some(Ty::Builtin("Task", of)) if of != [Ty::Unit] => {
                    "const result = try task.wait()"
                }
                _ => "task.wait() catch e => print(e)",
            };
            self.found.push((
                task.span,
                format!(
                    "nobody waits for this task, and {what} ends before it is done, so it is stopped at its first wait, `{wait}`: write `{shown}`, and `{waited}` before {what} ends (spec 9.2)"
                ),
            ));
        }
    }

    /// Whether `pattern` names nothing the program reads: `_`, or a name
    /// starting with `_` that is never used.
    fn unused(&self, pattern: &Pattern) -> bool {
        match &pattern.kind {
            PatternKind::Wildcard => true,
            PatternKind::Binding(id) => {
                let def = self.checker.decl.get(&id.span.start);
                id.name.starts_with('_') && !self.checker.res.uses.values().any(|d| Some(d) == def)
            }
            _ => false,
        }
    }

    /// The wait the task `task` starts (`spawn x`, or `time.after`) surely
    /// comes to: none when it may end, or do all its work, before one.
    fn first_wait(&self, task: &Expr) -> Option<String> {
        let x = match &task.kind {
            ExprKind::Spawn(SpawnKind::Process, ..) => return None,
            ExprKind::Spawn(_, x, _) => x,
            ExprKind::Call { callee, .. } => {
                let name = self.checker.std_name(callee)?;
                return (name == "time.after").then(|| "time.after(…)".into());
            }
            _ => return None,
        };
        if let Some(wait) = self.wait_in(x) {
            return Some(wait);
        }
        let stmts = match &x.kind {
            ExprKind::Block(b) => &b.stmts,
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Name(id) => {
                    let def = self.checker.res.uses.get(&id.span.start)?;
                    &self.bodies.get(def)?.stmts
                }
                _ => return None,
            },
            _ => return None,
        };
        for s in stmts {
            // Only what runs in any case: not an `if`, a loop or a match.
            let e = match &s.kind {
                StmtKind::Let { value, .. } => value,
                StmtKind::Expr(e) => e,
                _ => return None,
            };
            if let Some(wait) = self.wait_in(e) {
                return Some(wait);
            }
            let mut look = self.look();
            look.expr(&mut e.clone());
            if look.leaves || look.branches {
                return None;
            }
        }
        None
    }

    /// The wait `e` is, as it is written or under a `try` or `catch`.
    fn wait_in(&self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Try { expr, .. } | ExprKind::Catch { expr, .. } => self.wait_in(expr),
            ExprKind::Call { callee, .. } => {
                let name = self.checker.std_name(callee)?;
                let client = [
                    "http.get",
                    "http.get_json",
                    "http.post",
                    "http.post_json",
                    "http.request",
                ];
                let waits = name.starts_with("time.sleep") || client.contains(&name.as_str());
                waits.then(|| format!("{name}(…)"))
            }
            _ => None,
        }
    }

    fn look(&self) -> Look<'_> {
        Look {
            checker: self.checker,
            may_wait: false,
            leaves: false,
            branches: false,
        }
    }
}

/// A call as it is written, when its parts are names and plain values:
/// `load(id)`, `self.load(id, 3)`.
fn written(e: &Expr) -> Option<String> {
    Some(match &e.kind {
        // Not `orders.load`, which comes as `load` (`unqualify`).
        ExprKind::Name(id) if id.span == e.span => id.name.clone(),
        ExprKind::SelfValue => "self".into(),
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Str(parts) => match &parts[..] {
            [StrPart::Text(s)] => format!("{s:?}"),
            _ => return None,
        },
        ExprKind::List(items) if items.len() <= 5 => {
            let items: Option<Vec<_>> = items.iter().map(written).collect();
            format!("[{}]", items?.join(", "))
        }
        ExprKind::Field {
            base,
            name,
            optional: false,
        } => format!("{}.{}", written(base)?, name.name),
        ExprKind::Call {
            callee,
            generics,
            args,
        } if generics.is_empty() => {
            let args = (args.iter())
                .map(|a| {
                    let value = written(&a.value)?;
                    Some(match &a.name {
                        Some(n) => format!("{}: {value}", n.name),
                        None => value,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            format!("{}({})", written(callee)?, args.join(", "))
        }
        _ => return None,
    })
}

/// What code may do, as far as reading it tells.
struct Look<'c> {
    checker: &'c Checker<'c>,
    /// It may wait: a call of anything but `print`, a type or a variant,
    /// or a loop, whose items may be waited for.
    may_wait: bool,
    /// A `try`, `fail` or `return` may leave it.
    leaves: bool,
    /// Parts of it may not run.
    branches: bool,
}

impl VisitMut for Look<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        if matches!(s.kind, StmtKind::For { .. } | StmtKind::While { .. }) {
            self.may_wait = true;
            self.branches = true;
        }
        walk_stmt(self, s);
    }

    fn expr(&mut self, e: &mut Expr) {
        match &mut e.kind {
            // What a task or a lambda does, its maker doesn't.
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => return,
            ExprKind::Spawn(_, x, _) if !matches!(x.kind, ExprKind::Call { .. }) => return,
            ExprKind::Spawn(_, x, _) => {
                if let ExprKind::Call { args, .. } = &mut x.kind {
                    args.iter_mut().for_each(|a| self.expr(&mut a.value));
                }
                return;
            }
            ExprKind::Try { .. } | ExprKind::Fail(_) | ExprKind::Return(_) => self.leaves = true,
            ExprKind::If { .. } | ExprKind::IfLet { .. } | ExprKind::Match { .. } => {
                self.branches = true;
            }
            ExprKind::Select(_) | ExprKind::Arena(_) | ExprKind::Scoped { .. } => {
                self.may_wait = true;
                self.branches = true;
            }
            ExprKind::Call { callee, .. } => {
                let quick = match &callee.kind {
                    ExprKind::Name(id) => {
                        let def = self.checker.res.uses.get(&id.span.start);
                        def.is_some_and(|&d| {
                            let d = &self.checker.res.defs[d];
                            d.name == "print" && d.kind == DefKind::Builtin
                                || matches!(d.kind, DefKind::Type | DefKind::Variant { .. })
                        })
                    }
                    _ => {
                        let name = self.checker.std_name(callee);
                        name.is_some_and(|n| n == "time.after")
                    }
                };
                self.may_wait |= !quick;
            }
            _ => {}
        }
        walk_expr(self, e);
    }
}
