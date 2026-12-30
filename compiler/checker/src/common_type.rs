// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The one type the items of a list literal, or the values of a dict one,
//! have together (spec 2.2). Where a type is written, each is checked
//! against it. Where none is, the first value says what it is, and a
//! `none` among the values makes it optional, as a branch's does (2.7).

use crate::checker::Checker;
use crate::ty::{SizeKind, Ty};
use kavach_ast::*;

/// The type the values of one literal are checked against.
pub(crate) struct Common {
    pub(crate) want: Ty,
    /// Whether the values decide it: no type says what they are.
    open: bool,
    /// The type of the values so far, with the own numbers of collections
    /// that all of them have: `want` has none when the values decide it.
    numbers: Option<Ty>,
    /// Each value's own type, when the values decide it.
    pub(crate) found: Vec<Ty>,
    /// The error about the first value that doesn't fit, when the values
    /// decide the type: one for each literal.
    pub(crate) told: Option<usize>,
}

impl Checker<'_> {
    /// What `values` are checked against: `expected`, or when nothing says
    /// their type yet, one they decide.
    pub(crate) fn common_type<'e>(
        &mut self,
        expected: Option<Ty>,
        mut values: impl Iterator<Item = &'e Expr>,
    ) -> Common {
        let open = expected.as_ref().is_none_or(|t| self.inf.is_open(t));
        let want = match expected {
            Some(t) if !open => t,
            _ if values.any(gives_none) => Ty::Optional(Box::new(self.fresh())),
            _ => self.fresh(),
        };
        Common {
            want,
            open,
            numbers: None,
            found: Vec::new(),
            told: None,
        }
    }

    /// Checks `x`, one of the values. Gives its own type when it doesn't
    /// fit, for the caller's message.
    pub(crate) fn check_common(&mut self, common: &mut Common, x: &Expr) -> Result<(), Ty> {
        // After one that doesn't fit, the first value's type says nothing
        // of the others, but for a function's parameters.
        let hint = common.told.is_none()
            || matches!(x.kind, ExprKind::Lambda { .. } | ExprKind::DotLambda(_));
        // A `1` is a float only where the type is written (spec 2.1).
        if self.whole_given(x, &common.want).is_some() {
            return Ok(());
        }
        let want = self.worked_out(&common.want);
        let actual = self.value(x, hint.then_some(&want));
        let actual = self.some_value(x, actual, "use");
        if common.open {
            common.found.push(actual.clone());
        }
        // Values that decide the type may differ in a number (2.9).
        let given = match common.open {
            true => self.inf.without_numbers(&actual),
            false => actual.clone(),
        };
        if !self.fits(&given, &common.want, crate::fits::Flow::Value(x))
            && !self.range_given(x, &actual, &common.want)
        {
            return Err(actual);
        }
        common.numbers = Some(match common.numbers.take() {
            Some(so_far) => self.common_numbers(&so_far, &actual),
            None => actual,
        });
        Ok(())
    }

    /// Whether a value that doesn't fit gets an error: the first one does,
    /// as the others are most often the same mistake. So does each where
    /// a type is written.
    pub(crate) fn tell_common(&self, common: &mut Common) -> bool {
        let first = common.told.is_none();
        if common.open && first {
            common.told = Some(self.errors.len());
        }
        first || !common.open
    }

    /// The values' type, once each is checked: inside their parts, the
    /// numbers all of them have. An item's own number is never kept, as a
    /// longer one may be added later.
    pub(crate) fn common_of(&self, common: Common) -> Ty {
        let Some(mut given) = common.numbers else {
            return common.want;
        };
        while let Ty::Sized(base, ..) = self.inf.shallow_keep(&given) {
            given = *base;
        }
        self.numbered(&common.want, given)
    }

    /// `want`, with the own numbers of collections `given` has where
    /// `want` has none, when the two types are the same without them.
    pub(crate) fn numbered(&self, want: &Ty, given: Ty) -> Ty {
        let plain = self.inf.without_numbers(&given);
        let has_numbers = plain != self.inf.resolve_keep(&given);
        match has_numbers && plain == self.inf.resolve_keep(want) {
            true => given,
            false => want.clone(),
        }
    }

    /// `a` without each collection's own number that `b` doesn't have in
    /// the same place (spec 2.9, decision 0278).
    pub(crate) fn common_numbers(&self, a: &Ty, b: &Ty) -> Ty {
        let common = |x: &Ty, y: &Ty| Box::new(self.common_numbers(x, y));
        let (a_whole, b_whole) = (a, b);
        match (self.inf.shallow_keep(a), self.inf.shallow_keep(b)) {
            (a, Ty::Var(_) | Ty::Error | Ty::Never) => a,
            (Ty::Sized(x, kind, n), Ty::Sized(y, other, m)) => {
                let same = kind == other && self.inf.resolve(&n) == self.inf.resolve(&m);
                let base = common(&x, &y);
                match same {
                    true => Ty::Sized(base, kind, n),
                    // Two tensors of as many dimensions (spec 14.33).
                    false => match self.common_dims(a_whole, b_whole) {
                        Some(dims) => Ty::Sized(base, SizeKind::Dims, Box::new(dims)),
                        None => *base,
                    },
                }
            }
            (Ty::Optional(x), Ty::Optional(y)) => Ty::Optional(common(&x, &y)),
            (Ty::Optional(x), y) => Ty::Optional(common(&x, &y)),
            (x, Ty::Optional(y)) => *common(&x, &y),
            (Ty::Sized(x, ..), y) => *common(&x, &y),
            (x, Ty::Sized(y, ..)) => *common(&x, &y),
            (Ty::List(x), Ty::List(y)) => Ty::List(common(&x, &y)),
            (Ty::Set(x), Ty::Set(y)) => Ty::Set(common(&x, &y)),
            (Ty::Map(k, v), Ty::Map(j, w)) => Ty::Map(common(&k, &j), common(&v, &w)),
            (Ty::Tuple(xs), Ty::Tuple(ys)) if xs.len() == ys.len() => {
                Ty::Tuple(xs.iter().zip(&ys).map(|(x, y)| *common(x, y)).collect())
            }
            (Ty::Anon(xs, made), Ty::Anon(ys, _)) if xs.len() == ys.len() => {
                let fields = xs.iter().zip(&ys);
                let fields = fields.map(|((name, x), (_, y))| (name.clone(), *common(x, y)));
                Ty::Anon(fields.collect(), made)
            }
            (a, _) => a,
        }
    }
}

/// Whether `e` is `none`, or an `if`, `match`, `for` or `catch` that
/// gives it.
pub(crate) fn gives_none(e: &Expr) -> bool {
    let last = |b: &Block| matches!(b.stmts.last().map(|s| &s.kind), Some(StmtKind::Expr(x)) if gives_none(x));
    let other = |o: &Option<Box<Expr>>| o.as_deref().is_some_and(gives_none);
    match &e.kind {
        ExprKind::None => true,
        ExprKind::Block(b) | ExprKind::ItemsFor { body: b, .. } => last(b),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => last(then) || other(otherwise),
        ExprKind::Match { arms, .. } => arms.iter().any(|a| gives_none(&a.body)),
        // `a catch b catch none`: `b`'s handler gives it.
        ExprKind::Catch { handler, .. } => gives_none(handler),
        _ => false,
    }
}
