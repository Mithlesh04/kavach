// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text's methods on a board (`text.rs`, spec 10.19), on text kept by
//! value, read in place by the board's runtime (`runtime/bare/src/
//! text.rs`): `len`, `is_empty`, `==` and `!=`, `starts_with`,
//! `ends_with` and `contains`, `s[a:b]`, which is a part of the same
//! bytes, and `for c in s.chars()`, a loop over the bytes.

use super::lists::{cmp, int, rt};
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Local, RtOp, Stmt, Type, UnOp};

fn fast(o: FastOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Fast(o, Box::new(a), Box::new(b)),
        ty: Type::I64,
        line,
    }
}

impl Rewriter<'_, '_> {
    /// A method of text, or `==` on text, rewritten; `None` for anything
    /// else.
    pub(super) fn text_scalar(&mut self, e: &Expr, pre: &mut Vec<Stmt>) -> Option<Expr> {
        let line = e.line;
        match &e.kind {
            K::Binary(op @ (BinOp::Eq | BinOp::Ne), a, b) if self.is_text(a.ty) => {
                let (a, b) = (self.text_leaves(a, pre), self.text_leaves(b, pre));
                let same = self.text_eq(&a, &b);
                Some(match op {
                    BinOp::Ne => not(same),
                    _ => same,
                })
            }
            K::Rt(RtOp::StrLen, args) if self.is_text(args[0].ty) => {
                let t = self.text_leaves(&args[0], pre);
                Some(rt(
                    RtOp::BoardTextChars,
                    vec![t[1].clone(), t[0].clone()],
                    Type::I64,
                    line,
                ))
            }
            K::Rt(RtOp::StrIsEmpty, args) if self.is_text(args[0].ty) => {
                let t = self.text_leaves(&args[0], pre);
                Some(cmp(BinOp::Eq, t[0].clone(), int(0, line)))
            }
            K::Rt(o @ (RtOp::StrStartsWith | RtOp::StrEndsWith | RtOp::StrContains), args)
                if self.is_text(args[0].ty) =>
            {
                let kind = match o {
                    RtOp::StrStartsWith => 0,
                    RtOp::StrEndsWith => 1,
                    _ => 2,
                };
                let t = self.text_leaves(&args[0], pre);
                let part = match &args[1].kind {
                    // A `Char`: its code, with -1 for its length.
                    K::Format(items) if items.len() == 1 && items[0].ty == Type::Char => {
                        let c = self.scalar_in(&items[0], pre);
                        vec![int(-1, line), self.materialize(c, pre)]
                    }
                    _ => self.text_leaves(&args[1], pre),
                };
                let args = vec![
                    int(kind, line),
                    t[1].clone(),
                    t[0].clone(),
                    part[1].clone(),
                    part[0].clone(),
                ];
                Some(rt(RtOp::BoardTextHas, args, Type::Bool, line))
            }
            _ => None,
        }
    }

    /// Whether texts `a` and `b`, as their leaves, are equal.
    pub(super) fn text_eq(&mut self, a: &[Expr], b: &[Expr]) -> Expr {
        let args = vec![a[1].clone(), a[0].clone(), b[1].clone(), b[0].clone()];
        rt(RtOp::BoardTextEq, args, Type::Bool, a[0].line)
    }

    /// `s[a:b]`: the bytes of characters `a` to `b` of `s`, clamped to it,
    /// read where they are.
    pub(super) fn slice(&mut self, args: &[Expr], out: &mut Vec<Stmt>) -> Vec<Expr> {
        let line = args[0].line;
        let t = self.text_leaves(&args[0], out);
        let mut at = Vec::new();
        for end in &args[1..3] {
            let mut pre = Vec::new();
            let k = self.scalar_in(end, &mut pre);
            out.extend(pre);
            let k = self.materialize(k, out);
            let offset = rt(
                RtOp::BoardTextOffset,
                vec![t[1].clone(), t[0].clone(), k],
                Type::I64,
                line,
            );
            at.push(self.materialize(offset, out));
        }
        let len = self.new_local(Type::I64);
        out.push(Stmt::Let(len, int(0, line)));
        let longer = cmp(BinOp::Gt, at[1].clone(), at[0].clone());
        let set = Stmt::Let(len, fast(FastOp::Sub, at[1].clone(), at[0].clone()));
        out.push(super::lists::if_then(longer, vec![set]));
        let start = self.materialize(fast(FastOp::Add, t[1].clone(), at[0].clone()), out);
        vec![local(len, Type::I64, line), start]
    }

    /// The list variables a `for c in s.chars()` loops over and nothing
    /// else reads: each is given the text's leaves (`chars_loop`).
    pub(super) fn chars_lists(&mut self, f: &crate::Function) {
        let mut given = Vec::new();
        super::lists::collect(&f.body, &mut given);
        for (l, e) in &given {
            if !matches!(e.kind, K::Rt(RtOp::StrChars, _))
                || given.iter().filter(|(m, _)| m == l).count() > 1
            {
                continue;
            }
            let read = crate::walk::any_in_block(
                &f.body,
                &mut |x| matches!(x.kind, K::Local(m) | K::Move(m) if m == *l),
            );
            if !read && self.split.contains_key(l) {
                self.chars.insert(*l);
            }
        }
    }

    /// `l = s.chars()` for a list `chars_lists` found: the text's length
    /// and address, in the list's first and last leaves.
    pub(super) fn give_chars(&mut self, l: Local, e: &Expr, out: &mut Vec<Stmt>) {
        let K::Rt(_, args) = &e.kind else { return };
        let t = self.text_leaves(&args[0], out);
        let leaves = self.split[&l].clone();
        out.push(Stmt::Let(leaves[0], t[0].clone()));
        out.push(Stmt::Let(leaves[2], t[1].clone()));
    }

    /// `for var in s.chars()`, `index` counting from 0: a loop over the
    /// text's bytes, a character at a time.
    pub(super) fn chars_loop(
        &mut self,
        var: Local,
        index: Local,
        list: Local,
        body: &Block,
        out: &mut Vec<Stmt>,
    ) {
        let line = self.line;
        let leaves = self.split[&list].clone();
        let (len, at) = (
            local(leaves[0], Type::I64, line),
            local(leaves[2], Type::I64, line),
        );
        let p = self.new_local(Type::I64);
        out.push(Stmt::Let(p, int(0, line)));
        out.push(Stmt::Let(index, int(-1, line)));
        let here = local(p, Type::I64, line);
        let read = |o| {
            rt(
                o,
                vec![at.clone(), len.clone(), here.clone()],
                Type::I64,
                line,
            )
        };
        let mut stmts = vec![
            Stmt::Let(
                index,
                fast(FastOp::Add, local(index, Type::I64, line), int(1, line)),
            ),
            Stmt::Let(
                var,
                rt(
                    RtOp::BoardCharAt,
                    vec![at.clone(), len.clone(), here.clone()],
                    Type::Char,
                    line,
                ),
            ),
            Stmt::Let(
                p,
                fast(FastOp::Add, here.clone(), read(RtOp::BoardCharWidth)),
            ),
        ];
        stmts.extend(self.block(body).stmts);
        out.push(Stmt::While {
            cond: cmp(BinOp::Lt, here.clone(), len.clone()),
            body: Block { stmts, value: None },
        });
    }
}

fn not(x: Expr) -> Expr {
    let line = x.line;
    Expr {
        kind: K::Unary(UnOp::Not, Box::new(x)),
        ty: Type::Bool,
        line,
    }
}
