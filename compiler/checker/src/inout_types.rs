// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What comes back from an `inout` parameter (spec 3.9) must fit the
//! variable given to it. A value may be given where a wider type is
//! expected, as a `String<max: 4>` where a `String` is, or an `Int` where
//! an `Int?` is; but the function may put any value of the parameter's
//! type in it, and that one need not fit. So a narrower type is refused
//! there, as a range is (decision 0269, `range_values.rs`).

use crate::checker::{Checker, FnSig, ParamInfo, Shape};
use crate::ty::{SizeKind, Ty};
use kavach_ast::{Arg, Code, Expr};
use kavach_resolver::DefId;
use std::collections::HashMap;

impl Checker<'_> {
    /// Checks that any value of an `inout` parameter's type, in a call
    /// with signature `sig` and the type arguments `subst`, fits the
    /// variable given for it.
    pub(crate) fn check_comes_back(
        &mut self,
        sig: &FnSig,
        args: &[Arg],
        subst: &HashMap<DefId, Ty>,
    ) {
        let given: Vec<(&ParamInfo, &Expr, Ty)> = (args.iter().enumerate())
            .filter_map(|(i, a)| {
                let p = match &a.name {
                    Some(n) => sig.params.iter().find(|p| p.name == n.name),
                    None => sig.params.get(i),
                }?;
                let at = a.value.type_span();
                let (_, t) = self.expr_types.iter().rev().find(|(s, _)| *s == at)?;
                Some((p, &a.value, self.inf.resolve_keep(t)))
            })
            .collect();
        for (p, e, own) in given.iter().filter(|(p, ..)| p.inout) {
            let want = self.inf.subst(&p.ty, subst);
            let want = self.inf.resolve_keep(&want);
            if holds_any(own, &want) || self.only_passed_on(sig, p, own, &given) {
                continue;
            }
            let (shown, own) = (self.show(&want), self.show(own));
            let name = crate::number_advice::text(e);
            self.error(
                e.span,
                Code::TypeMismatch,
                format!(
                    "an `inout` `{shown}` comes back changed, and `{name}` is `{own}`, which may not hold it: write `{own}` for the parameter, or give a copy, `let copy: {shown} = {name}`, and take from it what fits (spec 3.9)"
                ),
            );
        }
    }

    /// Whether what comes back for `p`, of type `T` alone, can only be one
    /// of the values given for a `T`, and the variable, of type `own`,
    /// holds each: `swap(a, b)` of two `Bytes<len: 2>`.
    fn only_passed_on(
        &self,
        sig: &FnSig,
        p: &ParamInfo,
        own: &Ty,
        given: &[(&ParamInfo, &Expr, Ty)],
    ) -> bool {
        let Ty::Param(g) = p.ty else {
            return false;
        };
        // A bound could make a new one: `T: Add`.
        let free = (sig.generics.iter()).any(|(d, bounds)| *d == g && bounds.is_empty())
            && !self.param_ops.contains_key(&g)
            && !self.inf.numbers.contains_key(&g);
        free && (given.iter()).all(|(q, _, t)| match &q.ty {
            Ty::Param(d) if *d == g => holds_any(own, t),
            t => !self.inf.params(t).contains(&g),
        })
    }
}

impl Checker<'_> {
    /// Whether each value that `actual` and `expected`, one type but for
    /// their numbers and variants, share keeps its own type: every copy of
    /// a `Shared` sees one value, so what is put in it through a wider
    /// type must fit the narrower one too (spec 6.2), and so must what a
    /// `Sender` sends.
    pub(crate) fn shared_fits(&self, actual: &Ty, expected: &Ty) -> bool {
        let (a, e) = (self.inf.shallow(actual), self.inf.shallow(expected));
        let all = |xs: &[Ty], ys: &[Ty]| xs.iter().zip(ys).all(|(x, y)| self.shared_fits(x, y));
        let held = |xs: &[Ty], ys: &[Ty]| {
            (xs.iter().zip(ys))
                .all(|(x, y)| holds_any(&self.inf.resolve_keep(x), &self.inf.resolve_keep(y)))
        };
        match (&a, &e) {
            (Ty::List(x), Ty::List(y))
            | (Ty::Set(x), Ty::Set(y))
            | (Ty::Optional(x), Ty::Optional(y)) => self.shared_fits(x, y),
            (Ty::Map(k, v), Ty::Map(l, w)) | (Ty::Result(k, v), Ty::Result(l, w)) => {
                self.shared_fits(k, l) && self.shared_fits(v, w)
            }
            (Ty::Tuple(xs), Ty::Tuple(ys)) => all(xs, ys),
            (Ty::Anon(xs, _), Ty::Anon(ys, _)) => {
                (xs.iter().zip(ys)).all(|((_, x), (_, y))| self.shared_fits(x, y))
            }
            (Ty::Builtin("Shared" | "Weak" | "Sender", xs), Ty::Builtin(_, ys)) => held(xs, ys),
            (Ty::Builtin(_, xs), Ty::Builtin(_, ys)) => all(xs, ys),
            (Ty::Adt(d, xs), Ty::Adt(_, ys)) => {
                match xs.is_empty() || !self.shares(*d, &mut vec![]) {
                    true => all(xs, ys),
                    false => held(xs, ys),
                }
            }
            _ => true,
        }
    }

    /// Whether a value of generic type `def` shares a value of its type
    /// parameter's type: a field is a `Shared<T>`.
    fn shares(&self, def: DefId, met: &mut Vec<DefId>) -> bool {
        if met.contains(&def) {
            return false;
        }
        met.push(def);
        let fields: Vec<&Ty> = match self.types.get(&def).map(|t| &t.shape) {
            Some(Shape::Record(fs)) => fs.iter().map(|f| &f.ty).collect(),
            Some(Shape::Union(vs)) => vs.iter().flat_map(|v| &v.fields).map(|f| &f.ty).collect(),
            _ => Vec::new(),
        };
        fields.into_iter().any(|t| self.shared_inside(t, met))
    }

    fn shared_inside(&self, t: &Ty, met: &mut Vec<DefId>) -> bool {
        if self.inf.params(t).is_empty() {
            return false;
        }
        match t {
            Ty::Builtin("Shared" | "Weak" | "Sender", _) => true,
            Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Sized(x, ..) | Ty::Frozen(x, ..) => {
                self.shared_inside(x, met)
            }
            Ty::Map(k, v) | Ty::Result(k, v) => {
                self.shared_inside(k, met) || self.shared_inside(v, met)
            }
            Ty::Tuple(ts) | Ty::Builtin(_, ts) => ts.iter().any(|t| self.shared_inside(t, met)),
            Ty::Anon(fs, _) => fs.iter().any(|(_, t)| self.shared_inside(t, met)),
            Ty::Adt(d, ts) => ts.iter().any(|t| self.shared_inside(t, met)) || self.shares(*d, met),
            _ => false,
        }
    }
}

/// Whether a place of type `own` holds any value of type `given`, where a
/// value of type `own` fits `given`. A type not known yet holds it.
fn holds_any(own: &Ty, given: &Ty) -> bool {
    let all = |xs: &[Ty], ys: &[Ty]| {
        xs.len() == ys.len() && xs.iter().zip(ys).all(|(x, y)| holds_any(x, y))
    };
    match (own, given) {
        (Ty::Var(_) | Ty::Error | Ty::Never, _) | (_, Ty::Var(_) | Ty::Error | Ty::Never) => true,
        (Ty::Sized(x, SizeKind::Max, n), Ty::Sized(y, SizeKind::Max, m)) => {
            let fits = match (&**n, &**m) {
                (Ty::Num(n), Ty::Num(m)) => m <= n,
                (n, m) => n == m,
            };
            fits && holds_any(x, y)
        }
        (Ty::Sized(x, k, n), Ty::Sized(y, l, m)) => k == l && n == m && holds_any(x, y),
        (Ty::Sized(..), _) => false,
        (_, Ty::Sized(y, ..)) => holds_any(own, y),
        (Ty::Variants(x, kept, _), Ty::Variants(y, given, _)) => {
            given.iter().all(|v| kept.contains(v)) && holds_any(x, y)
        }
        (Ty::Variants(..), _) => false,
        (_, Ty::Variants(y, ..)) => holds_any(own, y),
        (Ty::Frozen(x, ..), Ty::Frozen(y, ..)) => holds_any(x, y),
        (Ty::List(x), Ty::List(y))
        | (Ty::Set(x), Ty::Set(y))
        | (Ty::Optional(x), Ty::Optional(y))
        | (Ty::Range(x), Ty::Range(y)) => holds_any(x, y),
        (Ty::Map(k, v), Ty::Map(l, w)) => holds_any(k, l) && holds_any(v, w),
        (Ty::Tuple(xs), Ty::Tuple(ys)) => all(xs, ys),
        (Ty::Adt(d, xs), Ty::Adt(e, ys)) => d == e && all(xs, ys),
        (Ty::Builtin(d, xs), Ty::Builtin(e, ys)) => d == e && all(xs, ys),
        (Ty::Anon(xs, _), Ty::Anon(ys, _)) => {
            xs.len() == ys.len() && xs.iter().zip(ys).all(|((_, x), (_, y))| holds_any(x, y))
        }
        // A function's `uses` limit isn't about the value.
        (Ty::Fn(..), Ty::Fn(..)) => true,
        (own, given) => own == given,
    }
}

#[cfg(test)]
mod tests {
    use super::holds_any;
    use crate::ty::{Prim, SizeKind, Ty};

    #[test]
    fn a_narrower_type_does_not_hold_a_wider_one() {
        let text = || Ty::Prim(Prim::String);
        let most = |n| Ty::Sized(Box::new(text()), SizeKind::Max, Box::new(Ty::Num(n)));
        let int = || Ty::Prim(Prim::Int);
        let maybe = |t| Ty::Optional(Box::new(t));
        let cases = [
            (text(), text(), true),
            (text(), most(4), true),
            (most(4), text(), false),
            (most(4), most(4), true),
            (most(9), most(4), true),
            (most(4), most(9), false),
            (
                Ty::List(Box::new(most(4))),
                Ty::List(Box::new(text())),
                false,
            ),
            (int(), maybe(int()), false),
            (maybe(int()), maybe(int()), true),
            (int(), Ty::Union(vec![int(), text()]), false),
            (int(), Ty::Var(3), true),
        ];
        for (own, given, want) in cases {
            assert_eq!(holds_any(&own, &given), want, "{own:?} {given:?}");
        }
    }
}
