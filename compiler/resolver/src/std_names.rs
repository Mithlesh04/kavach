// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The standard library's names in other modules (spec 14.1): its public
//! types everywhere, and the names `use std.time.{Date, utc}` brings in.

use crate::resolver::Resolver;
use crate::{DefId, DefKind};
use kavach_ast::{Code, Ident};
use std::collections::HashMap;

impl Resolver {
    /// The standard library's built-in types, such as `Json` (spec 2.1),
    /// come from modules written in Kavach (`std.json`, added by the
    /// driver). Their public types and interfaces (`LogEvent`) are names in
    /// every other module, unless it has its own; and a variant name that a
    /// program also uses for its own variants stays the program's (write
    /// `Json.Text` then). A name two standard unions share (`FsError.Denied`
    /// and `AiError.Denied`) stays ambiguous: the checker settles it by type.
    pub(crate) fn share_builtin_types(&mut self, scopes: &mut [HashMap<String, DefId>]) {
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
        for b in 0..scopes.len() {
            if !self.modules.names[b].starts_with("std.") {
                continue;
            }
            let types: Vec<(String, DefId)> = scopes[b]
                .iter()
                .filter(|(_, d)| {
                    self.modules.public.contains(d)
                        && matches!(self.res.defs[**d].kind, DefKind::Type | DefKind::Interface)
                })
                .map(|(n, d)| (n.clone(), *d))
                .collect();
            for (m, scope) in scopes.iter_mut().enumerate() {
                if m != b {
                    for (name, def) in &types {
                        scope.entry(name.clone()).or_insert(*def);
                    }
                }
            }
            for (_, def) in &types {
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
