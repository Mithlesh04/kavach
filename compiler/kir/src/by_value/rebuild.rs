// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Any other expression, rebuilt with its parts rewritten (`exprs.rs`).
//! Parts run in their order: a part before one that needs something done
//! first is kept in a local, so it still runs first. The right side of
//! `and` and `or`, and blocks, keep what they need inside them, so it runs
//! only when they do.

use super::Rewriter;
use super::exprs::pure;
use crate::{Expr, ExprKind as K, Stmt};

impl Rewriter<'_, '_> {
    pub(super) fn rebuild(&mut self, e: &Expr, pre: &mut Vec<Stmt>) -> Expr {
        let b = |x: Expr| Box::new(x);
        let kind = match &e.kind {
            K::Assign(l, x) => K::Assign(*l, b(self.scalar_in(x, pre))),
            K::Unary(op, x) => K::Unary(*op, b(self.scalar_in(x, pre))),
            K::Convert(x, c) => K::Convert(b(self.scalar_in(x, pre)), *c),
            K::Some(x) => K::Some(b(self.scalar_in(x, pre))),
            K::IsSome(x) => K::IsSome(b(self.scalar_in(x, pre))),
            K::Unwrap(x) => K::Unwrap(b(self.scalar_in(x, pre))),
            K::GetField(x, i) => K::GetField(b(self.scalar_in(x, pre)), *i),
            K::HasVariant(x, v) => K::HasVariant(b(self.scalar_in(x, pre)), *v),
            K::Parse(x) => K::Parse(b(self.scalar_in(x, pre))),
            K::Fail(x) => K::Fail(b(self.scalar_in(x, pre))),
            K::Binary(op, x, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::Binary(*op, b(x), b(y))
            }
            K::Fast(op, x, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::Fast(*op, b(x), b(y))
            }
            K::Index(x, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::Index(b(x), b(y))
            }
            K::InRange(x, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::InRange(b(x), b(y))
            }
            K::Context(x, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::Context(b(x), b(y))
            }
            K::SetField(x, i, y) => {
                let [x, y] = self.pair(x, y, pre);
                K::SetField(b(x), *i, b(y))
            }
            K::And(x, y) => K::And(b(self.scalar_in(x, pre)), b(self.scalar(y))),
            K::Or(x, y) => K::Or(b(self.scalar_in(x, pre)), b(self.scalar(y))),
            K::Format(xs) => K::Format(self.all(xs, pre)),
            K::List(xs) => K::List(self.all(xs, pre)),
            K::Tuple(xs) => K::Tuple(self.all(xs, pre)),
            K::Rt(op, xs) => K::Rt(*op, self.all(xs, pre)),
            K::Record { variant, fields } => K::Record {
                variant: *variant,
                fields: self.all(fields, pre),
            },
            K::Closure {
                func,
                env,
                captures,
            } => K::Closure {
                func: *func,
                env: *env,
                captures: self.all(captures, pre),
            },
            K::CallValue(callee, args) => {
                let mut parts: Vec<&Expr> = vec![callee];
                parts.extend(args);
                let mut done = self.ordered(&parts, pre);
                let callee = done.remove(0);
                K::CallValue(b(callee), done)
            }
            K::Map(pairs) => {
                let parts: Vec<&Expr> = pairs.iter().flat_map(|(k, v)| [k, v]).collect();
                let done = self.ordered(&parts, pre);
                K::Map(
                    done.chunks(2)
                        .map(|kv| (kv[0].clone(), kv[1].clone()))
                        .collect(),
                )
            }
            K::If(c, x, y) => K::If(b(self.scalar_in(c, pre)), self.block(x), self.block(y)),
            K::Block(x) => K::Block(self.block(x)),
            K::Fallback(x, y) => K::Fallback(self.block(x), self.block(y)),
            _ => e.kind.clone(),
        };
        Expr {
            kind,
            ty: e.ty,
            line: e.line,
        }
    }

    fn pair(&mut self, x: &Expr, y: &Expr, pre: &mut Vec<Stmt>) -> [Expr; 2] {
        let mut done = self.ordered(&[x, y], pre);
        let y = done.pop().expect("two parts");
        [done.pop().expect("two parts"), y]
    }

    fn all(&mut self, xs: &[Expr], pre: &mut Vec<Stmt>) -> Vec<Expr> {
        let refs: Vec<&Expr> = xs.iter().collect();
        self.ordered(&refs, pre)
    }

    /// `xs` rewritten in their order: one that a later part's work would
    /// run before is kept in a local first.
    pub(super) fn ordered(&mut self, xs: &[&Expr], pre: &mut Vec<Stmt>) -> Vec<Expr> {
        let mut parts = Vec::new();
        for x in xs {
            let mut own = Vec::new();
            let v = self.scalar_in(x, &mut own);
            parts.push((own, v));
        }
        let last = parts.iter().rposition(|(own, _)| !own.is_empty());
        let mut out = Vec::new();
        for (i, (own, v)) in parts.into_iter().enumerate() {
            pre.extend(own);
            match last {
                Some(j) if i < j && !pure(&v) => out.push(self.materialize(v, pre)),
                _ => out.push(v),
            }
        }
        out
    }
}
