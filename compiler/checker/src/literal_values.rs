// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag whose checker gives the literal's value (spec 10.15, decision
//! 0163): `fn f(text: String) -> T ! [LiteralProblem]`. The value goes
//! into the program as a constant, so `T` must be made only of what a
//! constant can hold, and the tag takes no `param`.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, LiteralDecl};
use kavach_resolver::DefId;

impl Checker<'_> {
    /// Whether the checking function `check` gives the value: it can
    /// fail. Its exact type is checked with the tag (`check_literal`).
    pub(crate) fn gives_value(&self, check: Option<DefId>) -> bool {
        check
            .and_then(|c| self.fns.get(&c))
            .is_some_and(|sig| sig.errors.is_some())
    }

    /// The rules for a tag whose checker gives its value, of type `ty`.
    pub(crate) fn check_value_tag(&mut self, l: &LiteralDecl, ty: &Ty) {
        if let Some(wrong) = self.not_constant(ty, &mut Vec::new()) {
            let wrong = self.show(&wrong);
            self.error(l.ty.span, Code::TypeMismatch, format!("the checker of `{}` gives its value, which goes into the program as a constant, and a constant can't hold `{wrong}`: use whole numbers, `Float`, `Float32`, `Bool`, `Char`, `String`, lists, and records and unions of these (spec 10.15)", l.name.name));
        }
        if let Some(p) = &l.param {
            self.error(p.span, Code::Arguments, format!("the checker of `{}` gives its value when the program is compiled, so the tag takes no `param`: a parameter's value is known only when the program runs (spec 10.15)", l.name.name));
        }
    }

    /// The first type in `ty` a constant can't hold, if any. `seen` holds
    /// the types already being looked at, so a recursive type ends.
    fn not_constant(&self, ty: &Ty, seen: &mut Vec<DefId>) -> Option<Ty> {
        match ty {
            Ty::Prim(Prim::Decimal | Prim::Places(..) | Prim::BigInt | Prim::Bytes) => {
                Some(ty.clone())
            }
            Ty::Prim(Prim::Bits(bits, _)) if *bits > 64 => Some(ty.clone()),
            Ty::Prim(_) => None,
            Ty::List(item) => self.not_constant(item, seen),
            Ty::Adt(def, args)
                if args.is_empty()
                    && !self.distinct.contains(def)
                    && !self.c_unions.contains(def) =>
            {
                if seen.contains(def) {
                    return None;
                }
                seen.push(*def);
                let info = self.types.get(def)?;
                if !info.generics.is_empty() {
                    return Some(ty.clone());
                }
                match &info.shape {
                    Shape::Record(fields) => {
                        fields.iter().find_map(|f| self.not_constant(&f.ty, seen))
                    }
                    Shape::Union(variants) => (variants.iter())
                        .flat_map(|v| &v.fields)
                        .find_map(|f| self.not_constant(&f.ty, seen)),
                    Shape::Other => Some(ty.clone()),
                }
            }
            _ => Some(ty.clone()),
        }
    }
}
