// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The parts of a value frozen all the way down stay frozen (spec 2.20):
//! a field, a tuple's part, an item or a slice read out of it, a `for`
//! loop's item, and the names a pattern takes it apart into.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Expr;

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
            | Ty::Anon(_)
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
