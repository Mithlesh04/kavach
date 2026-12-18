// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `insert`, `remove`, `remove_many` and `swap` on a list kept by value
//! (`lists.rs`): its items move within its own room. What `remove_many`
//! gives back has a room as large as the list's, as it can't hold more.

use super::list_checks::{full_check, panic};
use super::lists::{cmp, if_then, int, op, text};
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Local, RtOp, Stmt, Type};

fn add(a: &Expr, n: i64) -> Expr {
    op(FastOp::Add, a.clone(), int(n, a.line))
}

impl Rewriter<'_, '_> {
    /// The list of `e`, an edit `o` of its first argument, after it: the
    /// same leaves, its items moved in place.
    pub(super) fn list_edit(
        &mut self,
        o: RtOp,
        args: &[Expr],
        item: Type,
        line: u32,
        out: &mut Vec<Stmt>,
    ) -> Option<Vec<Expr>> {
        let list = self.agg(&args[0], out);
        let K::Local(len) = list[0].kind else {
            return None;
        };
        match o {
            RtOp::ListInsert => {
                let at = self.item_leaves(&args[1], out).remove(0);
                let value = self.item_leaves(&args[2], out);
                // At the length, it goes at the end.
                let end = self.materialize(add(&list[0], 1), out);
                out.push(self.place_check(&at, &end, &list[0]));
                out.push(full_check(&list, line));
                // From the end, so no item is written over.
                let k = self.counter(list[0].clone(), out);
                let mut body = Vec::new();
                let before = self.materialize(add(&k, -1), &mut body);
                self.move_item(&list[2], &before, &k, item, &mut body);
                body.push(step(&k, -1));
                out.push(while_(cmp(BinOp::Gt, k, at.clone()), body));
                let writes = self.write_item(&list[2], &at, &value, item);
                out.extend(writes);
                out.push(Stmt::Let(len, add(&list[0], 1)));
            }
            // `xs.remove(at)` read the item first, which checked `at`.
            RtOp::ListRemove => {
                let at = self.item_leaves(&args[1], out).remove(0);
                let k = self.counter(at, out);
                out.push(Stmt::Let(len, add(&list[0], -1)));
                let mut body = Vec::new();
                let after = self.materialize(add(&k, 1), &mut body);
                self.move_item(&list[2], &after, &k, item, &mut body);
                body.push(step(&k, 1));
                out.push(while_(cmp(BinOp::Lt, k, list[0].clone()), body));
            }
            RtOp::ListSwap => {
                let i = self.item_leaves(&args[1], out).remove(0);
                let j = self.item_leaves(&args[2], out).remove(0);
                out.push(self.index_check(&i, &list[0]));
                out.push(self.index_check(&j, &list[0]));
                let first = self.read_held(&list[2], &i, item, out);
                self.move_item(&list[2], &j, &i, item, out);
                let writes = self.write_item(&list[2], &j, &first, item);
                out.extend(writes);
            }
            // The second half of `xs.remove_many(places)`: each item at no
            // place goes to the next free one.
            RtOp::ListRemoveMany => {
                let places = self.agg(&args[1], out);
                let (from, to) = (
                    self.counter(int(0, line), out),
                    self.counter(int(0, line), out),
                );
                let mut body = Vec::new();
                let taken = self.is_place(&places, &from, &places[0], &mut body);
                let mut kept = Vec::new();
                self.move_item(&list[2], &from, &to, item, &mut kept);
                kept.push(step(&to, 1));
                let stays = cmp(BinOp::Eq, taken, int(0, line));
                body.push(if_then(stays, kept));
                body.push(step(&from, 1));
                out.push(while_(cmp(BinOp::Lt, from, list[0].clone()), body));
                out.push(Stmt::Let(len, to));
            }
            _ => return None,
        }
        Some(list)
    }

    /// The first half of `xs.remove_many(places)`: the items of `args[0]`
    /// at the positions `args[1]`, in that order, written to `room`; how
    /// many. A position out of range or given twice panics.
    pub(super) fn items_at(&mut self, args: &[Expr], room: &Expr, out: &mut Vec<Stmt>) -> Expr {
        let line = room.line;
        let item = self.item(args[0].ty).unwrap_or(Type::I64);
        let list = self.agg(&args[0], out);
        let places = self.agg(&args[1], out);
        let k = self.counter(int(0, line), out);
        let mut body = Vec::new();
        let at = self
            .read_held(&places[2], &k, Type::I64, &mut body)
            .remove(0);
        body.push(self.index_check(&at, &list[0]));
        let twice = self.is_place(&places, &at, &k, &mut body);
        let why = vec![
            text("`remove_many` was given position ", line),
            at.clone(),
            text(" twice", line),
        ];
        let again = cmp(BinOp::Ne, twice, int(0, line));
        body.push(if_then(again, vec![panic(why, line)]));
        let value = self.read_item(&list[2], &at, item);
        let writes = self.write_item(room, &k, &value, item);
        body.extend(writes);
        body.push(step(&k, 1));
        out.push(while_(cmp(BinOp::Lt, k, places[0].clone()), body));
        places[0].clone()
    }

    /// 1 when `at` is one of the first `n` of `places`, 0 when it isn't.
    fn is_place(&mut self, places: &[Expr], at: &Expr, n: &Expr, out: &mut Vec<Stmt>) -> Expr {
        let line = at.line;
        let found = self.counter(int(0, line), out);
        let K::Local(it) = found.kind else {
            return found;
        };
        let j = self.counter(int(0, line), out);
        let mut body = Vec::new();
        let place = self
            .read_held(&places[2], &j, Type::I64, &mut body)
            .remove(0);
        let same = cmp(BinOp::Eq, place, at.clone());
        body.push(if_then(same, vec![Stmt::Let(it, int(1, line))]));
        body.push(step(&j, 1));
        out.push(while_(cmp(BinOp::Lt, j, n.clone()), body));
        found
    }

    /// A new local that starts as `n`.
    fn counter(&mut self, n: Expr, out: &mut Vec<Stmt>) -> Expr {
        let line = n.line;
        let k: Local = self.new_local(Type::I64);
        out.push(Stmt::Let(k, n));
        local(k, Type::I64, line)
    }

    /// Item `i` of the items at `addr`, each leaf in a local.
    fn read_held(&mut self, addr: &Expr, i: &Expr, item: Type, out: &mut Vec<Stmt>) -> Vec<Expr> {
        (self.read_item(addr, i, item).into_iter())
            .map(|v| self.materialize(v, out))
            .collect()
    }

    /// Item `from` of the items at `addr`, written as item `to`.
    fn move_item(&mut self, addr: &Expr, from: &Expr, to: &Expr, item: Type, out: &mut Vec<Stmt>) {
        let value = self.read_held(addr, from, item, out);
        let writes = self.write_item(addr, to, &value, item);
        out.extend(writes);
    }
}

/// `k += n` for a counter `k`.
fn step(k: &Expr, n: i64) -> Stmt {
    match k.kind {
        K::Local(l) => Stmt::Let(l, add(k, n)),
        _ => Stmt::Expr(k.clone()),
    }
}

fn while_(cond: Expr, stmts: Vec<Stmt>) -> Stmt {
    Stmt::While {
        cond,
        body: Block { stmts, value: None },
    }
}
