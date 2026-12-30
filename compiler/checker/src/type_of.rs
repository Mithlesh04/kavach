// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `reflect.type_of(x)` (spec 14.32): a `Type`, its `kind` and its
//! `name`, worked out while compiling; for an inline union (2.6) or an
//! interface value (2.15), from what the value holds while running, out
//! of the types it may hold. And `reflect.type_of(a) == Order`, a `Type`
//! compared with a type's name.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Expr, ExprKind};
use kavach_resolver::DefKind;

/// What `reflect.type_of(x)` gives: a type's kind and name.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeName {
    /// The type, for a value that may hold several.
    pub ty: Ty,
    /// The name of its `reflect.Kind` variant.
    pub kind: String,
    pub name: String,
}

/// The answer to one `reflect.type_of` call.
#[derive(Clone, Debug, PartialEq)]
pub enum TypeOf {
    /// Known while compiling.
    Known(TypeName),
    /// The type of what the value holds, one of these: an inline union's
    /// members, or the types that implement an interface.
    Held(Vec<TypeName>),
    /// The type of what an `Unknown` holds (spec 2.23): any type with a
    /// tag in `UnionFacts::unknown`.
    Unknown,
    /// The type of a value whose type (the `Ty`) has a type parameter,
    /// inside generic code: each whole type a call may give it, with the
    /// answer for that type (`unknown_finds.rs`).
    Generic(Ty, Vec<(Ty, TypeOf)>),
}

impl Checker<'_> {
    /// Notes the answer when call `e` is `reflect.type_of(x)`.
    pub(crate) fn note_type_of(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let name = match &callee.kind {
            ExprKind::Field { name, .. } => name,
            ExprKind::Name(id) => id,
            _ => return,
        };
        let def = self.res.uses.get(&name.span.start).copied();
        if def.is_none() || def != self.res.builtin_fn("std.reflect", "type_of") {
            return;
        }
        let [arg] = args else {
            return;
        };
        let at = arg.value.type_key();
        let Some(ty) = (self.expr_types.iter().rev())
            .find(|(s, _)| (s.start, s.end) == at)
            .map(|(_, t)| self.defaulted(t))
        else {
            return;
        };
        let at = (e.span.start, e.span.end);
        let answer = match self.inf.params(&ty).is_empty() {
            true => self.type_of_answer(&ty),
            false => {
                // The type each call gives it (`unknown_finds.rs`).
                let source = (self.current_fn, ty.clone(), at);
                self.unions.generic_unknowns.push(source);
                TypeOf::Generic(ty, Vec::new())
            }
        };
        self.unions.facts.type_ofs.insert(at, answer);
    }

    /// What `reflect.type_of` gives for a value of type `ty`, which has
    /// no type parameter.
    pub(crate) fn type_of_answer(&self, ty: &Ty) -> TypeOf {
        match ty {
            Ty::Union(members) => TypeOf::Held(members.iter().map(|m| self.type_name(m)).collect()),
            t if t.is_unknown() => TypeOf::Unknown,
            Ty::Adt(d, _) if self.res.defs[*d].kind == DefKind::Interface => {
                let held = self.implementers(*d);
                TypeOf::Held(held.iter().map(|t| self.type_name(t)).collect())
            }
            t => TypeOf::Known(self.type_name(t)),
        }
    }

    /// The types that implement interface `iface`: declared ones and
    /// built-in ones an `extend` gave it. A generic one is bare here,
    /// and its whole types once they are known (`iface_wholes.rs`).
    pub(crate) fn implementers(&self, iface: kavach_resolver::DefId) -> Vec<Ty> {
        let mut out: Vec<Ty> = (self.implements.iter())
            .filter(|(_, is)| is.contains(&iface))
            .flat_map(|(d, _)| self.whole_types(*d))
            .collect();
        out.extend(
            (self.ext_implements.iter())
                .filter(|(_, is)| is.contains(&iface))
                .filter_map(|(name, _)| Prim::from_name(name).map(Ty::Prim)),
        );
        out
    }

    /// `ty`'s kind and name (spec 14.32).
    pub(crate) fn type_name(&self, ty: &Ty) -> TypeName {
        TypeName {
            ty: ty.clone(),
            kind: self.kind_of(ty).to_string(),
            name: self.show_written(ty),
        }
    }

    /// The `reflect.Kind` variant of `ty`: a wider whole number is an
    /// `Int`, and a range number its base type.
    pub(crate) fn kind_of(&self, ty: &Ty) -> &'static str {
        match ty {
            Ty::Prim(Prim::Bits(..) | Prim::Ranged(..)) => "Int",
            Ty::Prim(Prim::Places(..)) => "Decimal",
            Ty::Prim(p) => p.name(),
            Ty::List(_) => "List",
            Ty::Map(..) => "Dict",
            Ty::Set(_) => "Set",
            Ty::Tuple(_) => "Tuple",
            Ty::Anon(..) => "Record",
            Ty::Optional(_) => "Optional",
            Ty::Fn(..) => "Function",
            Ty::Union(_) => "Union",
            Ty::Sized(t, ..) | Ty::Frozen(t, ..) => self.kind_of(t),
            Ty::Builtin("Ring", _) => "Ring",
            Ty::Builtin("Shared" | "Weak", _) => "Shared",
            Ty::Builtin("Task", _) => "Task",
            Ty::Builtin("Sender" | "Receiver", _) => "Channel",
            Ty::Builtin("Tensor", _) => "Tensor",
            Ty::Adt(..) if *ty == self.builtin_ty("Json") => "Json",
            Ty::Adt(d, _) => match (self.res.defs[*d].kind, self.types.get(d).map(|t| &t.shape)) {
                (DefKind::Interface, _) => "Interface",
                (_, Some(Shape::Union(vs))) if vs.iter().all(|v| v.fields.is_empty()) => "Enum",
                (_, Some(Shape::Union(_))) => "Union",
                _ => "Record",
            },
            _ => "Record",
        }
    }

    /// `reflect.type_of(a) == Order`: `Some` when `l`, of type `lt`, is a
    /// `Type` and `r` names a type, which then stands for its `Type`.
    pub(crate) fn type_compare(&mut self, lt: &Ty, r: &Expr) -> Option<Ty> {
        let reflect = self.res.builtin_type("std.reflect", "Type")?;
        if self.inf.resolve(lt) != Ty::Adt(reflect, Vec::new()) {
            return None;
        }
        let id = match &r.kind {
            ExprKind::Name(id) => id,
            ExprKind::Field { name, .. } => name,
            _ => return None,
        };
        let def = *self.res.uses.get(&id.span.start)?;
        let ty = match self.res.defs[def].kind {
            DefKind::Type | DefKind::Interface => Ty::Adt(def, Vec::new()),
            DefKind::Builtin => Ty::Prim(Prim::from_name(&id.name)?),
            _ => return None,
        };
        let name = self.type_name(&ty);
        self.unions
            .facts
            .type_names
            .insert((r.span.start, r.span.end), name);
        self.expr_types.push((r.span, lt.clone()));
        Some(Ty::Prim(Prim::Bool))
    }
}
