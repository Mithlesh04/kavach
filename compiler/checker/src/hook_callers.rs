// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which functions and methods are hooks (spec 3.11): each marked
//! `hook`, and each function but `main`, and each method, that calls a
//! hook, directly or through other hooks. A method that implements an
//! interface or a capability can't be one, as a call through the
//! interface can't tell which method runs. `hooks.rs` checks where each
//! is called.

use crate::checker::Checker;
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_block, walk_expr};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// Marks each function and method [`Checker::check_hooks`] found to be a
/// hook, by its name's start, so the interpreter and KIR give it an id
/// (spec 3.11).
pub(crate) fn mark(file: &mut File, found: &HashSet<u32>) {
    for (_, f) in functions_mut(file) {
        f.is_hook |= found.contains(&f.name.span.start);
    }
}

/// The methods of a type's or an `extend`'s item.
fn methods_of(kind: &ItemKind) -> &[Item] {
    match kind {
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) => &r.methods,
            _ => &[],
        },
        ItemKind::Extend(e) => &e.methods,
        _ => &[],
    }
}

/// The top-level functions and the methods of `file`.
pub(crate) fn functions(file: &File) -> impl Iterator<Item = &FnDecl> {
    (file.items.iter())
        .flat_map(|i| std::iter::once(i).chain(methods_of(&i.kind)))
        .filter_map(|i| match &i.kind {
            ItemKind::Fn(f) => Some(f),
            _ => None,
        })
}

/// The top-level functions and the methods of `file`, each with whether
/// it is a method.
fn functions_mut(file: &mut File) -> Vec<(bool, &mut FnDecl)> {
    let mut out = Vec::new();
    for item in &mut file.items {
        let methods = match &mut item.kind {
            ItemKind::Fn(f) => {
                out.push((false, f));
                continue;
            }
            ItemKind::Type(t) => match &mut t.body {
                TypeBody::Record(r) => &mut r.methods,
                _ => continue,
            },
            ItemKind::Extend(e) => &mut e.methods,
            _ => continue,
        };
        for m in methods {
            if let ItemKind::Fn(f) = &mut m.kind {
                out.push((true, f));
            }
        }
    }
    out
}

impl Checker<'_> {
    /// The hooks: each marked one, with no reason, and each function but
    /// `main`, and each method, that calls a hook, with the name of the
    /// hook it calls (spec 3.11). Refuses a method that implements an
    /// interface and calls a hook.
    pub(crate) fn find_hooks(&mut self, file: &mut File) -> HashMap<DefId, Option<String>> {
        let fixed = kavach_resolver::fixed_signatures(file);
        let mut hooks = HashMap::new();
        let mut callers = Vec::new();
        for (method, f) in functions_mut(file) {
            let Some(&def) = self.decl.get(&f.name.span.start) else {
                continue;
            };
            if f.is_hook {
                hooks.insert(def, None);
            } else if (method || f.name.name != "main")
                && let Some(body) = &mut f.body
            {
                let mut calls = Calls {
                    uses: &self.res.uses,
                    methods: &self.method_calls,
                    found: Vec::new(),
                };
                walk_block(&mut calls, body);
                let fixed = method && fixed.contains(&f.name.span.start);
                callers.push((def, f.name.clone(), fixed, calls.found));
            }
        }
        let mut added = true;
        while added {
            added = false;
            for (def, _, _, calls) in &callers {
                if hooks.contains_key(def) {
                    continue;
                }
                if let Some((_, name)) = calls.iter().find(|(d, _)| hooks.contains_key(d)) {
                    hooks.insert(*def, Some(name.clone()));
                    added = true;
                }
            }
        }
        for (def, name, fixed, _) in callers {
            if let Some(Some(hook)) = hooks.get(&def).filter(|_| fixed) {
                self.error(name.span, Code::WrongPlace, format!("`{}` calls the hook `{hook}`, so it is a hook, and a method that implements an interface can't be one: a call through the interface can't give it an id (spec 3.11)\nhelp: call the hook where the method is called, and give the method its value", name.name));
            }
        }
        hooks
    }
}

/// The functions and methods a body calls, with their names.
struct Calls<'u> {
    uses: &'u HashMap<u32, DefId>,
    /// The method each method call reached, by its name's start.
    methods: &'u HashMap<u32, DefId>,
    found: Vec<(DefId, String)>,
}

impl VisitMut for Calls<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call { callee, .. } = &e.kind
            && let Some((id, at)) = match &callee.kind {
                ExprKind::Name(id) => Some((id, self.uses)),
                ExprKind::Field { name, .. } => Some((name, self.methods)),
                _ => None,
            }
            && let Some(&def) = at.get(&id.span.start)
        {
            self.found.push((def, id.name.clone()));
        }
        walk_expr(self, e);
    }
}
