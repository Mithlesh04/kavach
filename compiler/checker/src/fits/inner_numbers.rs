// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Numbers inside a type, as in `[String<max: 3>]` (spec 2.9): a plain
//! `[String]` is not given for one, as nothing would check its items. A
//! value's own number is `coerce_sized`'s.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Expr, ExprKind};

impl Checker<'_> {
    /// Whether each part of `actual` has a number where the part in the
    /// same place of `expected` has one, the two types being the same
    /// apart from numbers.
    pub(crate) fn inner_numbers_fit(&self, actual: &Ty, expected: &Ty) -> bool {
        let (a, e) = (
            self.inf.shallow_keep(actual),
            self.inf.shallow_keep(expected),
        );
        let part = |x: &Ty, y: &Ty| {
            let (x, y) = (self.inf.shallow_keep(x), self.inf.shallow_keep(y));
            let numbered = matches!(y, Ty::Sized(..));
            let without = !matches!(x, Ty::Sized(..) | Ty::Var(_) | Ty::Error | Ty::Never);
            !(numbered && without) && self.inner_numbers_fit(&x, &y)
        };
        let all = |xs: &[Ty], ys: &[Ty]| xs.iter().zip(ys).all(|(x, y)| part(x, y));
        match (&a, &e) {
            (Ty::Sized(x, ..) | Ty::Frozen(x, ..) | Ty::Variants(x, ..), _) => {
                self.inner_numbers_fit(x, &e)
            }
            (_, Ty::Sized(y, ..) | Ty::Frozen(y, ..) | Ty::Variants(y, ..)) => {
                self.inner_numbers_fit(&a, y)
            }
            (Ty::List(x), Ty::List(y))
            | (Ty::Set(x), Ty::Set(y))
            | (Ty::Optional(x), Ty::Optional(y))
            | (Ty::Range(x), Ty::Range(y)) => part(x, y),
            (Ty::Map(k1, v1), Ty::Map(k2, v2)) | (Ty::Result(k1, v1), Ty::Result(k2, v2)) => {
                part(k1, k2) && part(v1, v2)
            }
            // A function's parameters take values the other way.
            (Ty::Fn(ap, ar, _), Ty::Fn(ep, er, _)) => all(ep, ap) && part(ar, er),
            (Ty::Tuple(xs), Ty::Tuple(ys))
            | (Ty::Adt(_, xs), Ty::Adt(_, ys))
            | (Ty::Builtin(_, xs), Ty::Builtin(_, ys)) => all(xs, ys),
            (Ty::Anon(xs, _), Ty::Anon(ys, _)) => {
                xs.iter().zip(ys).all(|((_, x), (_, y))| part(x, y))
            }
            _ => true,
        }
    }

    /// The message for `e`, whose type `actual` is `expected` but for a
    /// number inside, if that is the mismatch.
    pub(crate) fn inner_mismatch(&self, e: &Expr, expected: &Ty, actual: &Ty) -> Option<String> {
        if self.inner_numbers_fit(actual, expected)
            || self.inf.resolve_plain(actual) != self.inf.resolve_plain(expected)
        {
            return None;
        }
        let (want, got) = (self.show(expected), self.show(actual));
        if matches!(self.inf.shallow(expected), Ty::Fn(..)) {
            return Some(format!(
                "expected `{want}`, found `{got}`, which takes or gives values that may not fit: call it in a lambda, as in `x => f(x)`, which checks them (spec 2.9)"
            ));
        }
        // A list or set of texts: each is made one that fits.
        let item = match self.inf.shallow(expected) {
            Ty::List(t) | Ty::Set(t) => self.inf.shallow_keep(&t),
            _ => Ty::Unit,
        };
        let text = matches!(self.inf.shallow(&item), Ty::Prim(Prim::String));
        let how = match &e.kind {
            ExprKind::Name(x) if text => {
                let item = self.show(&item);
                format!(": check each text, as in `{}.map(x => {item}(x))`", x.name)
            }
            _ => ": nothing has checked them".to_string(),
        };
        Some(format!(
            "expected `{want}`, found `{got}`, whose parts may not fit{how} (spec 2.9)"
        ))
    }
}
