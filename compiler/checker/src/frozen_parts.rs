// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The parts of a value frozen all the way down stay frozen (spec 2.20):
//! a field, a tuple's part, an item or a slice read out of it, a `for`
//! loop's item, the names a pattern takes it apart into, and the items a
//! method gives or hands to a function.

use crate::checker::{Checker, FnSig, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Expr;
use kavach_resolver::DefId;
use std::collections::HashMap;

impl Checker<'_> {
    /// Whether `t` is frozen all the way down (an optional one too, as
    /// `x?.field` reads it).
    pub(crate) fn deep_frozen(&self, t: &Ty) -> bool {
        match self.inf.shallow_keep(t) {
            Ty::Frozen(_, deep, _) => deep,
            Ty::Optional(x) => self.deep_frozen(&x),
            _ => false,
        }
    }

    /// `part`, read out of `base`: frozen too when `base` is frozen all
    /// the way down.
    pub(crate) fn part_of(&self, base: &Expr, part: Ty) -> Ty {
        if !self.frozen.used {
            return part;
        }
        match self.type_at(base.span) {
            Some(t) if self.deep_frozen(&t) => self.frozen_part(part),
            _ => part,
        }
    }

    /// `t`, given by method `name` of `base`: frozen too when `base` is
    /// frozen all the way down and the method gives back its items
    /// (`xs.first()`, `m.values()`), not a value the call makes
    /// (`xs.map(f)`, `xs.len()`).
    pub(crate) fn method_part(&self, base: &Expr, name: &str, t: Ty) -> Ty {
        if !self.frozen.used || matches!(name, "freeze" | "unfreeze") {
            return t;
        }
        let recv = match self.type_at(base.span) {
            Some(r) if self.deep_frozen(&r) => self.inf.resolve(&r),
            _ => return t,
        };
        // A method added with `extend<T> [T]` (spec 2.5) gives items when
        // its result holds the extend's parameters; a built-in one, when
        // the catalog's result holds the receiver's type arguments.
        let gives = match self.collection_ext(&recv, name) {
            Some((sig, subst)) => (self.inf.params(&sig.ret).iter()).any(|p| subst.contains_key(p)),
            None => crate::catalog::gives_items(&recv, name).unwrap_or(matches!(
                (&recv, name),
                (Ty::List(_), "sort" | "min" | "max")
            )),
        };
        match gives {
            true => self.frozen_part(t),
            false => t,
        }
    }

    /// Whether `base`, a method's receiver already checked, is frozen
    /// all the way down.
    pub(crate) fn frozen_receiver(&self, base: &Expr) -> bool {
        self.frozen.used && (self.type_at(base.span)).is_some_and(|t| self.deep_frozen(&t))
    }

    /// The parameters `params` of built-in method `name` of `base`: a
    /// function given to it gets the items frozen too when `base` is
    /// frozen all the way down (spec 2.20), so `orders.map(o => o)`'s
    /// `o` is a `Frozen<Order>`.
    pub(crate) fn items_frozen_in(
        &self,
        base: &Expr,
        recv: &Ty,
        name: &str,
        params: Vec<Ty>,
    ) -> Vec<Ty> {
        if !matches!(recv, Ty::List(_) | Ty::Map(..) | Ty::Set(_)) || !self.frozen_receiver(base) {
            return params;
        }
        let holds = crate::catalog::items_given_to_fns(recv, name);
        (params.into_iter().enumerate())
            .map(|(i, p)| match (self.inf.shallow_keep(&p), holds.get(i)) {
                (Ty::Fn(ps, r, limit), Some(h)) => {
                    let ps = (ps.into_iter().enumerate())
                        .map(|(j, t)| match h.get(j) {
                            Some(true) => self.frozen_part(t),
                            _ => t,
                        })
                        .collect();
                    Ty::Fn(ps, r, limit)
                }
                _ => p,
            })
            .collect()
    }

    /// `sig`, a method added with `extend<T> [T]` (spec 2.5) called on
    /// `base` with `subst` for the extend's parameters: as
    /// `items_frozen_in`, a function it takes gets frozen items, those of
    /// its parameters that hold the extend's parameters.
    pub(crate) fn ext_items_frozen(
        &self,
        base: &Expr,
        mut sig: FnSig,
        subst: &HashMap<DefId, Ty>,
    ) -> FnSig {
        if !self.frozen_receiver(base) {
            return sig;
        }
        for p in &mut sig.params {
            if let Ty::Fn(ps, r, limit) = self.inf.shallow_keep(&p.ty) {
                let item = |t: &Ty| self.inf.params(t).iter().any(|q| subst.contains_key(q));
                let ps = (ps.into_iter())
                    .map(|t| match item(&t) {
                        true => self.frozen_part(self.inf.subst(&t, subst)),
                        false => t,
                    })
                    .collect();
                p.ty = Ty::Fn(ps, r, limit);
            }
        }
        sig
    }

    /// A part of type `t` of a value frozen all the way down: frozen, with
    /// no key, when it could change in place; an optional's value frozen
    /// inside it; anything else as it is.
    pub(crate) fn frozen_part(&self, t: Ty) -> Ty {
        let frozen = |t| Ty::Frozen(Box::new(t), true, None);
        match self.inf.shallow_keep(&t) {
            Ty::Optional(x) => Ty::Optional(Box::new(self.frozen_part(*x))),
            Ty::List(_)
            | Ty::Map(..)
            | Ty::Set(_)
            | Ty::Tuple(_)
            | Ty::Anon(..)
            | Ty::Sized(..)
            | Ty::Prim(Prim::Bytes) => frozen(t),
            Ty::Adt(def, _) => match self.types.get(&def).map(|i| &i.shape) {
                Some(Shape::Record(_)) => frozen(t),
                Some(Shape::Union(vs)) if vs.iter().any(|v| !v.fields.is_empty()) => frozen(t),
                _ => t,
            },
            _ => t,
        }
    }

    /// Runs `bind` with the names it binds frozen as parts (`frozen_bound`) when
    /// `deep`: a pattern taking apart a value frozen all the way down.
    pub(crate) fn with_frozen_parts(&mut self, deep: bool, bind: impl FnOnce(&mut Self)) {
        let outer = std::mem::replace(&mut self.frozen.parts, deep);
        bind(self);
        self.frozen.parts = outer;
    }

    /// The type a pattern's name gets for a part of type `t`.
    pub(crate) fn frozen_bound(&self, t: Ty) -> Ty {
        match self.frozen.parts {
            true => self.frozen_part(t),
            false => t,
        }
    }
}
