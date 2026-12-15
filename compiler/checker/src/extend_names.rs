// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `extend` adds methods, and never changes or takes one away (spec 2.5):
//! a name the type already has, from its own body, another `extend` or
//! the language, is an error. Lists, dicts, sets and rings are checked as
//! they are collected (`collection_ext.rs`). A method added in another
//! module is there only where that module is used.

use crate::checker::Checker;
use crate::op_impls::OPERATOR_METHODS;
use crate::ty::Ty;
use kavach_ast::{Code, File, Ident, Item, ItemKind, Span, TypeBody};
use kavach_resolver::DefId;
use std::collections::HashMap;

/// The type an `extend` extends, and the names its methods have.
pub(crate) type Extended = (Ty, Vec<(String, Span)>);

/// The names `methods` give, with where each is written.
pub(crate) fn names_of(methods: &[Item]) -> Vec<(String, Span)> {
    (methods.iter())
        .filter_map(|m| match &m.kind {
            ItemKind::Fn(f) => Some((f.name.name.clone(), f.name.span)),
            _ => None,
        })
        .collect()
}

impl Checker<'_> {
    /// Refuses each method in `extends` whose name its type has already.
    pub(crate) fn refuse_taken_names(&mut self, file: &File, extends: Vec<Extended>) {
        // The types' own methods first, wherever each `extend` is written.
        let mut taken: HashMap<(String, String), Span> = HashMap::new();
        for item in &file.items {
            if let ItemKind::Type(t) = &item.kind
                && let TypeBody::Record(r) = &t.body
                && let Some(def) = self.decl.get(&t.name.span.start)
            {
                let key = crate::checker::impl_key_adt(*def);
                taken.extend(
                    names_of(&r.methods)
                        .into_iter()
                        .map(|(n, s)| ((key.clone(), n), s)),
                );
            }
        }
        for (target, names) in extends {
            let key = match &target {
                Ty::Adt(def, _) => crate::checker::impl_key_adt(*def),
                Ty::Prim(p) => p.name().to_string(),
                _ => continue,
            };
            let built_in = match &target {
                Ty::Prim(_) => crate::builtin_methods(&target, self.res),
                _ => Vec::new(),
            };
            for (name, span) in names {
                // An operator's method is written once for each type it
                // takes (spec 2.16).
                let base = name.split('#').next().unwrap_or_default();
                if OPERATOR_METHODS.contains(&base) {
                    continue;
                }
                let first = taken.insert((key.clone(), name.clone()), span);
                // The error is at the program's, not the standard library's.
                let at = match first {
                    Some(first) if self.in_std(span) => first,
                    Some(_) => span,
                    None if built_in.contains(&name.as_str()) => span,
                    None => continue,
                };
                if self.in_std(at) {
                    continue;
                }
                let shown = self.show(&target);
                self.error(at, Code::Duplicate, format!("`{shown}` already has a method `{name}`: give yours another name (spec 2.5)"));
            }
        }
    }

    /// `x.area()`, where the `extend` that adds `area`, to `recv`'s type,
    /// is in another module: this one, or the type's own, needs a `use` of
    /// it (spec 2.5). From outside a package, any `use` of it will do.
    pub(crate) fn extend_is_used(&mut self, recv: &Ty, def: DefId, name: &Ident) {
        let (Some(at), true) = (
            self.res.defs[def].span,
            self.extended_methods.contains(&def),
        ) else {
            return;
        };
        let res = self.res;
        let (from, to) = (res.module_at(name.span.start), res.module_at(at.start));
        if from == to || self.in_std(at) || self.in_std(name.span) {
            return;
        }
        let package = |m: usize| res.modules[m].package.as_str();
        let outside = package(from) != package(to);
        let used = |m: usize| res.uses_module.contains(&(from, m));
        let reached = match outside {
            true => (0..res.modules.len()).any(|m| package(m) == package(to) && used(m)),
            false => used(to),
        };
        // The type's own file, or one it uses, adds the type's methods.
        let own = match recv {
            Ty::Adt(d, _) => (res.defs[*d].span).is_some_and(|s| {
                let home = res.module_at(s.start);
                home == to
                    || res.uses_module.contains(&(home, to))
                    || outside && package(home) == package(to)
            }),
            _ => false,
        };
        if reached || own {
            return;
        }
        let (module, shown) = (&res.modules[to].name, self.show(recv));
        self.error(name.span, Code::NoMethod, format!("`{shown}` has `{0}` only where module `{module}`, which adds it, is used: write `use {module}` at the top of this file (spec 2.5)", name.name));
    }

    /// Whether `at` is in the standard library's code.
    fn in_std(&self, at: Span) -> bool {
        (self.res.modules[self.res.module_at(at.start)].name).starts_with("std.")
    }
}
