// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The names `in_place` gives: to a variable a function changes instead of
//! its own parameter, and to what is worked out before the changes.

use super::in_place::Known;
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::{Expr, ExprKind, Ident, Pattern, PatternKind, Span, Stmt, StmtKind};
use kavach_resolver::{Def, DefId, DefKind};
use std::collections::HashMap;

/// A variable or a parameter, or `self`.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Var {
    Named(DefId),
    Myself,
}

/// Makes each name of variable `old` one of `new`.
pub(super) struct Renamed<'a> {
    pub(super) old: Var,
    pub(super) new: (DefId, String),
    pub(super) uses: &'a mut HashMap<u32, DefId>,
}

impl VisitMut for Renamed<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let at = e.span.start;
        let is_old = match (&e.kind, self.old) {
            (ExprKind::Name(_), Var::Named(old)) => self.uses.get(&at) == Some(&old),
            (ExprKind::SelfValue, Var::Myself) => true,
            _ => false,
        };
        if is_old {
            self.uses.insert(at, self.new.0);
            e.kind = ExprKind::Name(Ident {
                name: self.new.1.clone(),
                span: e.span,
            });
        }
    }
}

impl Known<'_> {
    /// A new variable of type `ty`, which `name` makes and the places in
    /// `uses` read.
    pub(super) fn new_variable(
        &mut self,
        name: &Ident,
        mutable: bool,
        ty: Ty,
        uses: &[Span],
    ) -> DefId {
        let def = self.resolution.defs.len();
        self.resolution.defs.push(Def {
            name: name.name.clone(),
            kind: DefKind::Local { mutable },
            span: Some(name.span),
        });
        for at in uses {
            self.resolution.uses.insert(at.start, def);
            (self.expr_types).insert((at.start, at.end), ty.clone());
        }
        self.local_types.insert(def, ty);
        def
    }

    /// `const new = x`, for the `x` of `l + x`, which becomes the name; of
    /// `[item]` the item gets the name, so no list is made for it.
    pub(super) fn added_first(&mut self, l: &Expr, x: &mut Expr) -> Option<Stmt> {
        let list = self.expr_types.get(&x.type_key())?;
        let alone = match (&x.kind, list) {
            (ExprKind::List(items), Ty::List(of)) if items.len() == 1 => {
                self.expr_types.get(&items[0].type_key()) == Some(&**of)
            }
            _ => false,
        };
        let named = match &mut x.kind {
            ExprKind::List(items) if alone => &mut items[0],
            _ => x,
        };
        self.named_first(l.span.end, " + ", named)
    }

    /// `const new = e`, and `e` becomes the name. In the source, `between`
    /// is at `after`: no name starts there, and by where it is a name is
    /// known.
    pub(super) fn named_first(&mut self, after: u32, between: &str, e: &mut Expr) -> Option<Stmt> {
        let there = self.src.get(after as usize..)?.starts_with(between);
        there.then_some(())?;
        let at = |k: u32| Span {
            start: after + k,
            end: after + k + 1,
        };
        let id = |k: u32| Ident {
            // No name of the program's: it has a space.
            name: "new item".to_string(),
            span: at(k),
        };
        let ty = self.expr_types.get(&e.type_key())?.clone();
        self.new_variable(&id(0), false, ty, &[at(1)]);
        let name = Expr {
            kind: ExprKind::Name(id(1)),
            span: at(1),
        };
        let value = std::mem::replace(e, name);
        let span = value.span;
        Some(Stmt {
            kind: StmtKind::Let {
                mutable: false,
                pattern: Pattern {
                    kind: PatternKind::Binding(id(0)),
                    span: at(0),
                },
                ty: None,
                value,
            },
            span,
        })
    }
}
