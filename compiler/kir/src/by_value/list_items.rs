// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The items of a list kept by value (`lists.rs`): a number, `Bool` or
//! `Char` is packed, as large as it is; a record, tuple, union or
//! optional of numbers is its leaves (`layout.rs`), one 8-byte word
//! each, item after item.

use super::lists::{cmp, int, read, size};
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Local, RtOp, Stmt, Type};

fn fast(o: FastOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Fast(o, Box::new(a), Box::new(b)),
        ty: Type::I64,
        line,
    }
}

impl Rewriter<'_, '_> {
    /// The leaves of an item of type `item` kept as words; `None` for a
    /// number, `Bool` or `Char`.
    pub(super) fn words(&mut self, item: Type) -> Option<Vec<Type>> {
        match self.layouts.record_item(item) {
            true => self.layouts.leaves(item),
            false => None,
        }
    }

    /// The bytes one item takes.
    pub(super) fn stride(&mut self, item: Type) -> i64 {
        match self.words(item) {
            Some(w) => 8 * w.len() as i64,
            None => size(item),
        }
    }

    /// Where leaf `j` of item `i` (a local or a constant) of the items at
    /// `addr` is.
    fn word_at(&mut self, addr: &Expr, i: &Expr, item: Type, j: usize) -> Expr {
        let line = i.line;
        let start = fast(FastOp::Mul, i.clone(), int(self.stride(item), line));
        let at = fast(FastOp::Add, addr.clone(), start);
        fast(FastOp::Add, at, int(8 * j as i64, line))
    }

    /// Item `i` (a local or a constant) of the items at `addr`, as its
    /// leaves.
    pub(super) fn read_item(&mut self, addr: &Expr, i: &Expr, item: Type) -> Vec<Expr> {
        let Some(words) = self.words(item) else {
            return vec![read(addr, i.clone(), item)];
        };
        (words.into_iter().enumerate())
            .map(|(j, t)| {
                let at = self.word_at(addr, i, item, j);
                super::lists::rt(RtOp::PtrRead, vec![at], t, i.line)
            })
            .collect()
    }

    /// Writes item `i` (a local or a constant) of the items at `addr`,
    /// from its leaves.
    pub(super) fn write_item(
        &mut self,
        addr: &Expr,
        i: &Expr,
        values: &[Expr],
        item: Type,
    ) -> Vec<Stmt> {
        if self.words(item).is_none() {
            let at = fast(
                FastOp::Add,
                addr.clone(),
                fast(FastOp::Mul, i.clone(), int(size(item), i.line)),
            );
            let v = values[0].clone();
            return vec![Stmt::Expr(super::lists::rt(
                RtOp::PtrWrite,
                vec![at, v],
                Type::Unit,
                i.line,
            ))];
        }
        (values.iter().enumerate())
            .map(|(j, v)| {
                let at = self.word_at(addr, i, item, j);
                Stmt::Expr(super::lists::rt(
                    RtOp::PtrWrite,
                    vec![at, v.clone()],
                    Type::Unit,
                    i.line,
                ))
            })
            .collect()
    }

    /// The leaves of item value `e`, each a local or a constant.
    pub(super) fn item_leaves(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Vec<Expr> {
        if self.words(e.ty).is_some() {
            return self.agg(e, out);
        }
        let mut pre = Vec::new();
        let v = self.scalar_in(e, &mut pre);
        out.extend(pre);
        vec![self.materialize(v, out)]
    }

    /// Whether two items, as their leaves, differ.
    pub(super) fn items_differ(&mut self, a: Vec<Expr>, b: Vec<Expr>) -> Expr {
        let line = a[0].line;
        let mut differ = Expr {
            kind: K::Bool(false),
            ty: Type::Bool,
            line,
        };
        for (x, y) in a.into_iter().zip(b) {
            let ne = super::lists::cmp(BinOp::Ne, x, y);
            differ = Expr {
                kind: K::Or(Box::new(differ), Box::new(ne)),
                ty: Type::Bool,
                line,
            };
        }
        differ
    }

    /// `for var in list`, `index` counting from 0, as a `while` loop
    /// over the items.
    pub(super) fn for_each(
        &mut self,
        var: Local,
        index: Local,
        list: Local,
        body: &Block,
        out: &mut Vec<Stmt>,
    ) {
        let line = self.line;
        let leaves: Vec<Expr> = (self.split[&list].clone().iter())
            .map(|l| local(*l, self.locals[*l as usize], line))
            .collect();
        let item = self
            .was
            .get(&var)
            .copied()
            .unwrap_or(self.locals[var as usize]);
        out.push(Stmt::Let(index, int(-1, line)));
        let at = local(index, Type::I64, line);
        let next = fast(FastOp::Add, at.clone(), int(1, line));
        let mut stmts = vec![Stmt::Let(index, next.clone())];
        let vars = self.split.get(&var).cloned().unwrap_or_else(|| vec![var]);
        let read = self.read_item(&leaves[2], &at, item);
        stmts.extend(vars.into_iter().zip(read).map(|(v, r)| Stmt::Let(v, r)));
        stmts.extend(self.block(body).stmts);
        out.push(Stmt::While {
            cond: cmp(BinOp::Lt, next, leaves[0].clone()),
            body: Block { stmts, value: None },
        });
    }
}
