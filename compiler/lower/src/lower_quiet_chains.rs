// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chains whose steps are all quiet and can't fail or panic (spec 6.1)
//! as one loop with no list between the steps: `for x in xs.map(f)`, a
//! slice of a chain, `min`, `max`, `contains` and `index_of` over whole
//! numbers, and `first` and `is_empty`. The steps run as a stream's do (`lower_stream_loop.rs`),
//! with a list or a range in place of the reader.

use crate::lower::{Lowered, Lowerer};
use crate::lower_streams::Steps;
use kavach_ast as ast;
use kavach_checker::{QUIET_READS, STREAM_SLICE, quiet_chain, written_slice};
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The steps of such a chain and what they read. A step on the GPU
    /// runs over its whole list. With `all`, one step may panic
    /// (`kavach_checker::quiet_chain`).
    fn quiet_chain(&self, e: &'a ast::Expr, all: bool) -> Option<(Steps<'a>, &'a ast::Expr)> {
        let on_gpu = |s: &ast::Expr| (self.c.gpu_maps).contains(&(s.span.start, s.span.end));
        quiet_chain(e, &self.c.chain_steps, all)
            .filter(|(steps, _)| !steps.iter().any(|s| on_gpu(s.0)))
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
        let Some((steps, root)) = self.quiet_chain(iter, false) else {
            return Ok(false);
        };
        // `for (i, x) in xs.enumerate()` walks the list with its index.
        if let ([(_, "enumerate", _)], ast::PatternKind::Tuple(_)) = (&steps[..], &pattern.kind) {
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
        let Some((mut steps, root)) = self.quiet_chain(base, false) else {
            return Ok(None);
        };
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
        let Some((steps, root)) = self.quiet_chain(base, matches!(name, "min" | "max")) else {
            return Ok(None);
        };
        let item = self.stream_item(&steps, root)?;
        if matches!(name, "first" | "is_empty") {
            return self.quiet_first(&steps, root, item, name, ty, line);
        }
        if !item.is_int() {
            return Ok(None);
        }
        let read = match args {
            [] => self.stream_whole(&steps, root, item, name, None, ty, line)?,
            [v, ..] => self.stream_find(&steps, root, item, name, &v.value, ty, line)?,
        };
        Ok(Some(read))
    }

    /// `first()` or `is_empty()` of such a chain: a loop its first item
    /// ends.
    fn quiet_first(
        &mut self,
        steps: &Steps<'a>,
        root: &'a ast::Expr,
        item: Type,
        name: &str,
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
        round.stmts.push(Stmt::Break);
        let mut stmts = vec![Stmt::Let(acc, self.at(start, ty, line))];
        stmts.extend(self.quiet_loop(steps, root, var, round, line)?);
        let value = Some(Box::new(self.local_expr(acc, line)));
        Ok(Some(self.at(K::Block(Block { stmts, value }), ty, line)))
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
