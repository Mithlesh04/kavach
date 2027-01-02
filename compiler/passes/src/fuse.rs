// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Fusing list pipelines. `let doubled = items.map(f)`, then
//! `let big = doubled.filter(g)`, then `big.sum(h)` builds two lists that
//! nobody keeps. Each method is a loop (`lower_lambda.rs`); when the list
//! one loop builds is used only by the loop in the next statement, the
//! two become one loop: each item the first makes goes straight through
//! the second, and the list in between is never built.
//!
//! The fused loop does the same operations in another order, so a check
//! that fails (an overflow, an index out of range) could fail at another
//! place than in the program as written. So it is the fast block of a
//! `Fallback`: when a check in it fails, the steps run again one at a
//! time, still with no lists (`slow.rs`), and fail where the steps in
//! turn would (spec 6.1). Only code without effects is fused:
//! arithmetic, comparisons, reading lists and text, and the loops' own
//! locals. A producer may be a loop over a list or over a range, and a
//! consumer may stop early (`any`, `find`) when nothing before it can
//! fail.

use kavach_kir::ir::*;
use kavach_kir::walk::{any_expr, any_in_block, exprs_mut, locals_mut};
use parts::*;
use std::collections::HashSet;

/// Whether it fused any loops.
/// `on_cores` has the lines whose loops are spread over cores (`par.rs`),
/// which reads the steps of an exact sum as they were written.
pub fn fuse_loops(f: &mut Function, shapes: &[Shape], on_cores: &HashSet<u32>) -> bool {
    let log = std::env::var_os("KAVACH_FUSE_SKELETON").is_some() && f.name == "main";
    if log {
        eprintln!("skeleton of {} before:", f.name);
        hoist::skeleton(&f.body, 1);
    }
    let mut reads = vec![0usize; f.locals.len()];
    any_in_block(&f.body, &mut |e| {
        if let ExprKind::Local(l) | ExprKind::Move(l) = e.kind {
            reads[l as usize] += 1;
        }
        false
    });
    let mut cx = Cx {
        locals: std::mem::take(&mut f.locals),
        reads,
        shapes,
        name: &f.name,
        on_cores,
        fused: false,
    };
    cx.block(&mut f.body);
    let fused = cx.fused;
    f.locals = cx.locals;
    if log {
        eprintln!("skeleton of {} after:", f.name);
        hoist::skeleton(&f.body, 1);
    }
    fused
}

struct Cx<'a> {
    locals: Vec<Type>,
    /// How many times each local is read in the function.
    reads: Vec<usize>,
    shapes: &'a [Shape],
    name: &'a str,
    on_cores: &'a HashSet<u32>,
    /// Some loops were fused.
    fused: bool,
}

/// A loop that builds list `acc`: `{ <head>; var acc = []; <each> } acc`,
/// where `each` is `for var in src` and `head` is `let src = list`, or
/// `each` is `for var in a..b` and `head` the `let`s of its ends.
struct Producer<'b> {
    head: &'b [Stmt],
    acc: Local,
    each: &'b Stmt,
    body: &'b Block,
}

impl Cx<'_> {
    fn block(&mut self, b: &mut Block) {
        // A chain written as one expression nests each stage's block
        // inside the next's first `let`. Hoisting the inner block into
        // its own statement turns the chain into the statement pairs
        // the pairwise fusion below matches.
        let mut i = 0;
        while i < b.stmts.len() {
            if let Some(hoisted) = self.hoist(&mut b.stmts[i]) {
                // The hoisted stages may hold more.
                b.stmts.splice(i..i, hoisted);
                continue;
            }
            i += 1;
        }
        for s in &mut b.stmts {
            match s {
                Stmt::While { body, .. }
                | Stmt::ForRange { body, .. }
                | Stmt::ForEach { body, .. } => self.block(body),
                // A loop written as an expression (a chain stage holding
                // a nested chain in its body).
                Stmt::Let(_, e) | Stmt::Expr(e) => {
                    if let ExprKind::Block(inner) = &mut e.kind {
                        self.block(inner);
                    }
                }
                _ => {}
            }
        }
        let mut i = 0;
        while i + 1 < b.stmts.len() {
            match self.fuse(&b.stmts[i], &b.stmts[i + 1]) {
                // The fused statement may fuse with the next one too.
                Some(fused) => {
                    b.stmts[i + 1] = fused;
                    b.stmts.remove(i);
                }
                None => i += 1,
            }
        }
    }

    /// `next` with `stmt`'s list fused into it, when `stmt` is
    /// `let a = <producer>` and `next` starts with a loop over `a`.
    fn fuse(&mut self, stmt: &Stmt, next: &Stmt) -> Option<Stmt> {
        let Stmt::Let(a, made) = stmt else {
            return None;
        };
        if self.reads[*a as usize] != 1 {
            return None;
        }
        // An earlier fusing's slow block checks the steps before `made`'s.
        let (made, checks) = match &made.kind {
            ExprKind::Fallback(fast, slow) => (fast, &slow.stmts[..]),
            ExprKind::Block(b) => (b, &[][..]),
            _ => return None,
        };
        let p = producer(made)?;
        let mut next = next.clone();
        let consumer = first_evaluated(&mut next)?;
        let fast = self.fast(&p, *a, consumer)?;
        let slow = self.slow(&p, checks, &fast, consumer);
        if std::env::var_os("KAVACH_FUSE_LOG").is_some() {
            eprintln!("fuse: {} line {}", self.name, consumer.line);
        }
        consumer.kind = ExprKind::Fallback(fast, slow);
        self.fused = true;
        Some(next)
    }

    /// The fast block: `consumer`'s loop over `a` run inside `p`'s loop,
    /// for each item `p` would push. Its locals are new ones.
    fn fast(&mut self, p: &Producer, a: Local, consumer: &Expr) -> Option<Block> {
        let ExprKind::Block(c) = &consumer.kind else {
            return None;
        };
        let [
            Stmt::Let(src2, from),
            lets @ ..,
            Stmt::ForEach {
                var: var2,
                index: index2,
                list,
                body: body2,
            },
        ] = &c.stmts[..]
        else {
            return None;
        };
        if !matches!(from.kind, ExprKind::Local(x) | ExprKind::Move(x) if x == a)
            || list != src2
            || !lets
                .iter()
                .all(|s| matches!(s, Stmt::Let(_, e) if starts(e)))
            || (sums_exactly(lets) && any_expr(consumer, &mut |e| self.on_cores.contains(&e.line)))
            || mentions(body2, &[*src2])
            || c.value
                .as_ref()
                .is_some_and(|v| mentions_expr(v, &[*src2, *index2, *var2]))
        {
            return None;
        }
        // The items the consumer has read, when its body asks (`enumerate`).
        let count = mentions(body2, &[*index2]).then(|| {
            self.locals.push(Type::I64);
            self.reads.push(0);
            (self.locals.len() - 1) as Local
        });
        // Each push of an item becomes the consumer's loop body for it.
        let mut body = p.body.clone();
        exprs_mut(&mut body, &mut |e| {
            if let ExprKind::Assign(l, value) = &e.kind
                && let (true, ExprKind::Rt(RtOp::ListPush, args)) = (*l == p.acc, &value.kind)
            {
                let (item, line) = (&args[1], e.line);
                let mut stmts = Vec::new();
                if let Some(count) = count {
                    stmts.push(Stmt::Let(*index2, read(count, Type::I64, line)));
                }
                // A pair passed on as it is needs no name of its own, so
                // it can be taken apart (`tuple_lets.rs`).
                match item.kind {
                    ExprKind::Local(x) | ExprKind::Move(x)
                        if self.is_tuple(item.ty)
                            && !assigned(body2, *var2)
                            && !assigned(p.body, x) =>
                    {
                        let mut same = body2.clone();
                        locals_mut(&mut same, &mut |l| {
                            if *l == *var2 {
                                *l = x;
                            }
                        });
                        stmts.extend(same.stmts);
                    }
                    _ => {
                        stmts.push(Stmt::Let(*var2, item.clone()));
                        stmts.extend(body2.stmts.iter().cloned());
                    }
                }
                if let Some(count) = count {
                    stmts.push(next(count, line));
                }
                e.kind = ExprKind::Block(Block { stmts, value: None });
            }
        });
        let mut stmts = p.head.to_vec();
        stmts.extend(lets.iter().cloned());
        if let Some(count) = count {
            stmts.push(Stmt::Let(count, int(0, consumer.line)));
        }
        stmts.push(slow::with_body(p.each, body));
        let fast = Block {
            stmts,
            value: c.value.clone(),
        };
        // A consumer that stops early may skip a failure of the steps
        // before it, unless they can't fail (spec 6.1). Its own locals
        // must not be read after it, as the fast block's are new ones.
        let stops = slow::has_break(body2);
        if mentions(&fast, &[p.acc])
            || body2.value.is_some()
            || !self.pure(&fast)
            || (stops && self.can_panic(p.body))
            || lets
                .iter()
                .any(|s| matches!(s, Stmt::Let(l, _) if self.read_outside(*l, c)))
        {
            return None;
        }
        Some(self.renamed(fast))
    }

    fn is_tuple(&self, t: Type) -> bool {
        matches!(t, Type::Ref(id) if matches!(self.shapes.get(id as usize), Some(Shape::Tuple(_))))
    }

    /// Whether local `l` is read outside block `c`.
    fn read_outside(&self, l: Local, c: &Block) -> bool {
        let mut inside = 0;
        any_in_block(c, &mut |e| {
            inside +=
                usize::from(matches!(e.kind, ExprKind::Local(x) | ExprKind::Move(x) if x == l));
            false
        });
        self.reads[l as usize] > inside
    }

    /// Whether `b` has no effects but setting its own locals and failing
    /// a check: no calls, printing, early exits or runtime calls that may
    /// fail inside the runtime.
    fn pure(&self, b: &Block) -> bool {
        let mut own = Vec::new();
        defined(b, &mut own);
        let shape = |t: Type| match t {
            Type::Ref(id) => self.shapes.get(id as usize),
            _ => None,
        };
        let is_list = |t| matches!(shape(t), Some(Shape::List(_)));
        let is_text = |t| matches!(shape(t), Some(Shape::Str));
        plain_stmts(b)
            && slow::breaks_leave(b)
            && !any_in_block(b, &mut |e| match &e.kind {
                ExprKind::Int(_)
                | ExprKind::Float(_)
                | ExprKind::Bool(_)
                | ExprKind::Char(_)
                | ExprKind::Str(_)
                | ExprKind::Local(_)
                | ExprKind::Move(_)
                | ExprKind::Fast(..)
                | ExprKind::And(..)
                | ExprKind::Or(..)
                | ExprKind::Panic(_)
                | ExprKind::Format(_)
                | ExprKind::Tuple(_)
                | ExprKind::Record { .. }
                | ExprKind::GetField(..)
                | ExprKind::List(_)
                | ExprKind::None
                | ExprKind::Some(_)
                | ExprKind::IsSome(_) => false,
                ExprKind::If(_, then, otherwise) => !plain_stmts(then) || !plain_stmts(otherwise),
                ExprKind::Block(x) => !plain_stmts(x),
                ExprKind::Assign(l, _) => !own.contains(l),
                ExprKind::Unary(_, x) => x.ty.is_ref(),
                ExprKind::Binary(_, x, _) => x.ty.is_ref() && !is_text(x.ty),
                ExprKind::Convert(x, _) => !(e.ty.is_float() && x.ty.is_int()),
                ExprKind::Index(base, _) => !is_list(base.ty) && !self.is_tuple(base.ty),
                // An exact sum the block keeps to itself.
                ExprKind::Rt(RtOp::ExactAddList | RtOp::ExactEnd, args) => {
                    !matches!(args[0].kind, ExprKind::Local(l) | ExprKind::Move(l) if own.contains(&l))
                }
                ExprKind::Rt(op, _) => !matches!(
                    op,
                    RtOp::StrLen
                        | RtOp::StrIsEmpty
                        | RtOp::ListLen
                        | RtOp::ListIsEmpty
                        | RtOp::ListPush
                        | RtOp::ListTruncate
                        | RtOp::ExactNew
                ),
                _ => true,
            })
    }
}

/// `b` as a producer (see [`Producer`]): its only use of `acc` is one
/// `acc = acc.push(item)`.
fn producer(b: &Block) -> Option<Producer<'_>> {
    let [head @ .., Stmt::Let(acc, start), each] = &b.stmts[..] else {
        return None;
    };
    let body = match each {
        Stmt::ForEach {
            list: over, body, ..
        } => {
            let [Stmt::Let(src, list)] = head else {
                return None;
            };
            if !matches!(list.kind, ExprKind::Local(_) | ExprKind::Move(_))
                || over != src
                || mentions(body, &[*src])
            {
                return None;
            }
            body
        }
        Stmt::ForRange { body, .. } if head.iter().all(|s| matches!(s, Stmt::Let(..))) => body,
        _ => return None,
    };
    let value = b.value.as_deref()?;
    let is =
        |e: &Expr, l: Local| matches!(e.kind, ExprKind::Local(x) | ExprKind::Move(x) if x == l);
    if !matches!(&start.kind, ExprKind::List(items) if items.is_empty()) || !is(value, *acc) {
        return None;
    }
    let (mut pushes, mut uses) = (0, 0);
    any_in_block(body, &mut |e| {
        match &e.kind {
            ExprKind::Assign(l, v) if *l == *acc => {
                pushes += 1;
                if matches!(&v.kind, ExprKind::Rt(RtOp::ListPush, args) if is(&args[0], *acc)) {
                    uses += 1;
                }
            }
            ExprKind::Local(l) | ExprKind::Move(l) if *l == *acc => uses += 1,
            _ => {}
        }
        false
    });
    // One push, and `acc` read only as the list pushed onto.
    (pushes == 1 && uses == 2).then_some(Producer {
        head,
        acc: *acc,
        each,
        body,
    })
}

/// The expression `s` evaluates first, when it is all of a `let`, an
/// expression statement, or the first value printed.
fn first_evaluated(s: &mut Stmt) -> Option<&mut Expr> {
    match s {
        Stmt::Let(_, e) | Stmt::Expr(e) => Some(e),
        Stmt::Print(parts) => parts.iter_mut().find_map(|p| match p {
            PrintPart::Value(e) => Some(e),
            PrintPart::Text(_) => None,
        }),
        _ => None,
    }
}

/// Whether `b`'s statements, at any depth, are only `let`, expressions,
/// loops and `break` (no printing, `return`, `continue` or checks).
fn plain_stmts(b: &Block) -> bool {
    b.stmts.iter().all(|s| match s {
        Stmt::Let(..) | Stmt::Expr(_) | Stmt::Break => true,
        Stmt::While { body, .. } | Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => {
            plain_stmts(body)
        }
        _ => false,
    })
}

/// The locals `b` sets up: `let`s and loop variables, at any depth.
/// `any_in_block` reaches every block inside, so each block's own
/// statements are read once (reading a branch's whole depth again for
/// each `if` would take time doubling with each arm of a `match`).
fn defined(b: &Block, out: &mut Vec<Local>) {
    fn in_stmts(b: &Block, out: &mut Vec<Local>) {
        for s in &b.stmts {
            match s {
                Stmt::Let(l, _) => out.push(*l),
                Stmt::LetResult { value, error, .. } => out.extend([*value, *error]),
                Stmt::ForRange { var, body, .. } => {
                    out.push(*var);
                    in_stmts(body, out);
                }
                Stmt::ForEach {
                    var,
                    index,
                    list,
                    body,
                } => {
                    out.extend([*var, *index, *list]);
                    in_stmts(body, out);
                }
                Stmt::While { body, .. } => in_stmts(body, out),
                _ => {}
            }
        }
    }
    in_stmts(b, out);
    any_in_block(b, &mut |e| {
        match &e.kind {
            ExprKind::If(_, x, y) | ExprKind::Fallback(x, y) => {
                in_stmts(x, out);
                in_stmts(y, out);
            }
            ExprKind::Block(x) => in_stmts(x, out),
            _ => {}
        }
        false
    });
    out.sort_unstable();
    out.dedup();
}

mod hoist;
mod parts;
mod slow;
#[cfg(test)]
mod tests;
