// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The one type the items of a list literal, or the values of a dict one,
//! have together (spec 2.2). Where a type is written, each is checked
//! against it. Where none is, the first value says what it is, and a
//! `none` among the values makes it optional, as a branch's does (2.7).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::*;

/// The type the values of one literal are checked against.
pub(crate) struct Common {
    pub(crate) want: Ty,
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
        Common { want }
    }

    /// Checks `x`, one of the values. Gives its own type when it doesn't
    /// fit, for the caller's message.
    pub(crate) fn check_common(&mut self, common: &mut Common, x: &Expr) -> Result<(), Ty> {
        let actual = self.value(x, Some(&common.want));
        match self.fits(&actual, &common.want, crate::fits::Flow::Value(x)) {
            true => Ok(()),
            false => Err(actual),
        }
    }
}

/// Whether `e` is `none`, or an `if`, `match` or `for` that gives it.
fn gives_none(e: &Expr) -> bool {
    let last = |b: &Block| {
        matches!(b.stmts.last().map(|s| &s.kind), Some(StmtKind::Expr(x)) if gives_none(x))
    };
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
        _ => false,
    }
}
