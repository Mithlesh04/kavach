// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The type of a name used as a value: a local, a function, a type
//! through which a variant or constructor is reached, a field inside an
//! `invariant`, and the tags of literals, which can't stand alone.

use crate::checker::{Checker, FnSig, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

impl Checker<'_> {
    pub(crate) fn name(&mut self, id: &Ident, expected: Option<&Ty>) -> Ty {
        if let Some(candidates) = self.res.ambiguous.get(&id.span.start).cloned() {
            let want = expected.map(|t| self.inf.shallow(t));
            for c in &candidates {
                if let DefKind::Variant { of } = self.res.defs[*c].kind
                    && matches!(&want, Some(Ty::Adt(d, _)) if *d == of)
                {
                    self.bare_variant(id, of);
                    return self.instance(of).0;
                }
            }
            let unions: Vec<String> = (self.imported_variants(&candidates).iter())
                .filter_map(|c| match self.res.defs[*c].kind {
                    DefKind::Variant { of } => Some(format!("`{}.{}`", self.def_name(of), id.name)),
                    _ => None,
                })
                .collect();
            self.error(
                id.span,
                Code::Variant,
                format!(
                    "`{}` is a variant of several types: write {}",
                    id.name,
                    unions.join(" or ")
                ),
            );
            return Ty::Error;
        }
        let Some(&def) = self.res.uses.get(&id.span.start) else {
            return Ty::Error;
        };
        match self.res.defs[def].kind {
            DefKind::Local { .. } | DefKind::Param => {
                self.locals.get(&def).cloned().unwrap_or(Ty::Error)
            }
            DefKind::Result => self.ctx.as_ref().map_or(Ty::Error, |c| c.result.clone()),
            DefKind::Field => self.record_field(&id.name).unwrap_or(Ty::Error),
            // A C variable: its address, a `Ptr` (spec 10.7).
            DefKind::Fn if self.c_vars.contains(&def) => {
                self.c_variable_needs_unsafe(&id.name, id.span);
                self.fns.get(&def).map_or(Ty::Error, |sig| sig.ret.clone())
            }
            DefKind::Fn => match self.fns.get(&def).cloned() {
                Some(sig) => self.function_value(def, &sig, HashMap::new(), id),
                None => Ty::Error,
            },
            DefKind::Variant { of } => {
                let has_fields = self.variant_fields(of, def).is_some_and(|f| !f.is_empty());
                if has_fields {
                    self.variant_needs_fields(of, id);
                } else {
                    self.bare_variant(id, of);
                }
                self.instance(of).0
            }
            kind @ (DefKind::Type | DefKind::Interface | DefKind::Capability | DefKind::Agent) => {
                let name = &id.name;
                let why = match kind {
                    DefKind::Agent => {
                        format!("an agent, not a value: start one with `{name}.start()` (spec 8.8)")
                    }
                    DefKind::Capability => format!(
                        "a capability, not a value: call its methods, `{name}.method(…)` (spec 8.1)"
                    ),
                    DefKind::Interface => format!(
                        "an interface, not a value: make one of a type that has it, `type Name: {name} {{ … }}` (spec 2.8)"
                    ),
                    _ => format!("a type, not a value: create one with `{name}(…)`"),
                };
                self.error(id.span, Code::WrongPlace, format!("`{name}` is {why}"));
                Ty::Error
            }
            DefKind::Module => {
                self.error(
                    id.span,
                    Code::WrongPlace,
                    format!(
                        "`{0}` is a module, not a value: use one of its names, like `{0}.name`",
                        id.name
                    ),
                );
                Ty::Error
            }
            // `count` and `held` in a `limit` rule (spec 8.3).
            DefKind::Builtin
                if matches!(
                    self.res.defs[def].name.as_str(),
                    "count" | "tokens" | "held"
                ) =>
            {
                Ty::Prim(Prim::Int)
            }
            // `cost` in `limit Ai`: US dollars (spec 8.3).
            DefKind::Builtin if self.res.defs[def].name == "cost" => Ty::Prim(Prim::Decimal),
            // A number parameter is a constant `Int` (spec 2.9).
            DefKind::GenericParam if self.is_num_param(def) => Ty::Prim(Prim::Int),
            DefKind::GenericParam => {
                self.error(
                    id.span,
                    Code::WrongPlace, format!(
                        "`{}` is a type parameter, not a value: it names the type a call gives it (spec 2.9)",
                        id.name
                    ),
                );
                Ty::Error
            }
            // `use std.json`: the module, not a value (spec 10.2).
            DefKind::Import
                if self.std_modules.contains_key(&def)
                    || self.res.module_defs.contains_key(&def) =>
            {
                self.error(
                    id.span,
                    Code::WrongPlace,
                    format!(
                        "`{0}` is a module, not a value: use one of its names, like `{0}.name`",
                        id.name
                    ),
                );
                Ty::Error
            }
            // A function a `use std.fs.{read_text}` names was refused at
            // its `use` (spec 14.1).
            DefKind::Import => Ty::Error,
            DefKind::Builtin => self.builtin_value(id),
            // A tag goes right before its text (spec 10.15).
            DefKind::Literal => {
                self.error(id.span, Code::Check, format!("`{0}` is a tag for literals: write the text right after it, `{0}\"…\"` (spec 10.15)", id.name));
                Ty::Error
            }
        }
    }

    /// Function `def`, with signature `sig`, used as a value where it is
    /// named `id` (spec 3.4); `subst` holds its type's own parameters.
    fn function_value(
        &mut self,
        def: DefId,
        sig: &FnSig,
        mut subst: HashMap<DefId, Ty>,
        id: &Ident,
    ) -> Ty {
        if sig.params.iter().any(|p| p.inout) {
            let message = format!(
                "`{}` has `inout` parameters, so it can't be a function value (spec 3.9)",
                id.name
            );
            self.error(id.span, Code::WrongPlace, message);
            return Ty::Error;
        }
        if sig.ret_secret {
            let message = format!(
                "`{}` gives a secret (`-> secret …`), and a function type can't say so, so it can't be a function value: call it where its result is needed (spec 8.7)",
                id.name
            );
            self.error(id.span, Code::Secret, message);
            return Ty::Error;
        }
        // A function used as a value may be called later.
        self.note_fn(def, id.span);
        // Its bounds, as at a call of it: `prices.map(with_tax)`.
        for (g, bounds) in &sig.generics {
            let t = self.fresh();
            self.check_number_bound(*g, &t, id.span);
            self.iface_bounds(bounds, &t, id.span);
            subst.insert(*g, t);
        }
        let mut args: Vec<_> = subst.iter().map(|(g, t)| (*g, t.clone())).collect();
        args.sort_by_key(|(g, _)| *g);
        (self.sizes.written.values).push((self.current_fn, def, args.clone(), id.span));
        (self.sizes.written.calls).push((self.current_fn, def, args, id.span));
        let params = (sig.params.iter())
            .map(|p| self.inf.subst(&p.ty, &subst))
            .collect();
        let ret = self.inf.subst(&sig.ret, &subst);
        // Its errors are part of its type (spec 3.4).
        let ret = match &sig.errors {
            Some(err) => Ty::Result(Box::new(ret), Box::new(self.inf.subst(err, &subst))),
            None => ret,
        };
        Ty::Fn(params, Box::new(ret), None)
    }

    /// `Money.double` used as a value: a function of type `def` that takes
    /// no `self` (spec 2.5, 3.4). `None` for any other name.
    pub(crate) fn type_function(&mut self, def: DefId, name: &Ident) -> Option<Ty> {
        if self.res.defs[def].kind != DefKind::Type {
            return None;
        }
        let sig = self.methods.get(&def)?.get(&name.name)?.clone();
        let own = sig.def.filter(|_| !sig.has_self)?;
        self.method_calls.insert(name.span.start, own);
        self.check_method_access(def, &sig, name);
        let (_, subst) = self.instance(def);
        for (g, t) in &subst {
            self.check_type_bounds(*g, t, name.span);
        }
        Some(self.function_value(own, &sig, subst, name))
    }

    fn record_field(&self, name: &str) -> Option<Ty> {
        match &self.types.get(&self.record?)?.shape {
            Shape::Record(fields) => fields.iter().find(|f| f.name == name).map(|f| f.ty.clone()),
            _ => None,
        }
    }

    /// The error for variant `id` of `union`, which has fields, used as a
    /// value with none given: `Invalid`, or `SaveError.Invalid`.
    pub(crate) fn variant_needs_fields(&mut self, union: DefId, id: &Ident) {
        let (union, name) = (self.def_name(union).to_string(), &id.name);
        let message = format!("`{name}` has fields: write `{union}.{name}(…)` with them");
        self.error(id.span, Code::Arguments, message);
    }
}

impl Checker<'_> {
    /// A variant written without its union's name: always an error, which
    /// says what to write (decision 0070).
    pub(crate) fn bare_variant(&mut self, id: &Ident, of: kavach_resolver::DefId) {
        let library = (self.res.defs[of].span).is_some_and(|s| {
            (self.res.modules[self.res.module_at(s.start)].name).starts_with("std.")
        });
        // Rust's `Err`, not the library's variant of that name.
        if library && matches!(id.name.as_str(), "Ok" | "Err") {
            let message = format!(
                "Kavach has no `{}`: a function that can fail, `-> Int ! Error`, gives its value as it is and fails with `fail`; its caller writes `catch` (spec 5)",
                id.name
            );
            return self.error(id.span, Code::NotKavach, message);
        }
        let union = self.def_name(of).to_string();
        self.error(
            id.span,
            Code::Variant,
            format!(
                "`{}` is a variant of `{union}`: write `{union}.{}` (spec 2.6)",
                id.name, id.name
            ),
        );
    }
}
