// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Patterns (spec 4.3): the names they bind, and their types. What a
//! `match`'s arms cover is in `coverage.rs`.

mod any_of;

use crate::checker::{Checker, FieldInfo, Shape};
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};

impl Checker<'_> {
    /// Gives every name bound by `p` its type.
    pub(crate) fn bind(&mut self, p: &Pattern, ty: &Ty) {
        if let PatternKind::AnyOf(all) = &p.kind {
            return self.bind_any_of(all, ty);
        }
        if self.refuse_unknown_pattern(p, ty) {
            return;
        }
        match &p.kind {
            PatternKind::Wildcard => {}
            PatternKind::Binding(id) => {
                if let Some(&def) = self.decl.get(&id.span.start) {
                    let ty = self.frozen_bound(ty.clone());
                    self.locals.insert(def, ty);
                }
            }
            PatternKind::Literal(_) | PatternKind::Range { .. } | PatternKind::None
                if self.unsure(p) => {}
            PatternKind::Literal(e) => {
                self.check_exactly(e, ty);
            }
            PatternKind::Range { lo, hi, .. } => {
                self.check_exactly(lo, ty);
                self.check_exactly(hi, ty);
            }
            PatternKind::Tuple(items) => {
                // On an optional, it matches a present tuple (spec 4.3).
                let present = match self.inf.resolve(ty) {
                    Ty::Optional(inner) => {
                        self.unsure(p);
                        Some(*inner)
                    }
                    _ => None,
                };
                let ty = present.as_ref().unwrap_or(ty);
                let parts = self.tuple_parts(p, items, ty);
                for (item, t) in items.iter().zip(&parts) {
                    self.bind(item, t);
                }
            }
            PatternKind::None => {
                let inner = self.fresh();
                if !self.inf.unify(ty, &Ty::Optional(Box::new(inner))) {
                    let shown = self.show(ty);
                    self.error(
                        p.span,
                        Code::Check,
                        format!(
                            "`none` only matches an optional value, and `{shown}` is never `none`"
                        ),
                    );
                }
            }
            // `const`, `let` and `for` take lists and records apart
            // (`destructure.rs`); `match` doesn't yet (spec 1.12).
            PatternKind::List { .. } | PatternKind::Record(_) if self.binding.takes_apart => {
                self.take_apart(p, ty, false, 0)
            }
            PatternKind::List { .. } | PatternKind::Record(_) => {
                self.error(
                    p.span,
                    Code::WrongPlace,
                    "list and record patterns go in `const`, `let` and `for` (spec 1.12)",
                );
            }
            PatternKind::Ok(inner) | PatternKind::Err(inner) if self.unsure(p) => {
                self.bind(inner, &Ty::Error)
            }
            PatternKind::Ok(inner) | PatternKind::Err(inner) => {
                let is_ok = matches!(p.kind, PatternKind::Ok(_));
                match self.inf.shallow(ty) {
                    Ty::Result(ok, err) => self.bind(inner, if is_ok { &ok } else { &err }),
                    Ty::Error => self.bind(inner, &Ty::Error),
                    _ => {
                        self.error(
                            p.span,
                            Code::CanFail,
                            "`ok(…)` and `err(…)` only match a call that can fail",
                        );
                        self.bind(inner, &Ty::Error);
                    }
                }
            }
            PatternKind::Variant { path, fields } => {
                self.bind_variant(p, path, fields.as_deref(), ty)
            }
            PatternKind::Typed(name, t) => {
                self.unsure(p);
                self.bind_typed(p, name, t, ty)
            }
            PatternKind::AnyOf(_) => {}
        }
    }

    /// The types of the parts of tuple pattern `p`, whose patterns are
    /// `items`, on a value of type `ty`.
    pub(crate) fn tuple_parts(&mut self, p: &Pattern, items: &[Pattern], ty: &Ty) -> Vec<Ty> {
        let parts: Vec<Ty> = items.iter().map(|_| self.fresh()).collect();
        if !self.inf.unify(ty, &Ty::Tuple(parts.clone())) {
            let shown = self.show(ty);
            self.error(
                p.span,
                Code::TypeMismatch,
                format!("this tuple pattern can't match `{shown}`"),
            );
        }
        parts
    }

    /// The variant named `name` of the union `ty` is, when the bare name
    /// is ambiguous (several unions have it); reports it otherwise.
    fn variant_by_type(&mut self, name: &Ident, ty: &Ty) -> Option<DefId> {
        let candidates = self.res.ambiguous.get(&name.span.start).cloned()?;
        let candidates = self.imported_variants(&candidates);
        if let [only] = candidates[..] {
            return Some(only);
        }
        let want = self.inf.shallow(ty);
        let found = candidates.iter().copied().find(|c| {
            matches!(self.res.defs[*c].kind, DefKind::Variant { of } if matches!(&want, Ty::Adt(d, _) if *d == of))
        });
        if found.is_none() {
            let unions: Vec<String> = candidates
                .iter()
                .filter_map(|c| match self.res.defs[*c].kind {
                    DefKind::Variant { of } => {
                        Some(format!("`{}.{}`", self.def_name(of), name.name))
                    }
                    _ => None,
                })
                .collect();
            self.error(
                name.span,
                Code::Variant,
                format!(
                    "`{}` is a variant of several types: write {}",
                    name.name,
                    unions.join(" or ")
                ),
            );
        }
        found
    }

    /// Of the variants a bare name may be, those of the program's own types
    /// and of the standard modules it imports: a module brought in only
    /// because the program named one of its variants (`std.devices` for
    /// `NotFound`) doesn't make the name ambiguous. All of them when none
    /// is left.
    pub(crate) fn imported_variants(&self, candidates: &[DefId]) -> Vec<DefId> {
        // A module's `use`s count only in the program's own modules: a
        // standard module uses itself (`use std.devices`).
        let in_std = |def: DefId| {
            (self.res.defs[def].span).is_some_and(|s| {
                self.res.modules[self.res.module_at(s.start)]
                    .name
                    .starts_with("std.")
            })
        };
        let imported: Vec<String> = (self.std_modules.iter())
            .filter(|(alias, _)| !in_std(**alias))
            .map(|(_, m)| format!("std.{m}"))
            .collect();
        let kept: Vec<DefId> = (candidates.iter().copied())
            .filter(|c| {
                let DefKind::Variant { of } = self.res.defs[*c].kind else {
                    return true;
                };
                let Some(span) = self.res.defs[of].span else {
                    return true;
                };
                let module = &self.res.modules[self.res.module_at(span.start)].name;
                !module.starts_with("std.") || imported.contains(module)
            })
            .collect();
        if kept.is_empty() {
            candidates.to_vec()
        } else {
            kept
        }
    }

    /// The variant named `name` of the union `ty`, if it has one.
    fn variant_named(&self, name: &str, ty: &Ty) -> Option<DefId> {
        let Ty::Adt(union, _) = self.inf.shallow(ty) else {
            return None;
        };
        match &self.types.get(&union)?.shape {
            Shape::Union(vs) => vs.iter().find(|v| v.name == name).map(|v| v.def),
            _ => None,
        }
    }

    fn bind_variant(&mut self, p: &Pattern, path: &Path, fields: Option<&[FieldPattern]>, ty: &Ty) {
        // A variant of an optional's type matches a present value (C9).
        let present = match self.inf.resolve(ty) {
            Ty::Optional(inner) => Some(*inner),
            _ => None,
        };
        let ty = present.as_ref().unwrap_or(ty);
        let last = path.segments.last().unwrap();
        // A bare name is first the matched value's own variant: `Denied`
        // in a match on a `FsError` is `FsError.Denied`, even when another
        // union in scope has a `Denied` too (spec 4.3).
        let own = (path.segments.len() == 1)
            .then(|| self.variant_named(&last.name, ty))
            .flatten();
        let def = match own.or_else(|| self.res.uses.get(&last.span.start).copied()) {
            Some(def) => def,
            // A bare name several unions have: the one of the value matched.
            None => match self.variant_by_type(last, ty) {
                Some(def) => def,
                None => return,
            },
        };
        self.pattern_variants.insert(last.span.start, def);
        let DefKind::Variant { of } = self.res.defs[def].kind else {
            // `Customer(name, age)`: a record of that type (spec 4.3),
            // which may not match only when the value may be `none`.
            if present.is_some() {
                self.unsure(p);
            }
            return self.bind_record(p, last, def, fields, ty);
        };
        self.unsure(p);
        // An `Error` holds an error of any type: a pattern names the type
        // and matches only an error of it (spec 5.5, decision 0050).
        let any = matches!(self.inf.resolve(ty), Ty::Builtin("Error", _));
        if any && path.segments.len() == 1 {
            let union = self.def_name(of).to_string();
            self.error(
                p.span,
                Code::Variant,
                format!(
                    "an `Error` can hold any error type: write `{union}.{}`",
                    last.name
                ),
            );
        } else if path.segments.len() == 1 {
            self.bare_variant(last, of);
        }
        let (instance, _) = self.instance(of);
        if !any && !self.inf.unify(ty, &instance) {
            let shown = self.show(ty);
            let union = self.def_name(of).to_string();
            self.error(
                p.span,
                Code::TypeMismatch,
                format!(
                    "`{}` is a variant of `{union}`, but this value is `{shown}`",
                    last.name
                ),
            );
            return;
        }
        let args = match self.inf.resolve(&instance) {
            Ty::Adt(_, args) => args,
            _ => Vec::new(),
        };
        let subst = self.subst_of(of, &args);
        let infos = self.variant_fields(of, def).unwrap_or_default();
        self.mixed_fields(fields.unwrap_or_default(), &infos);
        for (i, fp) in fields.unwrap_or_default().iter().enumerate() {
            let by_name = |name: &str| infos.iter().find(|f| f.name == name);
            let info = match (&fp.name, &fp.pattern.kind) {
                (Some(n), _) => by_name(&n.name),
                (None, PatternKind::Binding(b)) => by_name(&b.name).or(infos.get(i)),
                (None, _) => infos.get(i),
            };
            match info {
                Some(f) => {
                    let t = self.inf.subst(&f.ty, &subst);
                    self.bind(&fp.pattern, &t);
                    // Taken from a secret field, a name holds a secret (8.7).
                    if f.secret {
                        for d in self.bound(&fp.pattern) {
                            self.secret_defs.insert(d);
                        }
                    }
                }
                None => {
                    self.error(
                        fp.pattern.span,
                        Code::UnknownName,
                        format!("`{}` has no such field", last.name),
                    );
                    self.bind(&fp.pattern, &Ty::Error);
                }
            }
        }
    }

    pub(crate) fn variant_fields(&self, union: DefId, variant: DefId) -> Option<Vec<FieldInfo>> {
        match &self.types.get(&union)?.shape {
            Shape::Union(vs) => vs
                .iter()
                .find(|v| v.def == variant)
                .map(|v| v.fields.clone()),
            _ => None,
        }
    }
}
