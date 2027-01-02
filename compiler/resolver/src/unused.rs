// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names declared and never used (spec 1.4, 10.1): a warning, so code
//! being written still runs. A name starting with `_` says it is unused
//! on purpose. Only the program's own modules are looked at, not the
//! standard library's or a dependency's.

use crate::resolver::Resolver;
use crate::{DefKind, Diagnostic, UnusedMethod};
use kavach_ast::Code;
use kavach_ast::{File, Item, ItemKind};
use std::collections::HashSet;

impl Resolver {
    /// Notes `name`, written after a `.` in the program's own code.
    pub(crate) fn member_named(&mut self, name: &str) {
        let module = &self.res.modules[self.modules.current];
        if module.package.is_empty() && !module.name.starts_with("std.") {
            self.members.insert(name.to_string());
        }
    }

    /// The methods that are unused unless a call reaches them (10.1),
    /// which the checker finds out, as it knows each value's type. None
    /// for a method an interface asks for, one a library offers, or a
    /// program that looks at its types' members, with `Order.members()`
    /// or `x.has_member("pay")` (14.32).
    pub(crate) fn find_unused_methods(&mut self, file: &File) {
        let looked_at = ["members", "has_member"]
            .iter()
            .any(|m| self.members.contains(*m));
        if !self.res.errors.is_empty() || looked_at {
            return;
        }
        let mut methods: Vec<(&Item, &str)> = Vec::new();
        for item in &file.items {
            match &item.kind {
                ItemKind::Type(t) => {
                    if let kavach_ast::TypeBody::Record(r) = &t.body {
                        methods.extend(r.methods.iter().map(|m| (m, t.name.name.as_str())));
                    }
                }
                ItemKind::Extend(e) => methods.extend(e.methods.iter().map(|m| (m, ""))),
                _ => {}
            }
        }
        let fixed = crate::fixed_signatures(file);
        // As for functions (below).
        let tested = !self.res.modules.first().is_some_and(|m| m.library)
            && !(self.modules.own.first()).is_some_and(|o| o.contains_key("main"));
        let mut found = Vec::new();
        for (m, ty) in methods {
            let ItemKind::Fn(f) = &m.kind else { continue };
            let name = f.name.name.split('#').next().unwrap_or_default();
            let at = self.res.module_at(f.name.span.start);
            if name.starts_with('_')
                || (name == "len" && self.members.contains("#"))
                || fixed.contains(&f.name.span.start)
                || f.body.is_none()
                || !self.own_module(f.name.span.start)
                || (m.is_pub && self.res.modules[at].library)
                || (tested && at == 0)
            {
                continue;
            }
            let shown = match ty {
                "" => name.to_string(),
                ty => format!("{ty}.{name}"),
            };
            let message = match m.is_pub {
                true => format!(
                    "`{shown}` is `pub`, but nothing in this package calls it: remove it (spec 10.1)"
                ),
                false => format!(
                    "`{shown}` is never called: remove it, or start its name with `_` if that is on purpose"
                ),
            };
            found.push(UnusedMethod {
                named: self.members.contains(name),
                warning: Diagnostic {
                    code: Code::Unused,
                    message,
                    span: f.name.span,
                },
            });
        }
        self.res.unused_methods = found;
    }

    pub(crate) fn warn_unused(&mut self) {
        // A misspelled use (`totl`) leaves its name unused: the error says
        // it all, so no warning joins it.
        if !self.res.errors.is_empty() {
            return;
        }
        let used: HashSet<usize> = self.res.uses.values().copied().collect();
        // Each module's own functions, types and constants (10.1).
        let top: HashSet<usize> = self
            .modules
            .own
            .iter()
            .flat_map(|o| o.values().copied())
            .collect();
        // An entry file without `main` is a file of functions `kavach
        // test` checks (spec 11): they are what it is for.
        let tested = !self.res.modules.first().is_some_and(|m| m.library)
            && self
                .modules
                .own
                .first()
                .is_some_and(|o| !o.contains_key("main"));
        // `let total = total + i` in a loop: a new `total` (spec 1.4).
        let hides_a_let = |id: &usize| {
            let kind = self.res.hides.get(id).map(|&o| self.res.defs[o].kind);
            kind == Some(DefKind::Local { mutable: true })
        };
        // `type P = Point` makes a variant, where the type `Point` was
        // most likely meant: the error at a use of `P` says so (2.6).
        let meant: HashSet<&str> = (self.union_variants.values())
            .filter(|vs| vs.len() == 1)
            .flat_map(|vs| vs.keys().map(String::as_str))
            .collect();
        let mut found = Vec::new();
        for (id, d) in self.res.defs.iter().enumerate() {
            let declared = matches!(d.kind, DefKind::Fn | DefKind::Type) && top.contains(&id);
            if !(matches!(d.kind, DefKind::Local { .. }) || declared)
                || d.name.starts_with('_')
                || used.contains(&id)
                || (d.kind == DefKind::Type && meant.contains(d.name.as_str()))
                || self.modules.out.contains(&id)
                || (d.kind == DefKind::Fn && d.name == "main")
            {
                continue;
            }
            let Some(span) = d.span else { continue };
            // An `inout` parameter is a variable, but a parameter's own
            // rule decides (`unused_params.rs`).
            if self.param_spans.contains(&span.start) {
                continue;
            }
            let at = self.res.module_at(span.start);
            let module = &self.res.modules[at];
            if module.name.starts_with("std.")
                || !module.package.is_empty()
                || (tested && at == 0 && d.kind == DefKind::Fn)
            {
                continue;
            }
            let message = if self.modules.public.contains(&id) {
                // `pub`: used by none of the package's modules.
                let out = match module.library {
                    true => ", or make it `pub(out)` if other packages use it",
                    false => "",
                };
                format!(
                    "`{}` is `pub`, but nothing in this package uses it: remove it{out} (spec 10.1)",
                    d.name
                )
            } else if hides_a_let(&id) {
                format!(
                    "`{0}` is never used: this makes a new `{0}`, hiding the one declared above. To change that one, write `{0} = …` without `let` (spec 1.4)",
                    d.name
                )
            } else {
                format!(
                    "`{}` is never used: remove it, or start its name with `_` if that is on purpose",
                    d.name
                )
            };
            found.push(Diagnostic {
                code: Code::Unused,
                message,
                span,
            });
        }
        self.res.warnings.extend(found);
    }
}
