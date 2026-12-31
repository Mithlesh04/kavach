// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The standard library's names in other modules (spec 14.1): its public
//! types everywhere, and the names `use std.time.{Date, utc}` brings in.

use crate::resolver::Resolver;
use crate::{DefId, DefKind};
use kavach_ast::{Code, Ident, Item, ItemKind};
use std::collections::{HashMap, HashSet};

/// The names each module shows as its own with `pub use a.{X, Y}`.
pub(crate) fn shown_again(ranges: &[&[Item]]) -> Vec<HashSet<String>> {
    let names = |i: &Item| match &i.kind {
        ItemKind::Use(u) if i.is_pub => u.names.iter().map(|n| n.name.clone()).collect(),
        _ => Vec::new(),
    };
    (ranges.iter())
        .map(|items| items.iter().flat_map(names).collect())
        .collect()
}

impl Resolver {
    /// The standard library's built-in types, such as `Json` (spec 2.1),
    /// come from modules written in Kavach (`std.json`, added by the
    /// driver). Their public types and interfaces (`LogEvent`) are names in
    /// every other module, unless it has its own; and a variant name that a
    /// program also uses for its own variants stays the program's (write
    /// `Json.Text` then). A name two standard unions share (`FsError.Denied`
    /// and `AiError.Denied`) stays ambiguous: the checker settles it by type.
    /// A type name several standard modules have (`Screen` in `std.gpu`
    /// and `std.system`) is the one from the module that `used[m]` holds;
    /// with none or several of them, it is ambiguous, and naming it alone
    /// is an error that names them. A type in a part of a module counts
    /// as that module's only when the module shows it (`again`, its `pub
    /// use`s): `std.http` has no `Frame`, though `std.http.h2.wire` does.
    pub(crate) fn share_builtin_types(
        &mut self,
        scopes: &mut [HashMap<String, DefId>],
        used: &[HashSet<usize>],
        again: &[HashSet<String>],
    ) {
        let std_variants: std::collections::HashSet<DefId> = (0..scopes.len())
            .filter(|&b| self.modules.names[b].starts_with("std."))
            .flat_map(|b| scopes[b].values().copied().collect::<Vec<_>>())
            .filter(|d| self.modules.public.contains(d))
            .filter_map(|d| self.union_variants.get(&d))
            .flat_map(|vs| vs.values().copied())
            .collect();
        // A standard variant named like a built-in type (`reflect.Kind`'s
        // `Int`, spec 14.32) never stands for that name alone: `Int` stays
        // the type, and the variant is written `Kind.Int`.
        for (name, all) in self.variants.iter_mut() {
            if crate::prelude::TYPES.contains(&name.as_str()) {
                all.retain(|v| !std_variants.contains(v));
            }
        }
        // Each name's standard types, with their modules.
        let mut offered: HashMap<String, Vec<(usize, DefId)>> = HashMap::new();
        for (b, scope) in scopes.iter().enumerate() {
            if !self.modules.names[b].starts_with("std.") {
                continue;
            }
            for (name, d) in scope {
                if self.modules.public.contains(d)
                    && matches!(self.res.defs[*d].kind, DefKind::Type | DefKind::Interface)
                {
                    offered.entry(name.clone()).or_default().push((b, *d));
                }
            }
        }
        for (m, scope) in scopes.iter_mut().enumerate() {
            let names = &self.modules.names;
            // Whether `u` is module `b`, or one it is a part of, as
            // `std.system` for `std.system.parts`.
            let covers =
                |u: usize, b: usize| u == b || names[b].starts_with(&format!("{}.", names[u]));
            for (name, all) in &offered {
                if scope.contains_key(name) {
                    continue;
                }
                let others: Vec<(usize, DefId)> =
                    all.iter().copied().filter(|(b, _)| *b != m).collect();
                // One type offered again by another module (`pub use`)
                // is still one type.
                let one = |list: &[(usize, DefId)]| {
                    let (_, first) = *list.first()?;
                    list.iter().all(|(_, d)| *d == first).then_some(first)
                };
                if let Some(def) = one(&others) {
                    scope.insert(name.clone(), def);
                    continue;
                }
                let of = |keep: &dyn Fn(usize) -> bool| -> Vec<(usize, DefId)> {
                    others.iter().copied().filter(|(b, _)| keep(*b)).collect()
                };
                let shows =
                    |u: usize, b: usize| covers(u, b) && (u == b || again[u].contains(name));
                // Those the modules used show, else those any module a
                // program uses shows, else any in a module used.
                let used_shown = of(&|b| used[m].iter().any(|&u| shows(u, b)));
                let shown = of(&|b| {
                    (0..names.len()).any(|u| names[u].matches('.').count() == 1 && shows(u, b))
                });
                let in_used = of(&|b| used[m].iter().any(|&u| covers(u, b)));
                let lists = [used_shown, shown, in_used];
                if let Some(def) = lists.iter().find_map(|l| one(l)) {
                    scope.insert(name.clone(), def);
                    continue;
                }
                let several = lists.iter().find(|l| !l.is_empty());
                // A part of a module (`std.system.parts`) is named as the
                // module a program uses (`std.system`).
                let mut modules: Vec<String> = (several.unwrap_or(&others).iter())
                    .map(|(b, _)| names[*b].splitn(3, '.').take(2).collect::<Vec<_>>())
                    .map(|n| n.join("."))
                    .collect();
                modules.sort();
                modules.dedup();
                if !modules.is_empty() {
                    let key = (m, name.clone());
                    self.modules.ambiguous_types.insert(key, modules);
                }
            }
        }
        for (_, def) in offered.values().flatten() {
            let Some(variants) = self.union_variants.get(def) else {
                continue;
            };
            for (name, v) in variants {
                if let Some(all) = self.variants.get_mut(name)
                    && all.iter().any(|x| !std_variants.contains(x))
                {
                    all.retain(|x| x != v);
                }
            }
        }
    }

    /// The standard modules each module names in a `use` (`use std.gpu`,
    /// `use std.gpu.{Screen}`), by index.
    pub(crate) fn used_std(&self, ranges: &[&[kavach_ast::Item]]) -> Vec<HashSet<usize>> {
        let module = |path: &[Ident]| {
            let name: Vec<&str> = path.iter().map(|s| s.name.as_str()).collect();
            let name = name.join(".");
            self.modules.names.iter().position(|n| *n == name)
        };
        (ranges.iter())
            .map(|items| {
                (items.iter())
                    .filter_map(|i| match &i.kind {
                        kavach_ast::ItemKind::Use(u)
                            if u.path.segments.first().is_some_and(|s| s.name == "std") =>
                        {
                            module(&u.path.segments)
                        }
                        _ => None,
                    })
                    .collect()
            })
            .collect()
    }

    /// `Screen` alone where two standard modules have one and the module
    /// doesn't say which (spec 14.1): an error naming them, if so.
    pub(crate) fn ambiguous_std_type(&mut self, ident: &Ident) -> bool {
        let key = (self.modules.current, ident.name.clone());
        let Some(modules) = self.modules.ambiguous_types.get(&key) else {
            return false;
        };
        let name = &ident.name;
        let quoted: Vec<String> = modules.iter().map(|m| format!("`{m}`")).collect();
        let through: Vec<String> = (modules.iter())
            .map(|m| format!("`{}.{name}`", m.rsplit('.').next().unwrap_or(m)))
            .collect();
        let message = format!(
            "`{name}` is a type of {}: write it through its module, as {} (spec 14.1)",
            quoted.join(" and "),
            through.join(" or ")
        );
        self.error(ident.span, Code::UnknownName, message);
        true
    }

    /// `use std.time.{Date, utc}`: the public types and functions written
    /// in Kavach themselves (spec 14.1). A name the runtime provides is
    /// reached through its module.
    pub(crate) fn std_names(
        &mut self,
        scope: &mut HashMap<String, DefId>,
        path: &[Ident],
        names: &[Ident],
    ) {
        let std = self.module_named(path);
        for n in names {
            let def = std.and_then(|s| self.modules.own[s].get(&n.name).copied());
            let def = def.filter(|d| {
                self.modules.public.contains(d)
                    && matches!(
                        self.res.defs[*d].kind,
                        DefKind::Type | DefKind::Interface | DefKind::Fn
                    )
            });
            if let Some(def) = def {
                scope.insert(n.name.clone(), def);
                self.res.uses.insert(n.span.start, def);
                continue;
            }
            let module: Vec<&str> = path.iter().map(|s| s.name.as_str()).collect();
            let last = module.last().copied().unwrap_or("std");
            // `use std.{fs, json}`: each module has a `use` of its own.
            if last == "std" {
                let message = format!(
                    "each module has a `use` of its own: write `use std.{}` (spec 14.1)",
                    n.name
                );
                self.error(n.span, Code::UnknownName, message);
                continue;
            }
            self.error(
                n.span,
                Code::UnknownName,
                format!(
                    "`{}` can't be named alone: write `use {}` and `{last}.{}` (spec 14.1)",
                    n.name,
                    module.join("."),
                    n.name
                ),
            );
        }
    }
}
