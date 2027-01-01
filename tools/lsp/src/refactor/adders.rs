// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The modules a file needs only for the methods their `extend`s add (spec
//! 2.5): its `use` of one stays, or comes, though nothing names it.

use super::brought::Brought;
use kavach_ast::{ItemKind, TypeExpr, TypeKind};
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
        let own = |t: &TypeExpr| {
            home(c, t)
                .is_some_and(|home| home == module || res.uses_module.contains(&(home, module)))
        };
        if by.is_some_and(|e| !own(&e.target)) {
            out.insert(module);
        }
    }
    out
}

/// The modules that `module` uses and that add methods to its own types:
/// its `use` of one makes those methods known everywhere.
pub(super) fn taught_by(c: &Compiled, module: usize) -> BTreeSet<usize> {
    let res = &c.resolution;
    let extends = c.file.items.iter().filter_map(|i| match &i.kind {
        ItemKind::Extend(e) => Some((res.module_at(i.span.start), e)),
        _ => None,
    });
    extends
        .filter(|(by, _)| *by != module && res.uses_module.contains(&(module, *by)))
        .filter(|(by, _)| !res.modules[*by].name.starts_with("std."))
        .filter(|(_, e)| home(c, &e.target) == Some(module))
        .map(|(by, _)| by)
        .collect()
}

/// The module the type that `t` names is declared in.
fn home(c: &Compiled, t: &TypeExpr) -> Option<usize> {
    let TypeKind::Named { path, .. } = &t.kind else {
        return None;
    };
    let last = path.segments.last()?.span.start;
    let def = c.resolution.uses.get(&last)?;
    let span = c.resolution.defs[*def].span?;
    Some(c.resolution.module_at(span.start))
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
