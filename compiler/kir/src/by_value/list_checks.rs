// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What is checked before a list kept by value (`lists.rs`) is read or
//! changed: a place in it, room for one more item, and, while building,
//! whether it may grow at all. And the panic all of them end in.

use super::Rewriter;
use super::lists::{cmp, if_then, int, rt, text};
use crate::{BinOp, Block, Expr, ExprKind as K, RtOp, Stmt, Type};

/// `panic` with a message of these parts, written one by one.
pub(super) fn panic(mut parts: Vec<Expr>, line: u32) -> Stmt {
    // About a secret: its values aren't shown (spec 8.7), nor whether
    // there is one item or byte.
    if line & crate::SECRET_LINE != 0 {
        for p in &mut parts {
            match &p.kind {
                K::Str(s) => {
                    let many = s
                        .strip_prefix(" byte ")
                        .map(|rest| format!(" bytes {rest}"));
                    match many {
                        Some(many) => *p = text(&many, line),
                        None if s == " item" => *p = text(" items", line),
                        None => {}
                    }
                }
                _ => *p = text("<secret>", line),
            }
        }
    }
    let message = Expr {
        kind: K::Format(parts),
        ty: Type::Unit,
        line,
    };
    Stmt::Expr(rt(RtOp::PanicText, vec![message], Type::Unit, line))
}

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
