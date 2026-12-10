// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions rewritten for values kept by value (`by_value.rs`): `agg`
//! gives a value's leaves, each a local or a constant, with what makes
//! them put in `out` first; `scalar` rewrites an expression of any other
//! type, reading leaves where it used the whole value.

use super::layout::zero;
use super::{Rewriter, local, take};
use crate::{BinOp, Block, Expr, ExprKind as K, RtOp, Stmt, Type, UnOp};

impl Rewriter<'_, '_> {
    /// The leaves of `e`, whose type is kept by value.
    pub(super) fn agg(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Vec<Expr> {
        let line = e.line;
        let want = self.layouts.value_leaves(e.ty);
        // Text made here: `text.rs` writes it.
        if self.is_text(e.ty)
            && !matches!(
                e.kind,
                K::Local(_)
                    | K::Move(_)
                    | K::GetField(..)
                    | K::Index(..)
                    | K::Call(..)
                    | K::If(..)
                    | K::Block(_)
                    | K::Unwrap(_)
                    | K::Panic(_)
                    | K::Fail(_)
            )
        {
            return self.text_leaves(e, out);
        }
        let leaves = match &e.kind {
            K::Local(l) | K::Move(l) => match self.split.get(l).cloned() {
                Some(mut ls) => {
                    if self.errors.contains(l) {
                        ls.remove(0);
                    }
                    ls.iter()
                        .map(|l| local(*l, self.locals[*l as usize], line))
                        .collect()
                }
                None => return self.unsupported(e, &want),
            },
            K::Record { variant, fields } => match self.layouts.shape(e.ty) {
                Some(crate::Shape::Union { .. }) => {
                    let mut leaves: Vec<Expr> = want.iter().map(|t| zero(*t, line)).collect();
                    leaves[0] = Expr {
                        kind: K::Int(*variant as i128),
                        ty: Type::I64,
                        line,
                    };
                    for (i, f) in fields.iter().enumerate() {
                        let part = self.part(f, out);
                        let (at, _) = self.layouts.field(e.ty, i as u32, f.ty).unwrap_or((1, 0));
                        for (k, leaf) in part.into_iter().enumerate() {
                            leaves[at + k] = leaf;
                        }
                    }
                    leaves
                }
                _ => fields.iter().flat_map(|f| self.part(f, out)).collect(),
            },
            K::Tuple(items) => items.iter().flat_map(|x| self.part(x, out)).collect(),
            K::Call(f, args) => {
                let mut args = self.args(args, out);
                self.out_args(*f, &mut args, out, line);
                let Some(result) = self.results[*f as usize].clone() else {
                    return self.unsupported(e, &want);
                };
                let first = result.first().copied().unwrap_or(Type::Unit);
                let call = Expr {
                    kind: K::Call(*f, args),
                    ty: first,
                    line,
                };
                if result.is_empty() {
                    out.push(Stmt::Expr(call));
                    return Vec::new();
                }
                let mut leaves = vec![self.materialize(call, out)];
                for (k, t) in result.iter().enumerate().skip(1) {
                    leaves.push(self.materialize(take(k - 1, *t, line), out));
                }
                leaves
            }
            K::If(cond, a, b) => {
                let cond = self.scalar(cond);
                let temps: Vec<u32> = want.iter().map(|t| self.new_local(*t)).collect();
                for (t, ty) in temps.iter().zip(&want) {
                    out.push(Stmt::Let(*t, zero(*ty, line)));
                }
                let (a, b) = (self.ending_in(a, &temps), self.ending_in(b, &temps));
                out.push(Stmt::Expr(Expr {
                    kind: K::If(Box::new(cond), a, b),
                    ty: Type::Unit,
                    line,
                }));
                temps
                    .iter()
                    .zip(&want)
                    .map(|(t, ty)| local(*t, *ty, line))
                    .collect()
            }
            K::Block(b) => {
                let block = self.block(b);
                out.extend(block.stmts);
                match block.value {
                    Some(v) => self.agg(&v, out),
                    None => return self.unsupported(e, &want),
                }
            }
            K::GetField(x, i) => {
                let all = self.agg(x, out);
                let (at, n) = self.layouts.field(x.ty, *i, e.ty).unwrap_or((0, 0));
                all.get(at..at + n)
                    .map(<[Expr]>::to_vec)
                    .unwrap_or_default()
            }
            // An item of a list of records.
            K::Index(x, i) if self.item(x.ty).is_some() => {
                let list = self.agg(x, out);
                let mut pre = Vec::new();
                let i = self.scalar_in(i, &mut pre);
                out.extend(pre);
                let i = self.materialize(i, out);
                let check = self.index_check(&i, &list[0]);
                out.push(check);
                let item = self.item(x.ty).unwrap_or(Type::I64);
                let leaves = self.read_item(&list[2], &i, item);
                leaves
                    .into_iter()
                    .map(|l| self.materialize(l, out))
                    .collect()
            }
            K::Index(x, i) if self.layouts.split(x.ty) => {
                let K::Int(k) = i.kind else {
                    return self.unsupported(e, &want);
                };
                let all = self.agg(x, out);
                let (at, n) = self.layouts.field(x.ty, k as u32, e.ty).unwrap_or((0, 0));
                all.get(at..at + n)
                    .map(<[Expr]>::to_vec)
                    .unwrap_or_default()
            }
            K::SetField(x, i, v) => {
                let mut all = self.agg(x, out);
                let part = self.part(v, out);
                let (at, n) = self.layouts.field(x.ty, *i, v.ty).unwrap_or((0, 0));
                all.splice(at..(at + n).min(all.len()), part);
                all
            }
            K::Some(x) => {
                let mut leaves = vec![bool_of(true, line)];
                leaves.extend(self.part(x, out));
                leaves
            }
            K::None => {
                let mut leaves: Vec<Expr> = want.iter().map(|t| zero(*t, line)).collect();
                leaves[0] = bool_of(false, line);
                leaves
            }
            K::Unwrap(x) => {
                let all = self.agg(x, out);
                out.push(unwrap_check(&all[0], line));
                all[1..].to_vec()
            }
            // A branch that never gives a value: it runs, and its leaves
            // are never read.
            K::Panic(_) | K::Fail(_) => {
                let ended = Expr {
                    kind: e.kind.clone(),
                    ty: Type::Unit,
                    line,
                };
                let mut pre = Vec::new();
                let ended = self.scalar_in(&ended, &mut pre);
                out.extend(pre);
                out.push(Stmt::Expr(ended));
                want.iter().map(|t| zero(*t, line)).collect()
            }
            K::List(_) | K::Rt(..) => match self.list_agg(e, out) {
                Some(leaves) => leaves,
                None => match self.task_agg(e, out) {
                    Some(leaves) => leaves,
                    None => return self.unsupported(e, &want),
                },
            },
            _ => return self.unsupported(e, &want),
        };
        if leaves.len() != want.len() {
            return self.unsupported(e, &want);
        }
        leaves
    }

    /// The leaves of a part of a value: its own leaves, or itself.
    fn part(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Vec<Expr> {
        if self.layouts.split(e.ty) {
            return self.agg(e, out);
        }
        if self.is_text(e.ty) {
            return self.text_leaves(e, out);
        }
        let mut pre = Vec::new();
        let x = self.scalar_in(e, &mut pre);
        out.extend(pre);
        vec![self.materialize(x, out)]
    }

    /// `b` rewritten so its value's leaves end in `temps`.
    fn ending_in(&mut self, b: &Block, temps: &[u32]) -> Block {
        let mut block = self.block(b);
        if let Some(v) = block.value.take() {
            let leaves = self.agg(&v, &mut block.stmts);
            for (t, leaf) in temps.iter().zip(leaves) {
                block.stmts.push(Stmt::Let(*t, leaf));
            }
        }
        block
    }

    /// A use of a value kept by value that isn't built yet: a problem
    /// at its line, and leaves of nothing.
    fn unsupported(&mut self, e: &Expr, want: &[Type]) -> Vec<Expr> {
        let kind = format!("{:?}", e.kind);
        let kind = kind.split(['(', ' ']).next().unwrap_or("");
        let what = match e.kind {
            K::Local(l) | K::Move(l) if self.text_local(l) => "text",
            _ => "a record, tuple, union or optional",
        };
        let why = format!("this use of {what} (`{kind}`), not built for boards yet");
        self.problem(e.line, &why);
        want.iter().map(|t| zero(*t, e.line)).collect()
    }

    /// `x`, kept in a new local unless it is a local or a constant.
    pub(super) fn materialize(&mut self, x: Expr, out: &mut Vec<Stmt>) -> Expr {
        if pure(&x) {
            return x;
        }
        let t = self.new_local(x.ty);
        let (ty, line) = (x.ty, x.line);
        out.push(Stmt::Let(t, x));
        local(t, ty, line)
    }

    /// A call's arguments, each value kept by value given as its leaves.
    pub(super) fn args(&mut self, args: &[Expr], out: &mut Vec<Stmt>) -> Vec<Expr> {
        if !(args.iter()).any(|a| self.layouts.split(a.ty) || self.is_text(a.ty)) {
            let refs: Vec<&Expr> = args.iter().collect();
            return self.ordered(&refs, out);
        }
        args.iter().flat_map(|a| self.part(a, out)).collect()
    }

    /// `e` rewritten, with what it needs first inside it.
    pub(super) fn scalar(&mut self, e: &Expr) -> Expr {
        let mut pre = Vec::new();
        let x = self.scalar_in(e, &mut pre);
        if pre.is_empty() {
            return x;
        }
        let (ty, line) = (e.ty, e.line);
        if ty == Type::Unit {
            pre.push(Stmt::Expr(x));
            return block_of(pre, None, ty, line);
        }
        block_of(pre, Some(x), ty, line)
    }

    /// `e` rewritten, what it needs first put in `pre`.
    pub(super) fn scalar_in(&mut self, e: &Expr, pre: &mut Vec<Stmt>) -> Expr {
        let line = e.line;
        let at = |kind, ty| Expr { kind, ty, line };
        if self.layouts.split(e.ty) && !matches!(e.kind, K::Fail(_)) {
            let _ = self.agg(e, pre);
            return block_of(Vec::new(), None, Type::Unit, line);
        }
        if let Some(x) = self.text_scalar(e, pre) {
            return x;
        }
        match &e.kind {
            K::GetField(x, i) if self.layouts.split(x.ty) => {
                let all = self.agg(x, pre);
                let (at, _) = self.layouts.field(x.ty, *i, e.ty).unwrap_or((0, 0));
                all.get(at).cloned().unwrap_or_else(|| zero(e.ty, line))
            }
            K::Index(x, i) if self.item(x.ty).is_some() => {
                let list = self.agg(x, pre);
                let i = self.scalar_in(i, pre);
                let i = self.materialize(i, pre);
                let check = self.index_check(&i, &list[0]);
                pre.push(check);
                super::lists::read(&list[2], i, e.ty)
            }
            K::Rt(o @ (RtOp::ListLen | RtOp::ListIsEmpty | RtOp::ListIsFull), args)
                if self.item(args[0].ty).is_some() =>
            {
                let list = self.agg(&args[0], pre);
                let zero = super::lists::int(0, line);
                let (a, b, op) = match o {
                    RtOp::ListLen => return list[0].clone(),
                    RtOp::ListIsEmpty => (list[0].clone(), zero, BinOp::Eq),
                    _ => (list[0].clone(), list[1].clone(), BinOp::Ge),
                };
                at(K::Binary(op, Box::new(a), Box::new(b)), Type::Bool)
            }
            K::Index(x, i) if self.layouts.split(x.ty) => {
                let k = match i.kind {
                    K::Int(k) => k as u32,
                    _ => u32::MAX,
                };
                let all = self.agg(x, pre);
                match self.layouts.field(x.ty, k, e.ty) {
                    Some((at, _)) => all[at].clone(),
                    None => self.unsupported(e, &[e.ty]).remove(0),
                }
            }
            K::HasVariant(x, v) if self.layouts.split(x.ty) => {
                let tag = self.agg(x, pre).remove(0);
                let v = at(K::Int(*v as i128), Type::I64);
                at(K::Binary(BinOp::Eq, Box::new(tag), Box::new(v)), Type::Bool)
            }
            K::IsSome(x) => match &x.kind {
                K::Local(l) | K::Move(l) if self.errors.contains(l) => {
                    let present = self.split[l][0];
                    local(present, Type::Bool, line)
                }
                _ if self.layouts.split(x.ty) => self.agg(x, pre).remove(0),
                _ => at(K::IsSome(Box::new(self.scalar_in(x, pre))), e.ty),
            },
            K::Unwrap(x) if self.layouts.split(x.ty) => {
                let all = self.agg(x, pre);
                pre.push(unwrap_check(&all[0], line));
                all[1].clone()
            }
            K::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b)
                if self.layouts.split(a.ty) && !self.is_list(a.ty) =>
            {
                let pairs = self.layouts.pairs(a.ty);
                let (a, b) = (self.agg(a, pre), self.agg(b, pre));
                let mut same = bool_of(true, line);
                for k in 0..a.len().min(b.len()) {
                    let eq = match pairs.contains(&k) {
                        true => self.text_eq(&a[k..k + 2], &b[k..k + 2]),
                        false if k > 0 && pairs.contains(&(k - 1)) => continue,
                        false => {
                            let (x, y) = (Box::new(a[k].clone()), Box::new(b[k].clone()));
                            at(K::Binary(BinOp::Eq, x, y), Type::Bool)
                        }
                    };
                    same = at(K::And(Box::new(same), Box::new(eq)), Type::Bool);
                }
                match op {
                    BinOp::Ne => at(K::Unary(UnOp::Not, Box::new(same)), Type::Bool),
                    _ => same,
                }
            }
            K::Fail(x) if self.layouts.split(x.ty) => {
                let leaves = self.agg(x, pre);
                let from = self.own.saturating_sub(1);
                if from + leaves.len() > super::SLOTS {
                    self.problem(
                        line,
                        "an error of more numbers than a board can give back yet",
                    );
                }
                for (k, leaf) in leaves.into_iter().enumerate() {
                    pre.push(Stmt::Expr(super::stash(from + k, leaf)));
                }
                let one = at(K::Int(1), Type::I64);
                at(K::Fail(Box::new(one)), e.ty)
            }
            K::Assign(l, v) if self.text_local(*l) => {
                self.give_text(*l, v, pre);
                block_of(Vec::new(), None, Type::Unit, line)
            }
            // `s.is_full()` on a `String<max: n>` (spec 2.1).
            K::Rt(RtOp::StrIsFull, args) if self.is_text(args[0].ty) => {
                let len = self.text_leaves(&args[0], pre).remove(0);
                at(
                    K::Binary(BinOp::Ge, Box::new(len), Box::new(args[1].clone())),
                    Type::Bool,
                )
            }
            K::Assign(l, v) if self.was.get(l).is_some_and(|t| self.is_list(*t)) => {
                self.give_list(*l, v, pre);
                block_of(Vec::new(), None, Type::Unit, line)
            }
            K::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b) if self.item(a.ty).is_some() => {
                self.list_eq(a, b, *op == BinOp::Ne, pre)
            }
            K::Binary(BinOp::Eq | BinOp::Ne, a, _) if self.is_list(a.ty) => {
                self.unsupported(e, &[Type::Bool]).remove(0)
            }
            K::Assign(l, v) if self.split.contains_key(l) => {
                let leaves = self.agg(v, pre);
                let locals = self.split[l].clone();
                for (l, leaf) in locals.into_iter().zip(leaves) {
                    pre.push(Stmt::Let(l, leaf));
                }
                self.keep_held(*l, pre);
                block_of(Vec::new(), None, Type::Unit, line)
            }
            K::Call(f, args) => {
                let mut args = self.args(args, pre);
                self.out_args(*f, &mut args, pre, line);
                at(K::Call(*f, args), e.ty)
            }
            K::Local(l) | K::Move(l) if self.split.contains_key(l) => {
                self.unsupported(e, &[Type::I64]).remove(0)
            }
            K::Rt(o, _) if super::tasks::is_task_op(*o) => self.task_scalar(e, pre),
            _ => self.rebuild(e, pre),
        }
    }
}

/// Whether `x` is a local or a constant: reading it again changes nothing.
pub(super) fn pure(x: &Expr) -> bool {
    matches!(
        x.kind,
        K::Local(_) | K::Int(_) | K::Float(_) | K::Bool(_) | K::Char(_)
    )
}

fn bool_of(b: bool, line: u32) -> Expr {
    Expr {
        kind: K::Bool(b),
        ty: Type::Bool,
        line,
    }
}

fn unwrap_check(present: &Expr, line: u32) -> Stmt {
    Stmt::Check {
        cond: present.clone(),
        message: "`.unwrap()` on `none`".into(),
        line,
    }
}

pub(super) fn block_of(stmts: Vec<Stmt>, value: Option<Expr>, ty: Type, line: u32) -> Expr {
    Expr {
        kind: K::Block(Block {
            stmts,
            value: value.map(Box::new),
        }),
        ty,
        line,
    }
}
