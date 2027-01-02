// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chains whose steps are all quiet and can't fail or panic (spec 6.1)
//! as one loop with no list between the steps: `for x in xs.map(f)`, a
//! slice of a chain, `min` and `max` over numbers, `contains` and
//! `index_of` over numbers, `Bool`, `Char` and text, and `first`,
//! `is_empty` and `len`. The steps run as a stream's do (`lower_stream_loop.rs`),
//! with a list or a range in place of the reader.

use crate::lower::{Lowered, Lowerer};
use crate::lower_streams::Steps;
use kavach_ast as ast;
use kavach_checker::{QUIET_READS, STREAM_SLICE, quiet_chain, quiet_read_chain, written_slice};
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The steps of such a chain and what they read. A step on the GPU
    /// runs over its whole list. No step may panic.
    fn quiet_chain(&self, e: &'a ast::Expr) -> Option<(Steps<'a>, &'a ast::Expr)> {
        quiet_chain(e, &self.c.chain_steps, false).filter(|(steps, _)| !self.on_gpu(steps))
    }

    fn on_gpu(&self, steps: &Steps<'a>) -> bool {
        let on_gpu = |s: &ast::Expr| (self.c.gpu_maps).contains(&(s.span.start, s.span.end));
        steps.iter().any(|s| on_gpu(s.0))
    }

    /// Whether a step makes values that may be or hold `Drop` ones: in the
    /// list they'd be in, they live to its end, not to their round's.
    fn makes_drops(&mut self, steps: &Steps<'a>) -> Lowered<bool> {
        for (call, name, _) in steps {
            if matches!(*name, "map" | "flat_map") {
                let list = self.ty_of(call)?;
                if self.kept_may_hold_drop(list) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The same for a chain read by a method or a slice, whose list may be
    /// made there without a name too: it lives to the statement's end, not
    /// to the loop's (`kept_receiver`).
    fn reads_made_drops(&mut self, steps: &Steps<'a>, root: &'a ast::Expr) -> Lowered<bool> {
        use ast::ExprKind::{Field, Index, Name, SelfValue};
        let named = matches!(root.kind, Name(_) | SelfValue | Field { .. } | Index { .. });
        let list = self.ty_of(root)?;
        Ok((!named && self.kept_may_hold_drop(list)) || self.makes_drops(steps)?)
    }

    /// A `for` loop. With `whole`, one spread over cores or threads, what
    /// it goes over is a list built first.
    pub(crate) fn for_items(
        &mut self,
        whole: bool,
        pattern: &'a ast::Pattern,
        iter: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        if !whole && self.quiet_for(pattern, iter, body, out)? {
            return Ok(());
        }
        self.for_loop(pattern, iter, body, out)
    }

    /// `for pattern in xs.steps…`; whether it was such a loop.
    fn quiet_for(
        &mut self,
        pattern: &'a ast::Pattern,
        iter: &'a ast::Expr,
        body: &'a ast::Block,
        out: &mut Vec<Stmt>,
    ) -> Lowered<bool> {
        let Some((steps, root)) = self.quiet_chain(iter) else {
            return Ok(false);
        };
        // `for (i, x) in xs.enumerate()` walks the list with its index.
        if let ([(_, "enumerate", _)], ast::PatternKind::Tuple(_)) = (&steps[..], &pattern.kind) {
            return Ok(false);
        }
        if self.makes_drops(&steps)? {
            return Ok(false);
        }
        let item = self.stream_item(&steps, root)?;
        let (var, b) = self.each_item(pattern, item, body)?;
        let line = self.line(iter.span);
        out.extend(self.quiet_loop(&steps, root, var, b, line)?);
        Ok(true)
    }

    /// `base[index]`, a slice at the end of such a chain, as its list.
    pub(crate) fn quiet_slice(
        &mut self,
        base: &'a ast::Expr,
        index: &'a ast::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        if !written_slice(index) {
            return Ok(None);
        }
        let Some((mut steps, root)) = self.quiet_chain(base) else {
            return Ok(None);
        };
        if self.reads_made_drops(&steps, root)? {
            return Ok(None);
        }
        // A slice gives items of the type it is given.
        steps.insert(0, (base, STREAM_SLICE, Some(index)));
        let item = self.stream_item(&steps, root)?;
        let (acc, var) = (self.new_local(ty), self.new_local(item));
        let pushed = self.push_to(acc, self.local_expr(var, line));
        let mut stmts = vec![Stmt::Let(acc, self.at(K::List(Vec::new()), ty, line))];
        stmts.extend(self.quiet_loop(&steps, root, var, pushed, line)?);
        let value = Some(Box::new(self.local_expr(acc, line)));
        Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)))
    }

    /// `base.name(args)`, a method of `QUIET_READS` on such a chain.
    pub(crate) fn quiet_read(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        if !QUIET_READS.contains(&name) {
            return Ok(None);
        }
        let Some((steps, root, goes_on)) =
            quiet_read_chain(base, name, args, &self.c.chain_steps).filter(|c| !self.on_gpu(&c.0))
        else {
            return Ok(None);
        };
        if self.reads_made_drops(&steps, root)? {
            return Ok(None);
        }
        let item = self.stream_item(&steps, root)?;
        match name {
            "len" => return self.quiet_len(&steps, root, item, ty, line).map(Some),
            "first" | "is_empty" => {
                return self.quiet_first(&steps, root, item, name, goes_on, ty, line);
            }
            _ => {}
        }
        let plain = match name {
            "min" | "max" => item.is_int() || item.is_float(),
            _ => self.compares_plainly(item),
        };
        if !plain {
            return Ok(None);
        }
        let read = match args {
            [] => self.stream_whole(&steps, root, item, name, None, ty, line)?,
            [v, ..] => self.stream_find(&steps, root, item, name, &v.value, goes_on, ty, line)?,
        };
        Ok(Some(read))
    }

    /// Whether `==` on two items of type `t` is one compare, which also
    /// finds what the list's `contains` finds: a `NaN` equals nothing.
    pub(crate) fn compares_plainly(&self, t: Type) -> bool {
        t.is_int()
            || t.is_float()
            || matches!(t, Type::Bool | Type::Char)
            || self.shapes.shape(t) == Some(&Shape::Str)
    }

    /// `min` or `max` of a stream's or a chain's numbers: the best so far
    /// and whether there is one, each in a variable of its own.
    pub(crate) fn stream_best(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        name: &str,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let var = self.new_local(item);
        let (any, kept) = (self.new_local(Type::Bool), self.new_local(item));
        let (x, best) = (self.local_expr(var, line), self.local_expr(kept, line));
        let yes = self.at(K::Bool(true), Type::Bool, line);
        let value = |e| Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        };
        let better = self.sorts_better(name, x.clone(), best.clone(), line);
        let held = Box::new(self.local_expr(any, line));
        let takes = K::If(held.clone(), value(better), value(yes.clone()));
        let takes = self.at(takes, Type::Bool, line);
        let mut take = self.assign(kept, x);
        take.stmts.extend(self.assign(any, yes).stmts);
        let round = K::If(Box::new(takes), take, Block::default());
        let round = Block {
            stmts: vec![Stmt::Expr(self.at(round, Type::Unit, line))],
            value: None,
        };
        let zero = match item.is_float() {
            true => K::Float(0.0),
            false => K::Int(0),
        };
        let mut stmts = vec![
            Stmt::Let(any, self.at(K::Bool(false), Type::Bool, line)),
            Stmt::Let(kept, self.at(zero, item, line)),
        ];
        let failed = self.read_error(steps, root, None, line)?;
        let into = failed.as_ref().map(|f| f.0);
        stmts.extend(failed.as_ref().and_then(|f| f.1.clone()));
        stmts.extend(self.stream_loop(steps, root, var, round, line, into)?);
        self.reads_fail(&failed);
        let some = self.at(K::Some(Box::new(best)), ty, line);
        let none = self.at(K::None, ty, line);
        let found = self.at(K::If(held, value(some), value(none)), ty, line);
        let value = Some(Box::new(found));
        Ok(self.at(K::Block(Block { stmts, value }), ty, line))
    }

    /// Whether `x` takes the place of `kept`, the best number so far, for
    /// `min` or `max`. A tie keeps the first, and `NaN` sorts after every
    /// number (spec 14.2).
    pub(crate) fn sorts_better(
        &self,
        name: &str,
        x: ir::Expr,
        kept: ir::Expr,
        line: u32,
    ) -> ir::Expr {
        let test = |op, a: &ir::Expr, b: &ir::Expr| {
            let e = K::Binary(op, Box::new(a.clone()), Box::new(b.clone()));
            self.at(e, Type::Bool, line)
        };
        let min = name == "min";
        let past = test(if min { BinOp::Lt } else { BinOp::Gt }, &x, &kept);
        if !x.ty.is_float() {
            return past;
        }
        let (nan, number) = if min { (&kept, &x) } else { (&x, &kept) };
        let by_nan = K::And(
            Box::new(test(BinOp::Ne, nan, nan)),
            Box::new(test(BinOp::Eq, number, number)),
        );
        let by_nan = self.at(by_nan, Type::Bool, line);
        self.at(K::Or(Box::new(past), Box::new(by_nan)), Type::Bool, line)
    }

    /// `len()` of such a chain: how many items come out of it.
    fn quiet_len(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let (n, var) = (self.new_local(ty), self.new_local(item));
        let int = |n| Box::new(self.at(K::Int(n), ty, line));
        let (zero, one) = (int(0), int(1));
        let next = K::Binary(BinOp::Add, Box::new(self.local_expr(n, line)), one);
        let round = self.assign(n, self.at(next, ty, line));
        let mut stmts = vec![Stmt::Let(n, *zero)];
        stmts.extend(self.quiet_loop(steps, root, var, round, line)?);
        let value = Some(Box::new(self.local_expr(n, line)));
        Ok(self.at(K::Block(Block { stmts, value }), ty, line))
    }

    /// `first()` or `is_empty()` of such a chain: a loop its first item
    /// ends, unless it `goes_on`.
    #[allow(clippy::too_many_arguments)]
    fn quiet_first(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        name: &str,
        goes_on: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        let (acc, var) = (self.new_local(ty), self.new_local(item));
        let (start, found) = match name {
            "is_empty" => (K::Bool(true), K::Bool(false)),
            // The first of optional items is one of them, not `T??`.
            _ if self.shapes.shape(ty) != Some(&Shape::Optional(item)) => {
                return Ok(None);
            }
            _ => (K::None, K::Some(Box::new(self.local_expr(var, line)))),
        };
        let mut round = self.assign(acc, self.at(found, ty, line));
        if !goes_on {
            round.stmts.push(Stmt::Break);
        } else if name == "first" {
            round = self.unless_found(acc, round, line);
        }
        let mut stmts = vec![Stmt::Let(acc, self.at(start, ty, line))];
        stmts.extend(self.quiet_loop(steps, root, var, round, line)?);
        let value = Some(Box::new(self.local_expr(acc, line)));
        Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)))
    }

    /// `body`, run while the optional in `acc` is still `none`.
    pub(crate) fn unless_found(&self, acc: Local, body: Block, line: u32) -> Block {
        let held = K::IsSome(Box::new(self.local_expr(acc, line)));
        let held = self.at(held, Type::Bool, line);
        let first = K::If(Box::new(held), Block::default(), body);
        Block {
            stmts: vec![Stmt::Expr(self.at(first, Type::Unit, line))],
            value: None,
        }
    }

    /// A loop that takes each item of list or range `root`, runs it
    /// through `steps`, and then `body`, which reads it in `var`.
    pub(crate) fn quiet_loop(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        var: Local,
        body: Block,
        line: u32,
    ) -> Lowered<Vec<Stmt>> {
        let Some(Shape::List(item)) = self.ty_of(root).map(|t| self.shapes.shape(t).cloned())?
        else {
            return Err(self.unsupported("this chain", root.span));
        };
        let mut stmts = Vec::new();
        let range = match self.is_range(root) && !item.is_ref() {
            true => Some(self.range_ends(root, &mut stmts, line)?),
            false => None,
        };
        let list = match range {
            Some(_) => None,
            None => {
                let mut xs = self.expr(root)?;
                if let Some(of) = self.range_item(xs.ty) {
                    let ty = self.list_type(of);
                    xs = self.range_as_list(xs, ty, self.wide_bytes(root))?;
                }
                let l = self.new_local(xs.ty);
                stmts.push(Stmt::Let(l, xs));
                Some(l)
            }
        };
        let rounds = self.stream_rounds(steps, var, body, item, None, line)?;
        stmts.extend(rounds.setup);
        let mut round = rounds.ended;
        round.extend(rounds.round.stmts);
        let body = Block {
            stmts: round,
            value: None,
        };
        stmts.push(match (range, list) {
            (Some(ends), _) => self.count_through(ends, rounds.item, body),
            (None, Some(list)) => Stmt::ForEach {
                var: rounds.item,
                index: self.new_local(Type::I64),
                list,
                body,
            },
            (None, None) => unreachable!("a chain reads a range or a list"),
        });
        Ok(stmts)
    }
}
