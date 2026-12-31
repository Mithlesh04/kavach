// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Type inference: type variables, unification and substitution.

use crate::ty::{Prim, SizeKind, Ty};
use kavach_resolver::DefId;
use std::collections::HashMap;

/// What an unknown type may still become. Number literals take their type
/// from context (spec 1.7): `1` can be any number type but a float, `0.1`
/// a `Float` or a `Decimal`. A `1` written where a float goes is one by
/// its place alone, never through a variable (spec 2.1, `written_whole.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VarKind {
    Any,
    IntLiteral,
    /// A whole number too big for an `Int`: the type its place asks for,
    /// and a `BigInt` where none does (spec 2.1).
    WideLiteral,
    FloatLiteral,
}

impl VarKind {
    /// The type of a number literal nothing gives a type (spec 1.7, 2.1).
    pub(crate) fn own(self) -> Option<Prim> {
        match self {
            VarKind::Any => None,
            VarKind::IntLiteral => Some(Prim::Int),
            VarKind::WideLiteral => Some(Prim::BigInt),
            VarKind::FloatLiteral => Some(Prim::Float),
        }
    }

    /// Whether it is a whole-number literal's, of any size.
    pub(crate) fn is_whole(self) -> bool {
        matches!(self, VarKind::IntLiteral | VarKind::WideLiteral)
    }
}

#[derive(Default, Clone)]
pub(crate) struct Infer {
    vars: Vec<(Option<Ty>, VarKind)>,
    /// The type parameters with a number bound (spec 2.9): `true` for
    /// `Floating`, `false` for `Number`. A literal may be of their type.
    pub(crate) numbers: HashMap<DefId, bool>,
    /// A variable for each of `HIDDEN`, made on first use.
    hidden: Option<[u32; 3]>,
    /// Every variable that became a number literal's, in order, for
    /// `literals_since` (`own_numbers.rs`).
    literals: Vec<u32>,
}

/// The number types another may be taken as where one is expected
/// (`hide_numbers`).
const HIDDEN: [Prim; 3] = [Prim::Float, Prim::Float32, Prim::Int];

impl Infer {
    pub(crate) fn fresh(&mut self, kind: VarKind) -> Ty {
        self.vars.push((None, kind));
        let var = self.vars.len() as u32 - 1;
        if kind != VarKind::Any {
            self.literals.push(var);
        }
        Ty::Var(var)
    }

    pub(crate) fn kind(&self, var: u32) -> VarKind {
        self.vars[var as usize].1
    }

    /// How many variables have become a number literal's so far.
    pub(crate) fn literal_count(&self) -> usize {
        self.literals.len()
    }

    /// Those that did since `count`.
    pub(crate) fn literals_since(&self, count: usize) -> Vec<Ty> {
        let since = self.literals.get(count..).unwrap_or_default();
        since.iter().map(|v| Ty::Var(*v)).collect()
    }

    /// Whether `ty` is not known yet: a variable nothing has decided, not
    /// a number literal's, which is a number whatever it becomes.
    pub(crate) fn is_open(&self, ty: &Ty) -> bool {
        matches!(self.shallow(ty), Ty::Var(v) if self.kind(v) == VarKind::Any)
    }

    /// Follows bound variables at the top level, and sees through a
    /// number in a collection's type (`[Int]<max: 2>` is a `[Int]` here).
    pub(crate) fn shallow(&self, ty: &Ty) -> Ty {
        let mut ty = self.shallow_keep(ty);
        while let Ty::Sized(base, ..) | Ty::Frozen(base, ..) | Ty::Variants(base, ..) = ty {
            ty = self.shallow_keep(&base);
        }
        ty
    }

    /// Follows bound variables at the top level, keeping a collection's
    /// number (spec 2.9). Optionals don't nest: an optional of an
    /// optional `T` is a `T?` (spec 2.7).
    pub(crate) fn shallow_keep(&self, ty: &Ty) -> Ty {
        let mut ty = ty.clone();
        loop {
            match &ty {
                Ty::Var(v) => match &self.vars[*v as usize].0 {
                    Some(bound) => ty = bound.clone(),
                    None => return ty,
                },
                Ty::Optional(inner) => match &**inner {
                    Ty::Var(_) | Ty::Optional(_) => match self.shallow_keep(inner) {
                        held @ Ty::Optional(_) => return held,
                        _ => return ty,
                    },
                    _ => return ty,
                },
                _ => return ty,
            }
        }
    }

    /// Replaces every bound variable, all the way down, without the
    /// number of the collection's own type: its items keep theirs
    /// (`[[Int]<max: 2>]` stays a list of limited lists).
    pub(crate) fn resolve(&self, ty: &Ty) -> Ty {
        self.map(&self.shallow(ty), &|t| Some(self.resolve_keep(t)))
    }

    /// Replaces every bound variable, all the way down, without any
    /// collection's number: the types code generation sees. A frozen
    /// value is its `T`, and a sealed one the hidden record `Sealed<T,
    /// K>`: the value and its key (spec 2.20, decision 0169).
    pub(crate) fn resolve_plain(&self, ty: &Ty) -> Ty {
        if let Ty::Frozen(inner, _, Some(key)) = self.shallow_keep(ty) {
            let parts = vec![self.resolve_plain(&inner), self.resolve_plain(&key)];
            return Ty::Builtin("Sealed", parts);
        }
        self.map(&self.shallow(ty), &|t| Some(self.resolve_plain(t)))
    }

    /// As `resolve_plain`, but keeping the variants a form of a declared
    /// union keeps (`DbError without NotFound`, spec 2.24) and the limits
    /// of texts and collections (`[Int]<max: 2>`, spec 2.9): the type JSON
    /// decoding reads, which refuses the variants left out and a value past
    /// its limit.
    pub(crate) fn resolve_variants(&self, ty: &Ty) -> Ty {
        match self.shallow_keep(ty) {
            Ty::Variants(base, kept, made) => {
                Ty::Variants(Box::new(self.resolve_plain(&base)), kept, made)
            }
            Ty::Sized(t, kind @ (SizeKind::Max | SizeKind::Len), n) => {
                Ty::Sized(Box::new(self.resolve_variants(&t)), kind, n)
            }
            Ty::Sized(t, ..) | Ty::Frozen(t, _, None) => self.resolve_variants(&t),
            t @ Ty::Frozen(..) => self.resolve_plain(&t),
            t => self.map(&t, &|x| Some(self.resolve_variants(x))),
        }
    }

    /// Replaces every bound variable, all the way down, keeping the
    /// numbers of collections' types.
    pub(crate) fn resolve_keep(&self, ty: &Ty) -> Ty {
        self.map(&self.shallow_keep(ty), &|t| Some(self.resolve_keep(t)))
    }

    /// `ty` without the own numbers of the collections a value of it is
    /// made of: itself, its items and its parts (spec 2.9). A type
    /// argument keeps its numbers: `Box<[Int]<max: 2>>` is its own type.
    pub(crate) fn without_numbers(&self, ty: &Ty) -> Ty {
        match self.shallow_keep(ty) {
            Ty::Sized(t, ..) => self.without_numbers(&t),
            t @ (Ty::List(_)
            | Ty::Set(_)
            | Ty::Optional(_)
            | Ty::Map(..)
            | Ty::Tuple(_)
            | Ty::Anon(..)) => self.map(&t, &|x| Some(self.without_numbers(x))),
            t => self.resolve_keep(&t),
        }
    }

    /// Replaces generic parameters using `subst`.
    pub(crate) fn subst(&self, ty: &Ty, subst: &HashMap<DefId, Ty>) -> Ty {
        match self.shallow_keep(ty) {
            Ty::Param(p) => subst.get(&p).cloned().unwrap_or(Ty::Param(p)),
            other => self.map(&other, &|t| Some(self.subst(t, subst))),
        }
    }

    /// The generic parameters in `ty`, all the way down.
    pub(crate) fn params(&self, ty: &Ty) -> Vec<DefId> {
        let found = std::cell::RefCell::new(Vec::new());
        self.collect_params(&self.resolve_keep(ty), &found);
        found.into_inner()
    }

    fn collect_params(&self, ty: &Ty, found: &std::cell::RefCell<Vec<DefId>>) {
        if let Ty::Param(p) = ty {
            found.borrow_mut().push(*p);
            return;
        }
        self.map(ty, &|t| {
            self.collect_params(t, found);
            None
        });
    }

    /// Applies `f` to the direct children of `ty`.
    fn map(&self, ty: &Ty, f: &dyn Fn(&Ty) -> Option<Ty>) -> Ty {
        let g = |t: &Ty| f(t).unwrap_or_else(|| t.clone());
        let b = |t: &Ty| Box::new(g(t));
        match ty {
            Ty::List(t) => Ty::List(b(t)),
            Ty::Set(t) => Ty::Set(b(t)),
            Ty::Optional(t) => match g(t) {
                held @ Ty::Optional(_) => held,
                t => Ty::Optional(Box::new(t)),
            },
            Ty::Range(t) => Ty::Range(b(t)),
            Ty::Map(k, v) => Ty::Map(b(k), b(v)),
            Ty::Result(o, e) => Ty::Result(b(o), b(e)),
            Ty::Tuple(ts) => Ty::Tuple(ts.iter().map(g).collect()),
            Ty::Union(ts) => Ty::Union(ts.iter().map(g).collect()),
            Ty::Anon(fs, m) => Ty::Anon(
                fs.iter().map(|(n, t)| (n.clone(), g(t))).collect(),
                m.clone(),
            ),
            Ty::Fn(ps, r, u) => Ty::Fn(ps.iter().map(g).collect(), b(r), u.clone()),
            Ty::Adt(d, ts) => Ty::Adt(*d, ts.iter().map(g).collect()),
            Ty::Builtin(n, ts) => Ty::Builtin(n, ts.iter().map(g).collect()),
            Ty::Sized(t, k, n) => Ty::Sized(b(t), *k, b(n)),
            Ty::Frozen(t, deep, key) => Ty::Frozen(b(t), *deep, key.as_ref().map(|k| b(k))),
            Ty::Variants(t, kept, m) => Ty::Variants(b(t), kept.clone(), m.clone()),
            other => other.clone(),
        }
    }

    /// Whether `ty`, as it is, has a variable in it, known by now or not.
    pub(crate) fn has_var(&self, ty: &Ty) -> bool {
        self.any_part(ty, &|t| matches!(t, Ty::Var(_)))
    }

    /// Whether `ty`, or a part of it, has a number of its own (spec 2.9).
    pub(crate) fn has_number(&self, ty: &Ty) -> bool {
        self.any_part(&self.resolve_keep(ty), &|t| matches!(t, Ty::Sized(..)))
    }

    /// Whether `ty` or a part of it, at any depth, is as `f` says.
    fn any_part(&self, ty: &Ty, f: &dyn Fn(&Ty) -> bool) -> bool {
        let found = std::cell::Cell::new(f(ty));
        self.map(ty, &|t| {
            found.set(found.get() || self.any_part(t, f));
            None
        });
        found.get()
    }

    /// `ty` with each `Float`, `Float32` and `Int` in it behind a
    /// variable: the same type to every check but those that take one
    /// number type as another (`written_whole.rs`, `range_values.rs`). A
    /// function's parameters stay as they are: no value goes there.
    pub(crate) fn hide_numbers(&mut self, ty: &Ty) -> Ty {
        let ty = self.resolve_keep(ty);
        if !self.any_part(&ty, &|t| matches!(t, Ty::Prim(p) if HIDDEN.contains(p))) {
            return ty;
        }
        let vars = self.hidden.unwrap_or_else(|| {
            HIDDEN.map(|p| {
                self.vars.push((Some(Ty::Prim(p)), VarKind::Any));
                self.vars.len() as u32 - 1
            })
        });
        self.hidden = Some(vars);
        self.behind(&ty, vars)
    }

    fn behind(&self, ty: &Ty, vars: [u32; 3]) -> Ty {
        match ty {
            Ty::Prim(p) => match HIDDEN.iter().position(|h| h == p) {
                Some(i) => Ty::Var(vars[i]),
                None => ty.clone(),
            },
            Ty::Fn(ps, r, u) => Ty::Fn(ps.clone(), Box::new(self.behind(r, vars)), u.clone()),
            t => self.map(t, &|t| Some(self.behind(t, vars))),
        }
    }

    /// Makes `a` and `b` the same type if possible. Returns false if they
    /// can't be.
    pub(crate) fn unify(&mut self, a: &Ty, b: &Ty) -> bool {
        let (a, b) = (self.shallow_keep(a), self.shallow_keep(b));
        match (&a, &b) {
            (Ty::Error, _) | (_, Ty::Error) | (Ty::Never, _) | (_, Ty::Never) => true,
            (Ty::Var(x), Ty::Var(y)) if x == y => true,
            (Ty::Var(x), Ty::Var(y)) => match merge(self.kind(*x), self.kind(*y)) {
                Some(kind) => {
                    if kind != self.kind(*y) {
                        self.literals.push(*y);
                    }
                    self.vars[*y as usize].1 = kind;
                    self.vars[*x as usize].0 = Some(b.clone());
                    true
                }
                None => false,
            },
            (Ty::Var(x), t) | (t, Ty::Var(x)) => {
                if !self.fits(self.kind(*x), t) || self.occurs(*x, t) {
                    return false;
                }
                self.vars[*x as usize].0 = Some(t.clone());
                true
            }
            // `[Float]<len: 3>` and `[Float]<len: 2>` are two types; a
            // number on one side only is checked where a value is given
            // (`Checker::fits`, spec 2.9).
            (Ty::Sized(x, k1, n1), Ty::Sized(y, k2, n2)) => {
                k1 == k2 && self.unify(x, y) && self.unify(n1, n2)
            }
            (Ty::Sized(x, ..), t) | (t, Ty::Sized(x, ..)) => self.unify(x, t),
            // Frozen all the way down or not, one type (spec 2.20); a key
            // on one side only is two types. A plain value on one side is
            // checked where a value is given (`Checker::coerce_frozen`).
            (Ty::Frozen(x, _, k1), Ty::Frozen(y, _, k2)) => {
                self.unify(x, y)
                    && match (k1, k2) {
                        (Some(k1), Some(k2)) => self.unify(k1, k2),
                        (None, None) => true,
                        _ => false,
                    }
            }
            (Ty::Frozen(x, _, None), t) | (t, Ty::Frozen(x, _, None)) => self.unify(x, t),
            // Some of a union's variants (spec 2.24): which may go where is
            // checked where a value is given (`Checker::coerce_variants`).
            (Ty::Variants(x, k1, _), Ty::Variants(y, k2, _)) => k1 == k2 && self.unify(x, y),
            (Ty::Variants(x, ..), t) | (t, Ty::Variants(x, ..)) => self.unify(x, t),
            (Ty::Num(x), Ty::Num(y)) => x == y,
            (Ty::Prim(p), Ty::Prim(q)) => p == q,
            (Ty::Unit, Ty::Unit) => true,
            (Ty::List(x), Ty::List(y))
            | (Ty::Set(x), Ty::Set(y))
            | (Ty::Optional(x), Ty::Optional(y))
            | (Ty::Range(x), Ty::Range(y)) => self.unify(x, y),
            (Ty::Map(k1, v1), Ty::Map(k2, v2)) | (Ty::Result(k1, v1), Ty::Result(k2, v2)) => {
                self.unify(k1, k2) && self.unify(v1, v2)
            }
            (Ty::Tuple(xs), Ty::Tuple(ys)) | (Ty::Union(xs), Ty::Union(ys)) => {
                xs.len() == ys.len() && self.unify_all(xs, ys)
            }
            // A `partial` type is another type (spec 2.24).
            (Ty::Anon(xs, m1), Ty::Anon(ys, m2)) => {
                m1 == m2
                    && xs.len() == ys.len()
                    && xs
                        .iter()
                        .zip(ys)
                        .all(|((n, x), (m, y))| n == m && self.unify(x, y))
            }
            (Ty::Fn(p1, r1, _), Ty::Fn(p2, r2, _)) => {
                p1.len() == p2.len() && self.unify_all(p1, p2) && self.unify(r1, r2)
            }
            (Ty::Adt(d1, a1), Ty::Adt(d2, a2)) => d1 == d2 && self.unify_args(a1, a2),
            (Ty::Builtin(n1, a1), Ty::Builtin(n2, a2)) => n1 == n2 && self.unify_args(a1, a2),
            (Ty::Param(x), Ty::Param(y)) => x == y,
            _ => false,
        }
    }

    fn unify_all(&mut self, xs: &[Ty], ys: &[Ty]) -> bool {
        xs.iter().zip(ys).all(|(x, y)| self.unify(x, y))
    }

    /// Type arguments left out (`Pair` instead of `Pair<Int, String>`) match anything.
    fn unify_args(&mut self, xs: &[Ty], ys: &[Ty]) -> bool {
        xs.is_empty() || ys.is_empty() || (xs.len() == ys.len() && self.unify_all(xs, ys))
    }

    /// Whether `var` appears inside `ty` (binding it would make an infinite type).
    fn occurs(&self, var: u32, ty: &Ty) -> bool {
        contains_var(&self.resolve(ty), var)
    }
}

fn contains_var(ty: &Ty, var: u32) -> bool {
    match ty {
        Ty::Var(v) => *v == var,
        Ty::List(t) | Ty::Set(t) | Ty::Optional(t) | Ty::Range(t) => contains_var(t, var),
        Ty::Sized(t, _, n) => contains_var(t, var) || contains_var(n, var),
        Ty::Variants(t, ..) => contains_var(t, var),
        Ty::Frozen(t, _, k) => {
            contains_var(t, var) || k.as_ref().is_some_and(|k| contains_var(k, var))
        }
        Ty::Map(a, b) | Ty::Result(a, b) => contains_var(a, var) || contains_var(b, var),
        Ty::Tuple(ts) | Ty::Union(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => {
            ts.iter().any(|t| contains_var(t, var))
        }
        Ty::Anon(fs, _) => fs.iter().any(|(_, t)| contains_var(t, var)),
        Ty::Fn(ps, r, _) => ps.iter().any(|t| contains_var(t, var)) || contains_var(r, var),
        _ => false,
    }
}

fn merge(a: VarKind, b: VarKind) -> Option<VarKind> {
    use VarKind::*;
    Some(match (a, b) {
        (Any, k) | (k, Any) => k,
        (IntLiteral, IntLiteral) => IntLiteral,
        (IntLiteral | WideLiteral, IntLiteral | WideLiteral) => WideLiteral,
        (FloatLiteral, FloatLiteral) => FloatLiteral,
        // `[1, 2.5]`: two types (spec 2.1).
        (FloatLiteral, _) | (_, FloatLiteral) => return None,
    })
}

impl Infer {
    /// Whether a variable of `kind` may become `ty`: a literal a number
    /// type, or a type parameter with a number bound (spec 2.9).
    fn fits(&self, kind: VarKind, ty: &Ty) -> bool {
        match (kind, ty) {
            (VarKind::IntLiteral | VarKind::WideLiteral, Ty::Param(p)) => {
                self.numbers.contains_key(p)
            }
            (VarKind::FloatLiteral, Ty::Param(p)) => self.numbers.get(p) == Some(&true),
            _ => fits(kind, ty),
        }
    }
}

fn fits(kind: VarKind, ty: &Ty) -> bool {
    match (kind, ty) {
        (VarKind::Any, _) => true,
        // Only where a float is expected (spec 2.1, `written_whole.rs`).
        (VarKind::IntLiteral | VarKind::WideLiteral, Ty::Prim(p)) => {
            p.is_numeric() && !matches!(p, Prim::Float | Prim::Float32)
        }
        (VarKind::FloatLiteral, Ty::Prim(p)) => {
            matches!(p, Prim::Float | Prim::Float32) || p.is_decimal()
        }
        _ => false,
    }
}
