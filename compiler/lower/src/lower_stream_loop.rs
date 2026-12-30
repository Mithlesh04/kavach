// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The loop that reads a stream in native code (spec 2.22): each item is
//! taken from the reader and run through every step (`map`, `filter`,
//! `enumerate`, `flat_map`) before the next. A stream opened by a call
//! that can fail, under the statement's `try` or `catch`, sends a failed
//! open or read there (`Failed`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_stream_slice::Slice;
use crate::lower_streams::Steps;
use kavach_ast as ast;
use kavach_checker::STREAM_SLICE;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type, UnOp};
use kavach_kir::walk::{self, Part};

/// Where a failed read of a stream opened by a call that can fail goes.
#[derive(Clone, Copy)]
pub(crate) enum Failed<'a> {
    /// Into this error local, and the loop ends: the `try` or `catch`
    /// around the call that reads the stream takes it (`pending_error`).
    Into(Local),
    /// To the `try` or `catch` of this `for` loop's header (14.3). A
    /// step's error goes to the local, if a step can fail, and the header
    /// takes it after the loop.
    Header(&'a ast::Expr, Option<Local>),
}

impl<'a> Lowerer<'a> {
    /// A loop that takes each item of stream `root`, runs it through
    /// `steps`, and then `body`, which reads it in `var`. When `root` can
    /// fail, a failed open or read goes where `failed` says.
    pub(crate) fn stream_loop(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        var: Local,
        body: Block,
        line: u32,
        failed: Option<Failed<'a>>,
    ) -> Lowered<Vec<Stmt>> {
        if !self.is_stream(root) {
            return self.quiet_loop(steps, root, var, body, line);
        }
        // Where a step's error goes: the loop ends then.
        let into = match failed {
            Some(Failed::Into(e)) => Some(e),
            Some(Failed::Header(_, e)) => e,
            None => None,
        };
        let opened = match failed {
            Some(f) if self.can_fail(root) => Some((self.outcome(root)?, f)),
            _ => None,
        };
        let mut stmts = Vec::new();
        let r = match &opened {
            Some((o, _)) => o.value,
            None => {
                let reader = self.expr(root)?;
                let r = self.new_local(reader.ty);
                stmts.push(Stmt::Let(r, reader));
                r
            }
        };
        let Some(Shape::Reader(item)) = self.shapes.shape(self.locals[r as usize]).cloned() else {
            return Err(self.unsupported("this stream", root.span));
        };
        let Rounds {
            mut setup,
            item: n,
            ended: mut round,
            round: inner,
        } = self.stream_rounds(steps, var, body, item, into, line)?;
        let opt = self.shapes_intern(Shape::Optional(item));
        let o = self.new_local(opt);
        let reader = self.local_expr(r, line);
        round.extend(match &opened {
            Some((outcome, f)) => {
                let error = self.new_local(outcome.err);
                let next = self.at(K::Rt(RtOp::ReaderTryNext, vec![reader]), opt, line);
                let on_error = self.read_failed(*f, error, outcome.plain, true, line)?;
                let failed = self.failed(error, line);
                vec![
                    Stmt::LetResult {
                        value: o,
                        error,
                        call: next,
                    },
                    Stmt::Expr(self.at(
                        K::If(Box::new(failed), on_error, Block::default()),
                        Type::Unit,
                        line,
                    )),
                ]
            }
            None => vec![Stmt::Let(
                o,
                self.at(K::Rt(RtOp::ReaderNext, vec![reader]), opt, line),
            )],
        });
        let present = self.at(
            K::IsSome(Box::new(self.local_expr(o, line))),
            Type::Bool,
            line,
        );
        let ended = self.at(K::Unary(UnOp::Not, Box::new(present)), Type::Bool, line);
        let leave = Block {
            stmts: vec![Stmt::Break],
            value: None,
        };
        let taken = K::Unwrap(Box::new(self.local_expr(o, line)));
        round.push(Stmt::Expr(self.at(
            K::If(Box::new(ended), leave, Block::default()),
            Type::Unit,
            line,
        )));
        round.push(Stmt::Let(n, self.at(taken, item, line)));
        round.extend(inner.stmts);
        let body = Block {
            stmts: round,
            value: None,
        };
        let cond = self.at(K::Bool(true), Type::Bool, line);
        setup.push(Stmt::While { cond, body });
        let Some((outcome, f)) = opened else {
            stmts.extend(setup);
            return Ok(stmts);
        };
        // The open failed: no loop.
        let on_error = self.read_failed(f, outcome.error, outcome.plain, false, line)?;
        let failed = self.failed(outcome.error, line);
        let read = Block {
            stmts: setup,
            value: None,
        };
        Ok(vec![
            outcome.stmt,
            Stmt::Expr(self.at(K::If(Box::new(failed), on_error, read), Type::Unit, line)),
        ])
    }

    /// What a failed open (`in_loop` false) or read of a stream does with
    /// the error in local `error`; `plain` is its own type when it
    /// travels boxed.
    fn read_failed(
        &mut self,
        failed: Failed<'a>,
        error: Local,
        plain: Option<Type>,
        in_loop: bool,
        line: u32,
    ) -> Lowered<Block> {
        match failed {
            Failed::Into(keep) => {
                let mut b = self.assign(keep, self.local_expr(error, line));
                if in_loop {
                    b.stmts.push(Stmt::Break);
                }
                Ok(b)
            }
            Failed::Header(iter, _) if in_loop => self.header_failed(iter, error, plain, line),
            // A failed open is before the loop, as the header's `try` or
            // `catch` is worked out: `catch` runs its handler, which leaves.
            Failed::Header(iter, _) => match &iter.kind {
                ast::ExprKind::Catch {
                    binding, handler, ..
                } if crate::lower_body::leaves(handler) => {
                    let mut b = Block::default();
                    if let Some(name) = binding {
                        self.name_error(name, error, plain, &mut b.stmts, line);
                    }
                    self.expr_stmt(handler, &mut b.stmts)?;
                    Ok(b)
                }
                ast::ExprKind::Catch { handler, .. } => {
                    Err(self.unsupported("a `catch` here that gives a stream", handler.span))
                }
                _ => self.header_failed(iter, error, plain, line),
            },
        }
    }

    /// Step function `f` given item `x` in each round: the round's
    /// statements before its value, and the value. An `f` that can fail
    /// keeps its error in `into` and leaves the loop.
    fn step_round(
        &mut self,
        f: &'a ast::Expr,
        x: ir::Expr,
        into: Option<Local>,
        line: u32,
        setup: &mut Vec<Stmt>,
    ) -> Lowered<(Vec<Stmt>, ir::Expr)> {
        let fn_ty = self.ty_of(f)?;
        let Some(own) = self.fn_error(fn_ty) else {
            let v = self.each_round(f, vec![x], line, setup)?;
            return Ok((Vec::new(), v));
        };
        let held = self.held_error(own);
        let fits = into.is_some_and(|e| self.locals[e as usize] == held);
        if !fits {
            return Err(self.unsupported("a stream's step that can fail here", f.span));
        }
        let mut rounds = None;
        if self.passes.on("lambdas") {
            rounds = self.inlined_failing(f, vec![x.clone()], into, line)?;
        }
        if rounds.is_none() {
            rounds = self.failing_rounds(f, vec![x], into, line)?;
        }
        let Some((before, round, value)) = rounds else {
            return Err(self.unsupported("this stream's step", f.span));
        };
        setup.extend(before);
        Ok((round, value))
    }

    /// Item `n` of a stream run through `steps` (the last written first)
    /// and then `body`, which reads it in `var`. `flat_map` loops over the list
    /// its function gives; a `break` in what follows leaves the stream's
    /// loop too.
    pub(crate) fn stream_rounds(
        &mut self,
        steps: &Steps<'a>,
        var: Local,
        body: Block,
        item: Type,
        into: Option<Local>,
        line: u32,
    ) -> Lowered<Rounds> {
        enum Layer {
            Set(Vec<Stmt>),
            Keep(ir::Expr),
            Each(Local, Local, Local),
            Slice(Slice),
        }
        let mut slices = Vec::new();
        let n = self.new_local(item);
        let (mut cur, mut setup, mut layers) = (n, Vec::new(), Vec::new());
        let mut copies = Copies {
            outside: n,
            error: into,
            body: &body,
            made: Vec::new(),
        };
        for (call, name, g) in steps.iter().rev() {
            let x = self.local_expr(cur, line);
            let out = match self.ty_of(call).map(|t| self.shapes.shape(t).cloned())? {
                Some(Shape::Reader(t) | Shape::List(t)) => t,
                _ => return Err(self.unsupported("this stream", call.span)),
            };
            match (*name, g) {
                ("filter", Some(g)) => {
                    let (round, keep) = self.step_round(g, x, into, line, &mut setup)?;
                    let (round, keep) = copies.read_in(round, keep, &mut self.locals);
                    layers.push(Layer::Set(round));
                    layers.push(Layer::Keep(keep));
                    continue;
                }
                (STREAM_SLICE, Some(part)) => {
                    let s = self.slice_start(part, line, &mut setup)?;
                    slices.push(s);
                    layers.push(Layer::Slice(s));
                }
                ("map", Some(g)) => {
                    let (round, v) = self.step_round(g, x, into, line, &mut setup)?;
                    let (mut round, v) = copies.read_in(round, v, &mut self.locals);
                    let l = self.new_local(out);
                    round.push(Stmt::Let(l, self.coerce(v, out)?));
                    layers.push(Layer::Set(round));
                    cur = l;
                }
                ("enumerate", None) => {
                    let count = self.new_local(Type::I64);
                    setup.push(Stmt::Let(count, self.at(K::Int(0), Type::I64, line)));
                    let pair = K::Tuple(vec![self.local_expr(count, line), x]);
                    let l = self.new_local(out);
                    let one = Box::new(self.at(K::Int(1), Type::I64, line));
                    let next = K::Binary(BinOp::Add, Box::new(self.local_expr(count, line)), one);
                    let mut set = vec![Stmt::Let(l, self.at(pair, out, line))];
                    set.extend(self.assign(count, self.at(next, Type::I64, line)).stmts);
                    layers.push(Layer::Set(set));
                    cur = l;
                }
                ("flat_map", Some(g)) => {
                    let list_ty = self.list_type(out);
                    let (round, v) = self.step_round(g, x, into, line, &mut setup)?;
                    let (mut round, v) = copies.read_in(round, v, &mut self.locals);
                    let list = self.new_local(list_ty);
                    round.push(Stmt::Let(list, self.coerce(v, list_ty)?));
                    layers.push(Layer::Set(round));
                    let (each, index) = (self.new_local(out), self.new_local(Type::I64));
                    layers.push(Layer::Each(each, index, list));
                    cur = each;
                }
                _ => return Err(self.unsupported(format!("`{name}` on a stream"), call.span)),
            }
        }
        setup.extend((copies.made.iter()).map(|&(l, c)| Stmt::Let(c, self.local_expr(l, line))));
        let mut stmts = vec![Stmt::Let(var, self.local_expr(cur, line))];
        stmts.extend(body.stmts);
        let mut inner = Block { stmts, value: None };
        let mut done = None;
        for layer in layers.into_iter().rev() {
            inner = match layer {
                Layer::Set(set) => Block {
                    stmts: set.into_iter().chain(inner.stmts).collect(),
                    value: None,
                },
                Layer::Keep(keep) => {
                    let kept = K::If(Box::new(keep), inner, Block::default());
                    Block {
                        stmts: vec![Stmt::Expr(self.at(kept, Type::Unit, line))],
                        value: None,
                    }
                }
                Layer::Slice(s) => self.slice_round(s, inner, line),
                Layer::Each(var, index, list) => {
                    let d = *done.get_or_insert_with(|| self.new_local(Type::Bool));
                    breaks_set(&mut inner, d, line);
                    let stop = Block {
                        stmts: vec![Stmt::Break],
                        value: None,
                    };
                    let ended = self.local_expr(d, line);
                    let ended = self.at(
                        K::If(Box::new(ended), stop, Block::default()),
                        Type::Unit,
                        line,
                    );
                    Block {
                        stmts: vec![
                            Stmt::ForEach {
                                var,
                                index,
                                list,
                                body: inner,
                            },
                            Stmt::Expr(ended),
                        ],
                        value: None,
                    }
                }
            };
        }
        if let Some(d) = done {
            setup.push(Stmt::Let(d, self.at(K::Bool(false), Type::Bool, line)));
        }
        let ended = slices.into_iter().map(|s| self.slice_ended(s, line));
        let ended = ended.collect();
        Ok(Rounds {
            setup,
            item: n,
            ended,
            round: inner,
        })
    }
}

/// A stream's loop, but for reading the item.
pub(crate) struct Rounds {
    /// The statements before the loop.
    pub(crate) setup: Vec<Stmt>,
    /// The item read.
    pub(crate) item: Local,
    /// The start of each round, before the next item is read: a slice
    /// that has its last item ends the loop.
    pub(crate) ended: Vec<Stmt>,
    /// What is done with the item.
    pub(crate) round: Block,
}

/// A lambda keeps the value each outside variable had when it was made
/// (spec 3.3): one the loop's body changes is copied before the loop, and
/// the steps read the copy.
struct Copies<'b> {
    /// The locals before this one are from outside the loop.
    outside: Local,
    /// Where the steps' errors go: written, never copied.
    error: Option<Local>,
    body: &'b Block,
    /// Each variable copied, and its copy.
    made: Vec<(Local, Local)>,
}

impl Copies<'_> {
    /// Lambda body `e`, after the statements `before` it, reading the
    /// copies.
    fn read_in(
        &mut self,
        before: Vec<Stmt>,
        e: ir::Expr,
        locals: &mut Vec<Type>,
    ) -> (Vec<Stmt>, ir::Expr) {
        let mut b = Block {
            stmts: before,
            value: Some(Box::new(e)),
        };
        walk::locals_mut(&mut b, &mut |l| {
            if *l >= self.outside || self.error == Some(*l) || !walk::sets_local(self.body, *l) {
                return;
            }
            let copy = (self.made.iter()).find_map(|&(from, c)| (from == *l).then_some(c));
            *l = copy.unwrap_or_else(|| {
                let c = locals.len() as Local;
                locals.push(locals[*l as usize]);
                self.made.push((*l, c));
                c
            });
        });
        (b.stmts, *b.value.expect("the value put in"))
    }
}

/// Each `break` of block `b` that leaves the loop `b` is in (not one of
/// `b`'s own loops) also sets local `done`, so the loop around that one
/// ends too.
fn breaks_set(b: &mut Block, done: Local, line: u32) {
    for s in &mut b.stmts {
        match s {
            Stmt::Break => {
                let set = ir::Expr {
                    kind: K::Assign(done, Box::new(bool_at(true, line))),
                    ty: Type::Unit,
                    line,
                };
                let both = Block {
                    stmts: vec![Stmt::Expr(set), Stmt::Break],
                    value: None,
                };
                *s = Stmt::Expr(ir::Expr {
                    kind: K::Block(both),
                    ty: Type::Unit,
                    line,
                });
            }
            // A loop's own `break`s leave it; one in its condition or
            // bounds leaves the loop `b` is in.
            Stmt::While { cond, .. } => part_breaks_set(Part::Expr(cond), done, line),
            Stmt::ForRange { start, end, .. } => {
                part_breaks_set(Part::Expr(start), done, line);
                part_breaks_set(Part::Expr(end), done, line);
            }
            Stmt::ForEach { .. } => {}
            _ => walk::stmt_parts(s, &mut |p| part_breaks_set(p, done, line)),
        }
    }
    if let Some(v) = &mut b.value {
        part_breaks_set(Part::Expr(v), done, line);
    }
}

fn part_breaks_set(p: Part<'_>, done: Local, line: u32) {
    match p {
        Part::Block(b) => breaks_set(b, done, line),
        Part::Expr(e) => walk::parts(e, &mut |p| part_breaks_set(p, done, line)),
    }
}

fn bool_at(b: bool, line: u32) -> ir::Expr {
    ir::Expr {
        kind: K::Bool(b),
        ty: Type::Bool,
        line,
    }
}
