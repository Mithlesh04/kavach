// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The modules a file needs only for the methods their `extend`s add (spec
//! 2.5): its `use` of one stays, or comes, though nothing names it.

use super::brought::Brought;
use kavach_ast::{ItemKind, TypeKind};
use kavach_driver::Compiled;
use std::collections::BTreeSet;

/// The modules whose added methods are called where `here` says, by index;
/// not those that are there without a `use`.
pub(super) fn adders(c: &Compiled, here: impl Fn(u32) -> bool) -> BTreeSet<usize> {
    let res = &c.resolution;
    let mut out = BTreeSet::new();
    for (_, def) in c.method_calls.iter().filter(|(at, _)| here(**at)) {
        let Some(start) = res.defs[*def].span.map(|s| s.start) else {
            continue;
        };
        let module = res.module_at(start);
        if res.modules[module].name.starts_with("std.") {
            continue;
        }
        let by = c.file.items.iter().find_map(|i| match &i.kind {
            ItemKind::Extend(e) if (i.span.start..i.span.end).contains(&start) => Some(e),
            _ => None,
        });
        // The type's own module, or one that it uses, adds them everywhere.
        let own = |t: &kavach_ast::TypeExpr| {
            let TypeKind::Named { path, .. } = &t.kind else {
                return false;
            };
            let last = path.segments.last().map_or(0, |s| s.span.start);
            let home = (res.uses.get(&last)).and_then(|d| res.defs[*d].span);
            home.map(|s| res.module_at(s.start))
                .is_some_and(|home| home == module || res.uses_module.contains(&(home, module)))
        };
        if by.is_some_and(|e| !own(&e.target)) {
            out.insert(module);
        }
    }
    out
}

/// Whether what `b` brings in makes the methods of `module` known: any of
/// another package's modules does, for all of them.
pub(super) fn makes_known(c: &Compiled, b: &Brought, module: usize) -> bool {
    let of = &c.resolution.modules[module];
    let package = |name: &str| {
        let found = c.resolution.modules.iter().find(|m| m.name == name);
        found.map(|m| m.package.clone())
    };
    b.module == of.name
        || !of.package.is_empty() && package(&b.module).as_ref() == Some(&of.package)
}
