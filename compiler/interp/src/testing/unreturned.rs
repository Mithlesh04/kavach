// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report's "never reached" (spec 11.7): the variants of an error
//! type that the program declares and never makes. A caller handles a
//! case that can't happen, or the code that should give it is missing.

use crate::interp::Interp;
use kavach_ast::{FnDecl, ItemKind, TypeBody, TypeExpr, TypeKind};
use kavach_resolver::DefId;
use std::collections::HashSet;

impl<'a> Interp<'a> {
    /// `billing.kav:88   BankError.Frozen`, for each such variant of the
    /// error types of `module`'s functions, or of the whole program's.
    pub(super) fn never_returned(&self, module: Option<usize>) -> Vec<String> {
        let res = &self.c.resolution;
        let own = |f: &&&FnDecl| self.c.is_own(f.name.span.start);
        let mut failing: HashSet<DefId> = HashSet::new();
        let methods = self.methods.values().flat_map(|m| m.values());
        let extended = self.ext_methods.values().flat_map(|m| m.values());
        for f in (self.fns.values().chain(methods).chain(extended)).filter(own) {
            self.unions_of(f.errors.as_ref(), &mut failing);
        }
        // What only a capability or an interface declares may come from an
        // implementation elsewhere, or from Kavach (`Denied`, 8.2).
        let mut open: HashSet<DefId> = HashSet::new();
        for item in self.c.own_items() {
            let declared = match &item.kind {
                ItemKind::Interface(i) => &i.methods,
                ItemKind::Capability(c) => &c.methods,
                _ => continue,
            };
            for m in declared {
                if let ItemKind::Fn(f) = &m.kind {
                    self.unions_of(f.errors.as_ref(), &mut open);
                }
            }
        }
        let made: HashSet<DefId> = res.variant_uses.values().copied().collect();
        let mut found = Vec::new();
        for (def, union) in &self.unions {
            let at = union.name.span.start;
            let checked = failing.contains(def)
                && !open.contains(def)
                && self.c.is_own(at)
                && self.is_of(module, at);
            let TypeBody::Union(variants) = &union.body else {
                continue;
            };
            // One with a value is made from it: `Status(404)` (2.6).
            for v in variants.iter().filter(|v| checked && v.value.is_none()) {
                let declared = |d: &DefId| res.defs[*d].span == Some(v.name.span);
                if !made.iter().any(declared) {
                    found.push((v.name.span.start, &union.name.name, &v.name.name));
                }
            }
        }
        found.sort();
        (found.into_iter())
            .map(|(at, union, variant)| {
                let (path, line) = self.c.shown_location(at);
                format!("{path}:{line}   {union}.{variant} is declared but never returned")
            })
            .collect()
    }

    /// The program's unions that `errors`, what stands after `!`, names.
    fn unions_of(&self, errors: Option<&TypeExpr>, into: &mut HashSet<DefId>) {
        match errors.map(|t| &t.kind) {
            Some(TypeKind::Named { path, .. }) => {
                let last = path.segments.last().map(|s| s.span.start);
                if let Some(def) = last.and_then(|at| self.c.resolution.uses.get(&at)) {
                    into.insert(*def);
                }
            }
            Some(TypeKind::Union(members)) => {
                members.iter().for_each(|m| self.unions_of(Some(m), into));
            }
            _ => {}
        }
    }
}
