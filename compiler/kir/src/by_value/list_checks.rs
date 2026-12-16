// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is checked before a list kept by value (`lists.rs`) is read or
//! changed: a place in it, room for one more item, and, while building,
//! whether it may grow at all.

use super::Rewriter;
use super::lists::{cmp, if_then, int, panic, text};
use crate::{BinOp, Block, Expr, ExprKind as K, Stmt, Type};

/// The panic of a list of leaves `list` that is full, before it grows.
pub(super) fn full_check(list: &[Expr], line: u32) -> Stmt {
    let full = vec![
        text("the list is full (max ", line),
        list[1].clone(),
        text(")", line),
    ];
    if_then(
        cmp(BinOp::Ge, list[0].clone(), list[1].clone()),
        vec![panic(full, line)],
    )
}

impl Rewriter<'_, '_> {
    /// Reports `list`, which a `push` or an `insert` would grow, when it
    /// has no limit known when building.
    pub(super) fn may_grow(&mut self, list: &Expr, line: u32) {
        if matches!(list.kind, K::Move(m) | K::Local(m) if self.unlimited.contains(&m)) {
            let why = "a list without a limit known when building, which a board can't grow: give it a type with `max` (spec 10.19)";
            self.problem(line, why);
        }
    }

    /// A panic when `i` is not an index of a list of `len` items.
    pub(super) fn index_check(&mut self, i: &Expr, len: &Expr) -> Stmt {
        self.place_check(i, len, len)
    }

    /// A panic when `i` is not a place before `end` in a list of `len`
    /// items.
    pub(super) fn place_check(&mut self, i: &Expr, end: &Expr, len: &Expr) -> Stmt {
        let line = i.line;
        let outside = Expr {
            kind: K::Or(
                Box::new(cmp(BinOp::Lt, i.clone(), int(0, line))),
                Box::new(cmp(BinOp::Ge, i.clone(), end.clone())),
            ),
            ty: Type::Bool,
            line,
        };
        let message = |items: &str| {
            vec![
                text("index ", line),
                i.clone(),
                text(" is out of range: the list has ", line),
                len.clone(),
                text(items, line),
            ]
        };
        let one = cmp(BinOp::Eq, len.clone(), int(1, line));
        let which = Stmt::Expr(Expr {
            kind: K::If(
                Box::new(one),
                Block {
                    stmts: vec![panic(message(" item"), line)],
                    value: None,
                },
                Block {
                    stmts: vec![panic(message(" items"), line)],
                    value: None,
                },
            ),
            ty: Type::Unit,
            line,
        });
        if_then(outside, vec![which])
    }
}
