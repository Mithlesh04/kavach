// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The one "fits" relation: whether a value of one type fits where
//! another is needed. Every place a value goes asks `fits`, and each rule
//! is decided in one place: table 1 of `docs/architecture/type-rules.md`
//! lists them, with the function that decides each.

mod inner_numbers;

use crate::checker::{Checker, impl_key_adt};
use crate::ty::Ty;
use kavach_ast::{Expr, ExprKind, StmtKind};
use std::collections::HashMap;

/// Which way values go between two types' parts, for the `uses` limits
/// of functions inside them (spec 3.4).
#[derive(Clone, Copy)]
pub(crate) enum Way {
    /// Read out of the value: a list's items, a function's result. A
    /// function there may have a narrower limit.
    Out,
    /// Given to the value: a function's parameters. A function there may
    /// have a wider limit.
    In,
    /// Both: a type argument. The limits must be the same.
    Both,
}

impl Way {
    fn flip(self) -> Way {
        match self {
            Way::Out => Way::In,
            Way::In => Way::Out,
            Way::Both => Way::Both,
        }
    }
}

/// Whether a function limited to `own` (`None`: no limit) keeps to `limit`.
fn within(own: &Option<Vec<String>>, limit: &Option<Vec<String>>) -> bool {
    match (own, limit) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(own), Some(limit)) => own
            .iter()
            .all(|c| limit.iter().any(|l| kavach_resolver::cap_covers(l, c))),
    }
}

/// How a value comes to where it is needed.
#[derive(Clone, Copy)]
pub(crate) enum Flow<'e> {
    /// A value written here. A named function or a lambda it makes is
    /// checked against a function type's `uses` limit once what it uses
    /// is known (spec 3.4).
    Value(&'e Expr),
    /// A value known only by its type: one worked out elsewhere, as a
    /// branch's.
    Typed,
}

impl Checker<'_> {
    /// Checks `e` against `expected`, reporting a clear mismatch.
    pub(crate) fn check_expect(&mut self, e: &Expr, expected: &Ty) -> Ty {
        if let Some(float) = self.whole_given(e, expected) {
            return float;
        }
        self.check_kept(e, expected, true, false)
    }

    /// `check_expect` for lambda body `e`, whose result may decide a type
    /// the call works out, with its size: `sized` (`keeps_number`).
    pub(crate) fn check_result(&mut self, e: &Expr, expected: &Ty, sized: bool) {
        if self.whole_given(e, expected).is_none() {
            self.check_kept(e, expected, true, sized);
        }
    }

    /// `check_expect`, where no number is taken as another type: a
    /// pattern, and one side of an operator (spec 2.1, 4.3).
    pub(crate) fn check_exactly(&mut self, e: &Expr, expected: &Ty) -> Ty {
        self.check_kept(e, expected, false, false)
    }

    /// The check of all three; `given`, where a range's value is an `Int`.
    fn check_kept(&mut self, e: &Expr, expected: &Ty, given: bool, sized: bool) -> Ty {
        let hint = self.worked_out(expected);
        let actual = self.value(e, Some(&hint));
        let fits = sized && self.keeps_number(&actual, expected)
            || self.fits(&actual, expected, crate::fits::Flow::Value(e))
            || given && self.range_given(e, &actual, expected);
        // A block's last value was checked on its own: one message (13.6).
        let told = matches!(&e.kind, ExprKind::Block(b)
            if matches!(b.stmts.last().map(|s| &s.kind), Some(StmtKind::Expr(_))));
        if !fits && !told {
            self.mismatch(e, expected, &actual);
        }
        actual
    }

    /// Whether a value of type `actual` fits where `expected` is needed,
    /// coming there as `flow` says.
    pub(crate) fn fits(&mut self, actual: &Ty, expected: &Ty, flow: Flow) -> bool {
        // A variant written out where some variants are expected (2.24).
        if let Flow::Value(e) = flow
            && let Some(fits) = self.variant_value_fits(e, actual, expected)
        {
            return fits;
        }
        // Text given to a union with a `String<max: n>` (spec 2.6).
        if let Flow::Value(e) = flow
            && let Some(text) = self.text_member(e, actual, expected)
        {
            return self.fits(&text, expected, flow);
        }
        // Text given to a `String<max: n>` (spec 2.1).
        if let Flow::Value(e) = flow
            && let Some(fits) = self.text_fits(e, actual, expected)
        {
            return fits;
        }
        // `"h"` where a `Char` is needed (spec 2.1).
        if let Flow::Value(e) = flow
            && self.char_text(e, expected)
        {
            return true;
        }
        let made = match flow {
            Flow::Value(e) => Some(self.made(e)),
            Flow::Typed => None,
        };
        let outer = std::mem::replace(&mut self.fitting, made);
        let at = match flow {
            Flow::Value(e) => Some((e.span.start, e.span.end)),
            Flow::Typed => None,
        };
        let outer_at = std::mem::replace(&mut self.unions.fit_at, at);
        let fits = self.fits_ty(actual, expected);
        self.fitting = outer;
        self.unions.fit_at = outer_at;
        fits
    }

    /// `fits`, for the value `fits` was asked about or a part of it: the
    /// rules of table 1, in order. The first that applies decides.
    pub(crate) fn fits_ty(&mut self, actual: &Ty, expected: &Ty) -> bool {
        // Any value where an `Unknown` is expected, with its whole type
        // (spec 2.23).
        if self.inf.shallow_keep(expected).is_unknown() {
            return self.fits_unknown(actual);
        }
        // Numbers in types (spec 2.9).
        if let Some(fits) = self.coerce_sized(actual, expected) {
            return fits;
        }
        // Frozen values (spec 2.20).
        if let Some(fits) = self.coerce_frozen(actual, expected) {
            return fits;
        }
        // Some of a union's variants (spec 2.24).
        if let Some(fits) = self.coerce_variants(actual, expected) {
            return fits;
        }
        let (a, e) = (self.inf.shallow(actual), self.inf.shallow(expected));
        // A member's value where an inline union is expected (spec 2.6).
        if let Ty::Union(members) = &e {
            return self.fits_union(&self.inf.shallow_keep(actual), members);
        }
        // A member's optional where the union's optional is: `String?`
        // fits `String | Int | none`.
        if let (Ty::Optional(x), Ty::Optional(y)) = (&a, &e)
            && let Ty::Union(members) = self.inf.shallow(y)
            && !matches!(self.inf.shallow(x), Ty::Var(_))
        {
            let x = self.inf.shallow_keep(x);
            return self.fits_union(&x, &members);
        }
        // A value of a type that implements the interface fits where the
        // interface is expected (spec 2.15).
        if self.implements_interface(&a, &e) {
            self.note_iface_value(&a, &e);
            return self.iface_args_fit(&a, &e);
        }
        // A number literal fits an interface its own type implements:
        // `4` is an `Int`, `2.5` a `Float`.
        if let Ty::Var(v) = &a
            && let Some(p) = self.inf.kind(*v).own().map(Ty::Prim)
            && self.implements_interface(&p, &e)
        {
            self.inf.unify(&a, &p);
            return self.iface_args_fit(&p, &e);
        }
        if let (Ty::Optional(x), Ty::Optional(y)) = (&a, &e)
            && self.implements_interface(x, y)
        {
            return self.iface_args_fit(x, y);
        }
        // And where an optional of the interface is (spec 2.7).
        if let Ty::Optional(y) = &e
            && self.implements_interface(&a, &self.inf.shallow(y))
        {
            let y = self.inf.shallow(y);
            self.note_iface_value(&a, &y);
            return self.iface_args_fit(&a, &y);
        }
        if let (Ty::Fn(..), Ty::Fn(..)) = (&a, &e) {
            return self.fn_fits(&a, &e);
        }
        // A list, a range or a receiver where a stream is expected: read
        // item by item, with no copy (spec 2.22).
        if let (Ty::Builtin("Stream", want), Some(item)) = (&e, crate::streams::source_item(&a)) {
            return want.first().is_some_and(|w| self.same(&item, w, Way::Out));
        }
        if let Ty::Optional(inner) = &e {
            // A number literal is never itself optional, so it fills the inner type.
            let literal = matches!(a, Ty::Var(v) if self.inf.kind(v) != crate::infer::VarKind::Any);
            if literal || !matches!(a, Ty::Optional(_) | Ty::Var(_)) {
                // With its number: a union may have a member with it.
                return self.fits_ty(&self.inf.shallow_keep(actual), inner);
            }
        }
        self.same(&a, &e, Way::Out)
    }

    /// Whether `actual` and `expected` are one type, binding unknown types
    /// as `Infer::unify` does, where a function inside may differ only in
    /// its `uses` limit as `way` allows (spec 3.4).
    pub(crate) fn same(&mut self, actual: &Ty, expected: &Ty, way: Way) -> bool {
        self.inf.unify(actual, expected)
            && self.limits_fit(actual, expected, way)
            && self.inner_numbers_fit(actual, expected)
            && self.shared_fits(actual, expected)
    }

    /// Whether each function inside `actual` keeps to the `uses` limit of
    /// the function in the same place in `expected`, the two types being
    /// the same apart from limits.
    pub(crate) fn limits_fit(&self, actual: &Ty, expected: &Ty, way: Way) -> bool {
        let (a, e) = (self.inf.shallow(actual), self.inf.shallow(expected));
        let all = |xs: &[Ty], ys: &[Ty], way: Way| {
            xs.iter().zip(ys).all(|(x, y)| self.limits_fit(x, y, way))
        };
        match (&a, &e) {
            (Ty::Fn(ap, ar, al), Ty::Fn(ep, er, el)) => {
                let limit = match way {
                    Way::Out => within(al, el),
                    Way::In => within(el, al),
                    Way::Both => within(al, el) && within(el, al),
                };
                // A function's parameters take values the other way.
                limit && all(ap, ep, way.flip()) && self.limits_fit(ar, er, way)
            }
            (Ty::List(x), Ty::List(y))
            | (Ty::Set(x), Ty::Set(y))
            | (Ty::Optional(x), Ty::Optional(y))
            | (Ty::Range(x), Ty::Range(y)) => self.limits_fit(x, y, way),
            (Ty::Map(k1, v1), Ty::Map(k2, v2)) | (Ty::Result(k1, v1), Ty::Result(k2, v2)) => {
                self.limits_fit(k1, k2, way) && self.limits_fit(v1, v2, way)
            }
            // A function that can't fail, given where one that can is.
            (t, Ty::Result(ok, _)) => self.limits_fit(t, ok, way),
            (Ty::Tuple(xs), Ty::Tuple(ys)) => all(xs, ys, way),
            (Ty::Anon(xs, _), Ty::Anon(ys, _)) => xs
                .iter()
                .zip(ys)
                .all(|((_, x), (_, y))| self.limits_fit(x, y, way)),
            // A type argument may be held in a `Shared<T>`, which is
            // changed through every copy, so its limits must be the same.
            (Ty::Adt(_, xs), Ty::Adt(_, ys)) | (Ty::Builtin(_, xs), Ty::Builtin(_, ys)) => {
                all(xs, ys, Way::Both)
            }
            _ => true,
        }
    }

    /// Whether `t` holds a function type with a `uses` limit.
    pub(crate) fn has_limit(&self, t: &Ty) -> bool {
        fn any(t: &Ty) -> bool {
            match t {
                Ty::Fn(ps, r, limit) => limit.is_some() || ps.iter().any(any) || any(r),
                Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Range(x) => any(x),
                Ty::Map(a, b) | Ty::Result(a, b) => any(a) || any(b),
                Ty::Tuple(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => ts.iter().any(any),
                Ty::Anon(fs, _) => fs.iter().any(|(_, t)| any(t)),
                Ty::Sized(t, ..) | Ty::Frozen(t, ..) => any(t),
                _ => false,
            }
        }
        any(&self.inf.resolve_keep(t))
    }

    /// `a` and `b` joined as two branches' functions, when they differ
    /// only in their `uses` limits: the one that allows more.
    pub(crate) fn wider_fn(&mut self, a: &Ty, b: &Ty) -> Option<Ty> {
        let both = matches!(
            (self.inf.shallow(a), self.inf.shallow(b)),
            (Ty::Fn(..), Ty::Fn(..))
        );
        (both && self.fits(a, b, Flow::Typed)).then(|| b.clone())
    }

    /// Whether `actual` is a type that implements the interface
    /// `expected` names (spec 2.15, decision 0029).
    pub(crate) fn implements_interface(&self, actual: &Ty, expected: &Ty) -> bool {
        let Ty::Adt(iface, _) = expected else {
            return false;
        };
        if self.res.defs[*iface].kind != kavach_resolver::DefKind::Interface {
            return false;
        }
        match actual {
            Ty::Adt(d, _) => {
                d != iface && self.implements.get(d).is_some_and(|s| s.contains(iface))
            }
            Ty::Prim(p) => self
                .ext_implements
                .get(p.name())
                .is_some_and(|s| s.contains(iface)),
            _ => false,
        }
    }

    /// Notes the value `fits` is asked about, of generic type `ty`, put
    /// in a value of `iface`.
    fn note_iface_value(&mut self, ty: &Ty, iface: &Ty) {
        if !matches!(ty, Ty::Adt(_, args) if !args.is_empty()) {
            return;
        }
        self.unions.iface_types.push(ty.clone());
        if let Some(at) = self.unions.fit_at {
            let noted = (ty.clone(), iface.clone());
            self.unions.facts.iface_values.insert(at, noted);
        }
    }

    /// Whether the interface type arguments `actual` implements fit
    /// those of `expected` (both found by `implements_interface`).
    fn iface_args_fit(&mut self, actual: &Ty, expected: &Ty) -> bool {
        let Ty::Adt(iface, want) = expected else {
            return true;
        };
        let (key, subst) = match actual {
            Ty::Adt(d, targs) => (impl_key_adt(*d), self.subst_of(*d, targs)),
            Ty::Prim(p) => (p.name().to_string(), HashMap::new()),
            _ => return true,
        };
        let Some(given) = self.impl_args.get(&(key, *iface)).cloned() else {
            return want.is_empty();
        };
        given.len() == want.len()
            && given.iter().zip(want).all(|(g, w)| {
                let g = self.inf.subst(g, &subst);
                self.same(&g, w, Way::Both)
            })
    }
}
