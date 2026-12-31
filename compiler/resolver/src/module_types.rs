// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types written with a name before them (spec 10.2, 14.1): a module's
//! (`fs.FsError`, `orders.Order`), or a union's variant where `is` and
//! `match` take one (`Shape.Circle`). A name that isn't there is an error
//! here: the checker would take it for any type.

use crate::resolver::Resolver;
use crate::{DefId, DefKind};
use kavach_ast::{Code, Ident, Path, TypeExpr};

impl Resolver {
    /// The type a path of several names writes.
    pub(crate) fn path_type(&mut self, path: &Path) {
        let [first, second, rest @ ..] = path.segments.as_slice() else {
            return;
        };
        let def = self.lookup(&first.name);
        let Some(def) = def else {
            return self.use_type(first);
        };
        if let Some(&m) = self.res.module_defs.get(&def) {
            self.res.uses.insert(first.span.start, def);
            let Some(ty) = self.type_member(m, second) else {
                return;
            };
            // `fs.FsError.NotFound`: a variant of that module's union.
            if let [variant, ..] = rest {
                self.type_variant(&format!("{}.{}", first.name, second.name), ty, variant);
            }
            return;
        }
        self.use_type(first);
        let kind = self.res.defs[def].kind;
        match kind {
            DefKind::Type => self.type_variant(&first.name, def, second),
            // A built-in type named through a module with no file of its
            // own, which the runtime provides whole.
            DefKind::Import if self.builtin_type(second) => {}
            DefKind::Import => {
                let message = format!("module `{}` has no type `{}`", first.name, second.name);
                self.error(second.span, Code::UnknownName, message);
            }
            DefKind::Builtin => {
                let message = format!("`{}` has no type `{}`", first.name, second.name);
                self.error(second.span, Code::UnknownName, message);
            }
            DefKind::GenericParam => {
                let message = format!(
                    "`{0}` is a type parameter, so it has no parts: write `{0}` alone (spec 2.9)",
                    first.name
                );
                self.error(second.span, Code::UnknownName, message);
            }
            _ => {}
        }
    }

    /// The type `name` of module `m`, reported when it has none.
    pub(crate) fn type_member(&mut self, m: usize, name: &Ident) -> Option<DefId> {
        if let Some(def) = self.member(m, name) {
            if matches!(self.res.defs[def].kind, DefKind::Fn | DefKind::Local { .. }) {
                let message = format!("`{}` is a value, not a type", name.name);
                self.error(name.span, Code::Check, message);
                return None;
            }
            return Some(def);
        }
        // A built-in type named through its standard module,
        // `regex.Regex`: the module's file doesn't declare it, the
        // language does.
        if self.builtin_type(name) {
            return None;
        }
        // `member` leaves a standard module's other names to the checker,
        // as the runtime has functions of its own there; it has no types.
        let module = &self.modules.names[m];
        if module.starts_with("std.") {
            let message = format!("module `{module}` has no type `{}`", name.name);
            let message = self.with_suggestion(message, m, &name.name);
            self.error(name.span, Code::UnknownName, message);
        }
        None
    }

    /// `message`, with the public name of module `m` closest to `name`.
    pub(crate) fn with_suggestion(&self, message: String, m: usize, name: &str) -> String {
        let public = (self.modules.own[m].iter())
            .filter(|(_, d)| self.modules.public.contains(d))
            .map(|(n, _)| n);
        // `regex.Regx`: the runtime's types are not among its names.
        let builtin = |s: &String| {
            self.lookup(s)
                .is_some_and(|d| self.res.defs[d].kind == DefKind::Builtin)
        };
        let close =
            crate::naming::closest(name, public).or_else(|| self.suggest(name).filter(builtin));
        match close {
            Some(s) => format!("{message}; did you mean `{s}`?"),
            None => message,
        }
    }

    /// Links `name` when it is a built-in type; whether it is one.
    fn builtin_type(&mut self, name: &Ident) -> bool {
        let Some(def) = self.lookup(&name.name) else {
            return false;
        };
        let builtin = self.res.defs[def].kind == DefKind::Builtin;
        if builtin {
            self.res.uses.insert(name.span.start, def);
        }
        builtin
    }

    /// `m is Text`, where `Text` is a variant of one union: says to write
    /// its union's name too (spec 2.6). Whether it did.
    pub(crate) fn bare_variant_type(&mut self, ident: &Ident) -> bool {
        let Some([id]) = self.variants.get(&ident.name).map(Vec::as_slice) else {
            return false;
        };
        let Some(union) = (self.union_variants.iter())
            .find(|(_, vs)| vs.values().any(|v| v == id))
            .map(|(u, _)| self.res.defs[*u].name.clone())
        else {
            return false;
        };
        let name = &ident.name;
        let write = match self.testing {
            true => format!("`{union}.{name}` (spec 2.6)"),
            false => format!("`{union} only {name}` (spec 2.24)"),
        };
        let message = format!("`{name}` is a variant of `{union}`: write {write}");
        self.error(ident.span, Code::Variant, message);
        true
    }

    /// The type a value is tested against: `x is T`, or `s: T` in a
    /// `match`.
    pub(crate) fn tested_type(&mut self, t: &TypeExpr) {
        let outer = std::mem::replace(&mut self.testing, true);
        self.type_expr(t);
        self.testing = outer;
    }

    /// `Shape.Circle`: `variant` of the union `ty`, written as `shown`.
    fn type_variant(&mut self, shown: &str, ty: DefId, variant: &Ident) {
        let known = (self.union_variants.get(&ty)).is_some_and(|vs| vs.contains_key(&variant.name));
        let name = &variant.name;
        if !known {
            let message = format!(
                "`{shown}` has no variant `{name}`{}",
                self.res.refusal_note(ty)
            );
            self.error(variant.span, Code::UnknownName, message);
        } else if !self.testing {
            let message = format!(
                "`{shown}.{name}` is a variant, not a type: write `{shown} only {name}` (spec 2.24)"
            );
            self.error(variant.span, Code::WrongPlace, message);
        }
    }
}
