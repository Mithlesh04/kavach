// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The judging half of scalar replacement: which candidates must stay
//! whole. See the module doc in `sroa.rs`.

use super::{as_local, as_store, each_child};
use kavach_kir::ir::*;

/// What a scan knows: the locals already kept whole, each list
/// candidate's length, and which locals hold a flat list (`flat_width`),
/// whose items can be read a field at a time.
pub(super) struct Scan<'a> {
    pub(super) keep: &'a [bool],
    pub(super) lens: &'a [Option<usize>],
    pub(super) flat: &'a [bool],
}

/// Whether `value`, stored into a split record, is an item of a flat list
/// read field by field: `xs[i]` with `xs` a local flat list, and an index
/// that leaves `xs` alone (`keeps_base`).
pub(super) fn flat_item(value: &Expr, flat: &[bool]) -> bool {
    matches!(&value.kind, ExprKind::Index(base, idx)
        if as_local(base).is_some_and(|o| flat.get(o as usize) == Some(&true))
            && kavach_kir::walk::keeps_base(base, idx))
}

impl Scan<'_> {
    /// Walks `b` reporting every candidate that must stay whole. A copy
    /// between a split and a kept local keeps both sides consistent.
    pub(super) fn block(&self, b: &Block, out: &mut impl FnMut(Local)) {
        self.stmts(b, out);
        if let Some(v) = &b.value {
            self.expr(v, out);
        }
    }

    fn stmts(&self, b: &Block, out: &mut impl FnMut(Local)) {
        for s in &b.stmts {
            if let Some((l, value)) = as_store(s) {
                self.store(l, value, out);
                continue;
            }
            match s {
                Stmt::Expr(e) | Stmt::Return(Some(e)) => self.expr(e, out),
                // A fallible call fills its result whole.
                Stmt::LetResult { value, error, call } => {
                    out(*value);
                    out(*error);
                    self.expr(call, out);
                }
                Stmt::While { cond, body } => {
                    self.expr(cond, out);
                    self.block(body, out);
                }
                Stmt::ForRange {
                    start, end, body, ..
                } => {
                    self.expr(start, out);
                    self.expr(end, out);
                    self.block(body, out);
                }
                Stmt::ForEach {
                    var, list, body, ..
                } => {
                    out(*var);
                    out(*list);
                    self.block(body, out);
                }
                Stmt::Check { cond, .. } => self.expr(cond, out),
                Stmt::Print(parts) => {
                    for p in parts {
                        if let PrintPart::Value(e) = p {
                            self.expr(e, out);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// `l = value`: the forms the pass can split, or both sides kept.
    fn store(&self, l: Local, value: &Expr, out: &mut impl FnMut(Local)) {
        match &value.kind {
            ExprKind::Record { variant: 0, fields } => {
                for x in fields {
                    self.expr(x, out);
                }
            }
            // A list literal: splittable like a record build (the pre-scan
            // made sure every store to a candidate has the same length).
            ExprKind::List(items) => {
                for x in items {
                    self.expr(x, out);
                }
            }
            ExprKind::Local(o) | ExprKind::Move(o) if value.ty.is_ref() => {
                // A copy: a kept source keeps the target (its value came
                // from somewhere whole); a kept target rebuilds from a
                // split source, which is fine.
                if self.keep[*o as usize] {
                    out(l);
                }
            }
            ExprKind::SetField(base, _, v) => {
                self.expr(v, out);
                match as_local(base) {
                    // A whole base makes a whole copy: the target stays
                    // whole too (the rewrite can't explode it from a whole
                    // record).
                    Some(o) if self.keep[o as usize] => out(l),
                    Some(_) => {}
                    None => {
                        self.expr(base, out);
                        out(l);
                    }
                }
            }
            // An item of a flat list: each field is read in the list's
            // buffer, so no object is made for it.
            ExprKind::Index(_, idx) if flat_item(value, self.flat) => self.expr(idx, out),
            // A record chosen by `if` (or `match`, lowered to `if`s): each
            // branch stores its own value, field by field.
            ExprKind::If(c, a, b) => {
                self.expr(c, out);
                for branch in [a, b] {
                    self.stmts(branch, out);
                    match &branch.value {
                        Some(v) => self.store(l, v, out),
                        None => out(l),
                    }
                }
            }
            // An inlined call: the block's statements are ordinary code,
            // and its value is what is stored.
            ExprKind::Block(b) => {
                self.stmts(b, out);
                match &b.value {
                    Some(v) => self.store(l, v, out),
                    None => out(l),
                }
            }
            _ => {
                self.expr(value, out);
                out(l);
            }
        }
    }

    /// The item of a flat list's `set` or `push`: a local read whole is
    /// fine (rebuilt as its fields), also as a block's value.
    fn item(&self, e: &Expr, out: &mut impl FnMut(Local)) {
        match &e.kind {
            ExprKind::Local(_) | ExprKind::Move(_) => {}
            ExprKind::Block(b) => {
                self.stmts(b, out);
                if let Some(v) = &b.value {
                    self.item(v, out);
                }
            }
            _ => self.expr(e, out),
        }
    }

    /// Any whole-record read outside the store forms keeps the local,
    /// except `x.field`, which splits.
    fn expr(&self, e: &Expr, out: &mut impl FnMut(Local)) {
        match &e.kind {
            ExprKind::Local(l) | ExprKind::Move(l) => out(*l),
            ExprKind::GetField(base, _) if as_local(base).is_some() => {}
            // `xs[2]` with a constant index in range reads one element.
            ExprKind::Index(base, idx) => match (as_local(base), &idx.kind) {
                (Some(o), ExprKind::Int(k))
                    if self.lens[o as usize].is_some_and(|n| (0..n as i128).contains(k)) => {}
                _ => {
                    self.expr(base, out);
                    self.expr(idx, out);
                }
            },
            ExprKind::Assign(l, v) => self.store(*l, v, out),
            // An item stored into or pushed onto a flat list goes in field
            // by field: a split record is rebuilt there, with no object.
            ExprKind::Rt(RtOp::ListSet | RtOp::ListPush, args)
                if as_local(&args[0]).is_some_and(|o| self.flat.get(o as usize) == Some(&true)) =>
            {
                let (item, rest) = args.split_last().expect("a list and an item");
                rest.iter().for_each(|x| self.expr(x, out));
                self.item(item, out);
            }
            ExprKind::If(c, a, b) => {
                self.expr(c, out);
                self.block(a, out);
                self.block(b, out);
            }
            ExprKind::Fallback(a, b) => {
                self.block(a, out);
                self.block(b, out);
            }
            ExprKind::Block(b) => self.block(b, out),
            _ => each_child(e, &mut |x| self.expr(x, out)),
        }
    }
}
