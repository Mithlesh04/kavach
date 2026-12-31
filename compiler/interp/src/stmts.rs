// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Blocks, statements and assignment to places; pattern matching is in
//! `patterns.rs`.

use crate::interp::Interp;
use crate::list_items::LoopBody;
use crate::value::{Eval, Flow, Value};
use kavach_ast::*;
use std::rc::Rc;

impl<'a> Interp<'a> {
    pub(crate) fn block(&mut self, b: &'a Block) -> Eval<'a> {
        self.block_lets.push(Vec::new());
        let result = self.statements(b);
        self.end_block(b, result)
    }

    /// Ends block `b`, which gave `result`.
    #[inline(never)]
    pub(crate) fn end_block(&mut self, b: &'a Block, result: Eval<'a>) -> Eval<'a> {
        // The block's variables end here, the last made first (spec 6.1).
        let mut made = self.block_lets.pop().unwrap_or_default();
        for def in made.iter().rev() {
            if let Some(v) = self.frame().vars.remove(def) {
                v.let_go();
            }
        }
        // Kept for a later block's variables.
        if made.capacity() > 0 && self.spare_lets.len() < 64 {
            made.clear();
            self.spare_lets.push(made);
        }
        self.drops_at_end(result, b.span)
    }

    // `statements` and `stmt` are on every nested call's way, so they
    // are written without `?`, and the rarer statements are functions of
    // their own: that keeps each call's frames small (spec 3.8).
    // Without `?`: in a debug build, each `?` adds temporaries to the
    // frame every nested call adds (spec 3.8).
    #[allow(clippy::question_mark)]
    fn statements(&mut self, b: &'a Block) -> Eval<'a> {
        let mut last = Value::Unit;
        for (i, s) in b.stmts.iter().enumerate() {
            // Temporaries of the statement before (or of a condition)
            // drop before this one runs.
            if let Err(stop) = self.run_drops(s.span) {
                return Err(stop);
            }
            let v = match self.stmt(s) {
                Ok(v) => v,
                Err(stop) => return Err(stop),
            };
            if i + 1 == b.stmts.len() && matches!(s.kind, StmtKind::Expr(_)) {
                last = v;
            }
            if let Err(stop) = self.run_drops(s.span) {
                return Err(stop);
            }
        }
        Ok(last)
    }

    pub(crate) fn stmt(&mut self, s: &'a Stmt) -> Eval<'a> {
        match &s.kind {
            StmtKind::Expr(e) => self.eval(e),
            StmtKind::Let { pattern, value, .. } => match self.eval(value) {
                Ok(v) => self.bind_let(pattern, v),
                Err(stop) => Err(stop),
            },
            StmtKind::Assign { target, op, value } => self
                .assign_stmt(target, *op, value, s.span)
                .map(|()| Value::Unit),
            StmtKind::For {
                label,
                place,
                pattern,
                iter,
                body,
            } => {
                let body = LoopBody::Run(body);
                self.for_loop(label, place.as_ref(), pattern, iter, body, s.span)
            }
            StmtKind::While { label, cond, body } => self.while_loop(label, cond, body, s.span),
            StmtKind::Assert(e) => self.assert_stmt(e),
        }
    }

    /// `let pattern = v`: its bindings, which end with the block.
    #[inline(never)]
    pub(crate) fn bind_let(&mut self, pattern: &'a Pattern, v: Value<'a>) -> Eval<'a> {
        if let Some(bindings) = self.matches(pattern, &v)? {
            for (def, v) in bindings {
                self.frame().vars.insert(def, v);
                if let Some(made) = self.block_lets.last_mut() {
                    made.push(def);
                }
            }
        }
        Ok(Value::Unit)
    }

    #[inline(never)]
    fn while_loop(
        &mut self,
        label: &'a Option<Ident>,
        cond: &'a Expr,
        body: &'a Block,
        span: Span,
    ) -> Eval<'a> {
        while self.eval(cond)? == Value::Bool(true) {
            self.step(span)?;
            match self.block(body) {
                Ok(_) => {}
                Err(Flow::Continue(l)) if aimed_at(&l, label) => {}
                Err(Flow::Break(l)) if aimed_at(&l, label) => break,
                Err(other) => return Err(other),
            }
        }
        Ok(Value::Unit)
    }

    /// A `for` loop. `on cores` and `on threads` (spec 4.9) give the
    /// one-core result, so the interpreter runs the rounds in order. A
    /// list literal's `for` (spec 2.2) adds an item each round.
    #[inline(never)]
    pub(crate) fn for_loop(
        &mut self,
        label: &'a Option<Ident>,
        place: Option<&'a LoopPlace>,
        pattern: &'a Pattern,
        iter: &'a Expr,
        mut body: LoopBody<'a, '_>,
        span: Span,
    ) -> Eval<'a> {
        // `cores(n)`, `threads(n)`: worked out first, at least 1.
        let mut count = 0;
        if let Some(p) = place
            && let Some(n) = &p.count
            && let Value::Int(k, _) = self.eval(n)?
        {
            if k < 1 {
                let what = if p.threads { "thread" } else { "core" };
                return Err(self.panic(
                    format!("a loop runs on at least one {what}, but the count is {k} (spec 4.9)"),
                    n.span,
                ));
            }
            count = usize::try_from(k).unwrap_or(usize::MAX);
        }
        // A range is walked lazily: `0..n` never builds a list.
        // The rounds of `time.every_ms(ms)` (spec 14.4) each start
        // `ms` after the one before started, or at once if that
        // time has passed; other tasks run meanwhile.
        let mut ticker = None;
        let mut receiver = None;
        let mut reader = None;
        let mut stream = None;
        // A range wider than 64 bits (spec 2.1) is counted one at a time.
        let mut wide = None;
        let looped = match &iter.kind {
            ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), l, r) => {
                match (self.eval(l)?, self.eval(r)?) {
                    (Value::Wide(a, p), Value::Wide(b, _)) => {
                        let inclusive = *op == BinaryOp::RangeInclusive;
                        wide = Some(crate::wide::counted(&a, &b, inclusive, p));
                        Value::Unit
                    }
                    (a, b) => self.range(*op, a, b, iter.span)?,
                }
            }
            // A chain nothing can tell the order of, item by item (6.1).
            _ => match place
                .is_none()
                .then(|| self.quiet_stream(iter, false))
                .flatten()
            {
                Some(s) => Value::Stream(s?),
                None => self.eval(iter)?,
            },
        };
        // `for i in 0..infinity` (spec 4.4): past the largest `Int` it
        // overflows, as `i + 1` would.
        let endless = matches!(&looped, Value::Range(r) if r.1 == crate::ops::ENDLESS);
        // `on threads`: each round a task (`on_threads.rs`).
        if place.is_some_and(|p| p.threads)
            && crate::on_threads::as_tasks(pattern, iter)
            && (matches!(looped, Value::List(_))
                || matches!(looped, Value::Range(..)) && matches!(iter.kind, ExprKind::Binary(..)))
        {
            let items = match &looped {
                Value::List(items) => items.iter().cloned().collect(),
                Value::Range(r) => (r.0..r.1).map(|n| Value::Int(n, r.2)).collect(),
                _ => Vec::new(),
            };
            if let Some(done) = self.on_threads(count, pattern, items, body.block(), span)? {
                return Ok(done);
            }
        }
        let items: Box<dyn Iterator<Item = Value<'a>>> = match looped {
            Value::Unit if wide.is_some() => Box::new(wide.take().into_iter().flatten()),
            // Values taken until the channel is closed and empty
            // (spec 9.4).
            Value::Channel(c, Some(_)) => {
                receiver = Some(c);
                Box::new(std::iter::repeat(Value::Unit))
            }
            // A file read as the loop goes (spec 14.3).
            Value::Reader(r) => {
                reader = Some(r);
                Box::new(std::iter::repeat(Value::Unit))
            }
            // Item by item, through every step (spec 2.22).
            Value::Stream(s) => {
                stream = Some(s);
                Box::new(std::iter::repeat(Value::Unit))
            }
            // The list made in the loop's head is a temporary: it holds
            // its items to the end of the `for` statement (spec 6.1).
            Value::List(items) => Box::new((0..items.len()).map(move |i| items[i].clone())),
            Value::Range(r) => {
                let (a, b, k) = *r;
                Box::new((a..b).map(move |n| Value::Int(n, k)))
            }
            Value::Ticker(ms) => {
                let period = std::time::Duration::from_millis(ms);
                ticker = Some((period, std::time::Instant::now() + period));
                Box::new((0..).map(|n| Value::Int(n, kavach_checker::Prim::Int)))
            }
            Value::Set(s) => Box::new(
                s.entries()
                    .map(|(k, _)| k.clone())
                    .collect::<Vec<_>>()
                    .into_iter(),
            ),
            Value::Map(m) => Box::new(
                m.entries()
                    .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()]))
                    .collect::<Vec<_>>()
                    .into_iter(),
            ),
            other => {
                return Err(self.panic(format!("can't loop over {}", other.display()), iter.span));
            }
        };
        for item in items {
            let item = match &receiver {
                // Only the channel's end stops it: a sent `none` is a
                // value (decision 0097).
                Some(c) => match self.channel_next(c, None, span)? {
                    Some(v) => v,
                    None => break,
                },
                None => item,
            };
            let item = match &stream {
                Some(s) => match self.header_pull(s, iter, span)? {
                    Some(v) => v,
                    None => break,
                },
                None => item,
            };
            let item = match &reader {
                Some(r) => match self.reader_next(r, Some(iter), span)? {
                    Some(v) => v,
                    None => break,
                },
                None => item,
            };
            // A round's wait is a `sleep` until its start, so in a
            // durable handler it carries on across a restart.
            if let Some((period, next)) = &mut ticker {
                // A generated test's clock, or a frozen one, moves on by
                // exactly one period (spec 11.5, 14.4): the real time a
                // round took must not shorten the next one's wait.
                if !self.fake_wait(period.as_millis() as i128) {
                    self.journaled_sleep(None, *next, span)?;
                    *next = std::time::Instant::now() + *period;
                }
            }
            if endless && matches!(item, Value::Int(n, _) if n > i128::from(i64::MAX)) {
                let message = format!("integer overflow: {} + 1 doesn't fit in Int", i64::MAX);
                return Err(self.panic(message, iter.span));
            }
            self.step(span)?;
            // `for x in xs`, the common pattern, binds with no lists made.
            let (one, bound) = match &pattern.kind {
                PatternKind::Binding(id) => {
                    let def = self.decl.get(&id.span.start).copied();
                    if let Some(def) = def {
                        self.frame().vars.insert(def, item.clone());
                    }
                    (def, Vec::new())
                }
                _ => (None, self.bind_all(pattern, &item)?.unwrap_or_default()),
            };
            let ran = match &mut body {
                LoopBody::Run(b) => self.block(b),
                LoopBody::Code(_, code) => code(self),
                LoopBody::Items(b, out) => self.block_items(b, out).map(|()| Value::Unit),
            };
            // The round's names end with its block (spec 6.1).
            self.unbind(&bound);
            if let Some(def) = one {
                self.frame().vars.remove(&def);
            }
            match ran {
                Ok(_) => {}
                Err(Flow::Continue(l)) if aimed_at(&l, label) => {}
                Err(Flow::Break(l)) if aimed_at(&l, label) => break,
                Err(other) => return Err(other),
            }
            self.run_drops(span)?;
        }
        Ok(Value::Unit)
    }

    /// Stores each part of tuple `value` into its place of `target`, left
    /// to right, a tuple of places too (spec 1.14).
    pub(crate) fn assign_parts(
        &mut self,
        target: &'a Expr,
        value: Value<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        match (&target.kind, value) {
            (ExprKind::Tuple(places), Value::Tuple(parts)) => {
                for (place, part) in places.iter().zip(parts) {
                    self.assign_parts(place, part, span)?;
                }
                Ok(())
            }
            // `g[k]` of a program's own type, made `g.index_set(k, ·)`
            // by the driver: `g` is set to the call, given `value`
            // (spec 1.14, 2.16).
            (ExprKind::Call { callee, args, .. }, value) => {
                let (ExprKind::Field { base, .. }, Some(given)) = (&callee.kind, args.last())
                else {
                    return self.assign(target, value, span);
                };
                let at = (given.value.span.start, given.value.span.end);
                self.held.push((at, value));
                let made = self.eval(target);
                if let Some(i) = self.held.iter().position(|(s, _)| *s == at) {
                    self.held.swap_remove(i);
                }
                self.assign(base, made?, span)
            }
            (_, value) => self.assign(target, value, span),
        }
    }
}

/// Whether a `break` or `continue` naming `named` (none: the innermost
/// loop) is for the loop labeled `label` (spec 4.6).
pub(crate) fn aimed_at(named: &Option<Rc<str>>, label: &Option<kavach_ast::Ident>) -> bool {
    match (named, label) {
        (None, _) => true,
        (Some(n), Some(l)) => **n == *l.name,
        (Some(_), None) => false,
    }
}
