// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `partial User` (spec 2.24): an anonymous record of `User`'s fields,
//! each one that may be left out, given a value or cleared. Its values
//! know which fields were given: `changes.has(nick)`, and `u with changes`
//! sets those on a copy of `u`.

use crate::checker::{Checker, Shape};
use crate::ty::{Made, MadeFrom, Ty};
use kavach_ast::*;
use std::sync::Arc;

impl Checker<'_> {
    /// `partial base`, written as `t`.
    pub(crate) fn partial_type(
        &mut self,
        t: &TypeExpr,
        base: &TypeExpr,
        self_ty: Option<&Ty>,
    ) -> Ty {
        let lowered = self.lower(base, self_ty);
        let Some((fields, from)) = self.fields_to_make_from(&lowered, base.span, "partial", &[])
        else {
            return Ty::Error;
        };
        let mut fs: Vec<(String, Ty)> = Vec::new();
        let mut clearable = Vec::new();
        for f in &fields {
            // A field already optional stays `T?`, and can be cleared.
            let ty = match self.inf.resolve(&f.ty) {
                Ty::Optional(_) => {
                    clearable.push(f.name.clone());
                    f.ty.clone()
                }
                _ => Ty::Optional(Box::new(f.ty.clone())),
            };
            fs.push((f.name.clone(), ty));
        }
        let order = fs.iter().map(|(n, _)| n.clone()).collect();
        self.made.facts.note_order(t.span.start, order);
        fs.sort_by(|a, b| a.0.cmp(&b.0));
        let made = MadeFrom {
            written: format!("partial {}", self.show_in(&lowered)),
            record: from,
            defaults: fields.iter().map(|f| f.name.clone()).collect(),
            secret: (fields.iter().filter(|f| f.secret))
                .map(|f| f.name.clone())
                .collect(),
            json: crate::made_types::json_names(&fields),
            partial: Some(clearable),
        };
        let ty = Ty::Anon(fs, Made(Some(Arc::new(made))));
        (self.made.facts.types).insert((t.span.start, t.span.end), ty.clone());
        ty
    }

    /// The fields of `ty` that can be cleared, when it is a `partial`
    /// type; `None` for another type.
    pub(crate) fn clearable_in(&self, ty: &Ty) -> Option<Vec<String>> {
        match self.inf.resolve_keep(ty) {
            Ty::Anon(_, made) => made.0.and_then(|m| m.partial.clone()),
            _ => None,
        }
    }

    /// The type a value given to field `name`, of type `ft`, must have: on
    /// a `partial` type, `R`'s own field type, so only a field optional in
    /// `R` takes `none` (spec 2.24).
    pub(crate) fn partial_want(&self, made: &Made, name: &str, ft: &Ty) -> Ty {
        match self.inf.resolve(ft) {
            Ty::Optional(inner) if made.is_partial() && !made.can_clear(name) => *inner,
            _ => ft.clone(),
        }
    }

    /// `changes.name = v`: the type `v` must have when `base`, the value
    /// before `.name`, is a `partial` one (spec 2.24).
    pub(crate) fn partial_slot(&self, base: &Expr, name: &Ident) -> Option<Ty> {
        let (_, recorded) = (self.expr_types.iter().rev()).find(|(sp, _)| *sp == base.span)?;
        let Ty::Anon(fs, made) = self.inf.resolve(recorded) else {
            return None;
        };
        let (_, ft) = fs.iter().find(|(n, _)| *n == name.name)?;
        made.is_partial()
            .then(|| self.partial_want(&made, &name.name, ft))
    }

    /// `changes.has(nick)`: whether field `nick` of a `partial` value was
    /// given a value or cleared; `None` when `recv` isn't one.
    pub(crate) fn has_call(&mut self, e: &Expr, recv: &Ty, args: &[Arg]) -> Option<Ty> {
        let Ty::Anon(fs, made) = self.inf.resolve(recv) else {
            return None;
        };
        if !made.is_partial() {
            return None;
        }
        let field = match args {
            [Arg { name: None, value }] => match &value.kind {
                ExprKind::Name(id) => Some(id),
                _ => None,
            },
            _ => None,
        };
        let Some(field) = field else {
            let message = "`has` takes the name of one field: `changes.has(nick)` (spec 2.24)";
            self.error(e.span, Code::Arguments, message);
            return Some(Ty::Error);
        };
        if !fs.iter().any(|(n, _)| *n == field.name) {
            let message = format!(
                "`{}` has no field `{}`",
                self.show(&Ty::Anon(fs.clone(), made.clone())),
                field.name
            );
            self.error(field.span, Code::NoField, message);
            return Some(Ty::Error);
        }
        self.made.facts.has.insert((e.span.start, e.span.end));
        Some(Ty::Prim(crate::ty::Prim::Bool))
    }

    /// `x with changes`, where `changes` is a `partial` value: a copy of
    /// `x` with each field given or cleared in `changes` (spec 2.24).
    pub(crate) fn with_changes(&mut self, base: &Expr, changes: &Expr) -> Ty {
        let t = self.value(base, None);
        let ct = self.value(changes, None);
        let shown = self.show(&ct);
        let (given, marks) = match self.inf.resolve(&ct) {
            Ty::Anon(fs, made) if made.is_partial() => (fs, made),
            Ty::Error => return Ty::Error,
            _ => {
                let message = format!(
                    "`with` takes `{{ … }}` or a `partial` value, and `{shown}` isn't one (spec 2.24)"
                );
                self.error(changes.span, Code::TypeMismatch, message);
                return Ty::Error;
            }
        };
        let (own, plain) = match self.inf.resolve(&t) {
            Ty::Anon(fs, made) => {
                let own = (fs.iter())
                    .map(|(n, t)| (n.clone(), t.clone(), made.is_secret(n)))
                    .collect::<Vec<_>>();
                (own, Ty::Anon(fs, made))
            }
            Ty::Adt(def, args) => match self.types.get(&def).map(|i| i.shape.clone()) {
                Some(Shape::Record(infos)) => {
                    let subst = self.subst_of(def, &args);
                    let fs = (infos.iter())
                        .map(|f| (f.name.clone(), self.inf.subst(&f.ty, &subst), f.secret))
                        .collect();
                    (fs, Ty::Adt(def, args))
                }
                _ => return self.not_a_record_with(base, &t),
            },
            Ty::Error => return Ty::Error,
            _ => return self.not_a_record_with(base, &t),
        };
        let whole = self.show(&t);
        for (name, ty) in given {
            let Some((_, field, secret)) = own.iter().find(|(n, ..)| *n == name) else {
                let message = format!(
                    "`{whole}` has no field `{name}`, and the changes, `{shown}`, have it: `with` can't set it (spec 2.24)"
                );
                self.error(changes.span, Code::NoField, message);
                continue;
            };
            let want = match self.inf.resolve(field) {
                Ty::Optional(_) => field.clone(),
                _ => Ty::Optional(Box::new(field.clone())),
            };
            if !self.inf.unify(&ty, &want) {
                let message = format!(
                    "field `{name}` is {} in `{whole}`, and {} in the changes, `{shown}` (spec 2.24)",
                    crate::op_impls::a_shown(&self.show(field)),
                    crate::op_impls::a_shown(&self.show(&ty))
                );
                self.error(changes.span, Code::TypeMismatch, message);
            }
            // As when the record is made (spec 8.7).
            if marks.is_secret(&name) && !secret {
                let message = format!(
                    "`{name}` is secret in the changes, `{shown}`, so it can't go into the field `{name}` of `{whole}`, which isn't `secret`; leave it out with `.without({name})`, or mark the field `secret` (spec 8.7)"
                );
                self.error(changes.span, Code::Secret, message);
            }
        }
        // A new value, not frozen (spec 2.20).
        match self.inf.shallow_keep(&t) {
            Ty::Frozen(..) => plain,
            _ => t,
        }
    }

    fn not_a_record_with(&mut self, base: &Expr, t: &Ty) -> Ty {
        if !self.inf.is_open(t) {
            self.error(base.span, Code::TypeMismatch, "`with` needs a record value");
        }
        Ty::Error
    }
}
