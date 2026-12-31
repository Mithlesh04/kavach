// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Function values that can fail (spec 3.4, 5.2, decision 0085): a
//! function's errors are part of its type, and a built-in method given a
//! function that can fail passes its error on.

use crate::capabilities::Need;
use crate::checker::Checker;
use crate::fits::Way;
use crate::ty::Ty;
use kavach_ast::{Code, Expr, ExprKind, Span};
use kavach_resolver::{DefId, DefKind};
use std::collections::{BTreeSet, HashMap};

/// A function value as it was made, for checking a `uses` limit once
/// capabilities are known.
#[derive(Clone, Debug)]
pub(crate) enum Made {
    /// A named function, where it is used as a value.
    Named(DefId, String, Span),
    /// A lambda, by its body's place.
    Lambda(Span),
    /// Anything else: a variable, a call, a field.
    Other(Span),
}

impl Checker<'_> {
    /// Whether function type `actual` fits where `expected` is needed: one
    /// that can't fail fits one that can, never the other way round.
    pub(crate) fn fn_fits(&mut self, actual: &Ty, expected: &Ty) -> bool {
        let (Ty::Fn(ap, ar, _), Ty::Fn(ep, er, _)) = (actual, expected) else {
            return false;
        };
        let params = ap.iter().zip(ep).all(|(a, e)| self.same(a, e, Way::In));
        if ap.len() != ep.len() || !params {
            return false;
        }
        if let Ty::Fn(.., Some(limit)) = expected
            && !self.fits_limit(actual, limit)
        {
            return false;
        }
        let result = match (self.inf.shallow(ar), self.inf.shallow(er)) {
            (Ty::Result(ok, err), Ty::Result(want_ok, want_err)) => {
                self.same(&ok, &want_ok, Way::Out) && self.error_fits(&err, &want_err)
            }
            (Ty::Result(ok, err), want) => match self.rethrow.as_mut() {
                // A built-in method passes the error on.
                Some(errors) => {
                    errors.push(*err);
                    self.same(&ok, &want, Way::Out)
                }
                None => false,
            },
            (r, Ty::Result(want_ok, _)) => self.same(&r, &want_ok, Way::Out),
            (r, want) => self.keeps_number(ar, er) || self.same(&r, &want, Way::Out),
        };
        // `fn(String<max: 3>)` doesn't take what `fn(String)` does (2.9).
        result && self.inner_numbers_fit(actual, expected)
    }

    /// Checks a built-in method's arguments with `check`, and gives its
    /// result `ret`, failing with the error of a function given to it.
    pub(crate) fn passing_errors_on(&mut self, ret: Ty, check: impl FnOnce(&mut Self)) -> Ty {
        let outer = self.rethrow.replace(Vec::new());
        check(self);
        let errors = std::mem::replace(&mut self.rethrow, outer).unwrap_or_default();
        let Some(first) = errors.first().cloned() else {
            return ret;
        };
        // No built-in method takes two functions, so there is one error.
        for e in &errors[1..] {
            self.inf.unify(e, &first);
        }
        Ty::Result(Box::new(ret), Box::new(first))
    }

    /// How `e` makes a function value.
    pub(crate) fn made(&self, e: &Expr) -> Made {
        match &e.kind {
            ExprKind::Lambda { body, .. } | ExprKind::DotLambda(body) => Made::Lambda(body.span),
            ExprKind::Name(id) => match self.res.uses.get(&id.span.start) {
                Some(&d) if matches!(self.res.defs[d].kind, DefKind::Fn) => {
                    Made::Named(d, id.name.clone(), id.span)
                }
                _ => Made::Other(e.span),
            },
            _ => Made::Other(e.span),
        }
    }

    /// Whether a value of function type `actual` keeps to `limit`: its
    /// own limit within it, or, for a value written here, what it uses,
    /// checked once that is known (`limits_broken`). A value known only by
    /// a type with no limit doesn't.
    fn fits_limit(&mut self, actual: &Ty, limit: &[String]) -> bool {
        if let Ty::Fn(.., Some(own)) = actual {
            return own.iter().all(|c| covers(limit, c));
        }
        match self.fitting.clone() {
            Some(made) => {
                self.uses_limits.push((made, limit.to_vec()));
                true
            }
            None => false,
        }
    }

    /// The errors of `uses` limits broken, with what each function uses
    /// (`effective`) and each lambda needs.
    pub(crate) fn limits_broken(
        &mut self,
        effective: &HashMap<DefId, BTreeSet<String>>,
        outside: &HashMap<crate::cap_parts::Outside, Vec<crate::capabilities::NeedAt>>,
        lambdas: &HashMap<(u32, u32), Vec<Need>>,
    ) -> Vec<(Span, String)> {
        let mut errors = Vec::new();
        for (made, limit) in std::mem::take(&mut self.uses_limits) {
            // `uses ()` allows nothing, not even the defaults (spec 3.4).
            let shown = match limit.is_empty() {
                true => "nothing".to_string(),
                false => format!("only {}", limit.join(", ")),
            };
            let (what, used, at) = match &made {
                Made::Named(d, name, at) => (
                    format!("`{name}`"),
                    effective.get(d).cloned().unwrap_or_default(),
                    *at,
                ),
                Made::Lambda(body) => {
                    let mut used = BTreeSet::new();
                    for n in lambdas.get(&(body.start, body.end)).into_iter().flatten() {
                        used.extend(crate::cap_parts::caps_of(n, effective, outside, 0));
                    }
                    ("this lambda".to_string(), used, *body)
                }
                // Its type sets no limit, so it may use anything.
                Made::Other(at) => {
                    errors.push((*at, format!("this function value's type sets no `uses` limit, so it can't be given where {shown} is allowed: write `uses` in its type (spec 3.4)")));
                    continue;
                }
            };
            // A limit that lists something allows the defaults too (8.1).
            let defaults = match limit.is_empty() {
                true => BTreeSet::new(),
                false => self.defaults_at(at.start),
            };
            let allowed = |c: &&String| {
                covers(&limit, c) || defaults.iter().any(|d| kavach_resolver::cap_covers(d, c))
            };
            for cap in used.iter().filter(|c| !allowed(c)) {
                errors.push((at, format!("{what} uses {cap}, but the function type it is given as allows {shown} (spec 3.4)")));
            }
        }
        errors
    }

    /// `json.describe(f)` (spec 2.12): `f` must name a function, which is
    /// described, not used, so it costs no capability here. Its whole
    /// type is noted at the argument, for the description.
    pub(crate) fn describe_call(&mut self, args: &[kavach_ast::Arg], span: Span) -> Ty {
        let fn_schema = self.builtin_ty("FnSchema");
        let named = match args {
            [a] if a.name.is_none() => match &a.value.kind {
                ExprKind::Name(id) => self
                    .res
                    .uses
                    .get(&id.span.start)
                    .copied()
                    .filter(|d| matches!(self.res.defs[*d].kind, DefKind::Fn))
                    .map(|d| (d, a.value.span)),
                _ => None,
            },
            _ => None,
        };
        let Some((def, at)) = named else {
            // A function value: described when it is a named function
            // (decision D1 in spec 2.12), `none` for a lambda.
            if let [a] = args
                && a.name.is_none()
            {
                let t = self.value(&a.value, None);
                if matches!(self.inf.resolve(&t), Ty::Fn(..)) {
                    return Ty::Optional(Box::new(fn_schema));
                }
            }
            self.error(
                span,
                Code::Arguments,
                "`json.describe` takes a function: `json.describe(create)` (spec 2.12)",
            );
            return fn_schema;
        };
        let Some(sig) = self.fns.get(&def).cloned() else {
            return fn_schema;
        };
        if !sig.generics.is_empty() {
            self.error(at, Code::Arguments, "a generic function has no one description: describe a function that calls it with the types it takes (spec 2.12)");
            return fn_schema;
        }
        let mut parts: Vec<Ty> = sig.params.iter().map(|p| p.ty.clone()).collect();
        parts.push(sig.ret.clone());
        parts.extend(sig.errors.clone());
        for t in &parts {
            let t = self.inf.resolve(t);
            if matches!(t, Ty::Fn(..) | Ty::Tuple(_))
                || matches!(&t, Ty::Map(k, _) if **k != Ty::Prim(crate::Prim::String))
                || t == Ty::Prim(crate::Prim::BigInt)
            {
                let shown = self.show(&t);
                self.error(at, Code::TypeMismatch, format!("`{shown}` has no JSON Schema, so this function can't be described (spec 2.12)"));
            }
        }
        let t = self.fn_value_ty(&sig);
        self.expr_types.push((at, t));
        fn_schema
    }

    /// A function's type as a value: its parameters, and its result with
    /// its error.
    pub(crate) fn fn_value_ty(&self, sig: &crate::checker::FnSig) -> Ty {
        let ret = match &sig.errors {
            Some(e) => Ty::Result(Box::new(sig.ret.clone()), Box::new(e.clone())),
            None => sig.ret.clone(),
        };
        let params = sig.params.iter().map(|p| p.ty.clone()).collect();
        Ty::Fn(params, Box::new(ret), None)
    }
}

/// Whether `limit` covers `cap`: `Fs` covers `Fs.read`.
fn covers(limit: &[String], cap: &str) -> bool {
    limit.iter().any(|l| kavach_resolver::cap_covers(l, cap))
}

impl Checker<'_> {
    /// A dict literal whose function values differ in type: says where such
    /// functions go (spec 3.4), after the mismatch reported since `before`.
    pub(crate) fn dict_of_functions_hint(&mut self, before: usize, at: Span) {
        if let Some(e) = self.errors[before..].iter_mut().find(|e| e.span == at)
            && e.message.starts_with("expected `fn(")
            && e.message.contains("found `fn(")
        {
            e.message.push_str(": a dict holds one type of value, so functions of different types go in a record, or in a dict of a union of their shapes (spec 3.4)");
        }
    }
}
