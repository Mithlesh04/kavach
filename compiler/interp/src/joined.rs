// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chains joined into one loop (spec 6.1, decision 0177): `xs.map(f)
//! .filter(g).sum(h)`, or the same over a range, runs item by item, with
//! no list between its steps. The checker says which calls are steps,
//! and whether each is loud or can fail or panic (`chain_steps`), the
//! answer native code reads too. A chain that can't be joined runs step
//! by step. When a joined chain fails or panics, its quiet steps run
//! again one at a time, with no lists, to find the failure the steps in
//! turn would give: the first step's that fails on any item.

use crate::interp::Interp;
use crate::items::Items;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{BinaryOp, Expr, ExprKind, Span, StrPart};
use kavach_checker::{CHAIN_READS, CHAIN_STEPS, ChainStep, Prim, QUIET_READS};
use kavach_runtime_core::math::exact::ExactSum;
use std::rc::Rc;

/// One step: its method, its function (`Unit` for `enumerate`), what a
/// `fold` starts from (`Unit` for the others), its call's span, and what
/// the checker said of it.
struct Stage<'a> {
    name: &'a str,
    f: Value<'a>,
    from: Value<'a>,
    span: Span,
    step: ChainStep,
}

/// Where a chain's items come from.
enum Source<'a> {
    List(Rc<Items<'a>>),
    Range(i128, i128, Prim),
}

impl<'a> Source<'a> {
    fn len(&self) -> i128 {
        match self {
            Source::List(xs) => xs.len() as i128,
            Source::Range(a, b, _) => (b - a).max(0),
        }
    }

    fn get(&self, i: i128) -> Value<'a> {
        match self {
            Source::List(xs) => xs[i as usize].clone(),
            Source::Range(a, _, k) => Value::Int(a + i, *k),
        }
    }
}

/// What the chain's end makes of the items that reach it.
enum Sink<'a> {
    /// Nothing: a run that only looks for a failure.
    Nothing,
    List(Rc<Items<'a>>),
    Exact(Box<ExactSum>, Prim),
    Total(Option<Value<'a>>),
    Count(i128),
    /// `any` or `all` (the second), so far.
    Bool(bool, bool),
    Found(Option<Value<'a>>),
    /// `fold`, so far.
    Fold(Value<'a>),
    /// The index found, the items seen, and whether the last is wanted.
    Index(Option<i128>, i128, bool),
    Unit,
}

/// Whether working `e` out does nothing but make its value: a literal, a
/// name, or a list or tuple of them.
fn still(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Char(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::Name(_) => true,
        ExprKind::Str(parts) => parts.iter().all(|p| matches!(p, StrPart::Text(_))),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => xs.iter().all(still),
        _ => false,
    }
}

/// A step that stopped the chain, and how.
type Stopped<'a> = (usize, Flow<'a>);

impl<'a> Interp<'a> {
    /// Call `e` run as a joined chain, or `None` when it isn't one.
    pub(crate) fn joined_chain(&mut self, e: &'a Expr) -> Option<Eval<'a>> {
        if let ExprKind::Call { callee, args, .. } = &e.kind
            && let ExprKind::Field { base, name, .. } = &callee.kind
            && QUIET_READS.contains(&name.name.as_str())
        {
            return self.quiet_read(base, &name.name, args, e.span);
        }
        // The calls from the end in, each with its function.
        let mut calls = Vec::new();
        let mut at = e;
        while let ExprKind::Call { callee, args, .. } = &at.kind
            && let ExprKind::Field { base, name, .. } = &callee.kind
            && let Some(&step) = self.c.chain_steps.get(&(at.span.start, at.span.end))
            && (calls.is_empty() || CHAIN_STEPS.contains(&name.name.as_str()))
        {
            // Working out a lambda or a name does nothing, so working
            // them all out first changes nothing.
            let plain = |a: &kavach_ast::Arg| {
                matches!(
                    a.value.kind,
                    ExprKind::Lambda { .. } | ExprKind::DotLambda(_) | ExprKind::Name(_)
                )
            };
            // What a `fold` starts from, when working it out does nothing.
            let (from, args) = match &args[..] {
                [from, f] if still(&from.value) => (Some(&from.value), std::slice::from_ref(f)),
                args => (None, args),
            };
            if args.len() > 1 || !args.iter().all(plain) {
                break;
            }
            calls.push((
                name.name.as_str(),
                (args.first().map(|a| &a.value), from),
                at.span,
                step,
            ));
            at = base;
        }
        if calls.is_empty() {
            return None;
        }
        let source = match self.eval(at) {
            Ok(Value::Range(r)) if r.1 != crate::ops::ENDLESS => Source::Range(r.0, r.1, r.2),
            Ok(Value::List(xs)) if calls.len() > 1 => Source::List(xs),
            // One step over a list is a loop already: it runs as written.
            Ok(v) => {
                self.held_receiver = Some(((at.span.start, at.span.end), v));
                return None;
            }
            Err(stop) => return Some(Err(stop)),
        };
        let mut stages = Vec::new();
        for (name, (f, from), span, step) in calls.into_iter().rev() {
            let mut given = [Value::Unit, Value::Unit];
            for (value, e) in given.iter_mut().zip([from, f]) {
                match e.map(|e| self.eval(e)) {
                    Some(Ok(v)) => *value = v,
                    Some(Err(stop)) => return Some(Err(stop)),
                    None => {}
                }
            }
            let [from, f] = given;
            stages.push(Stage {
                name,
                f,
                from,
                span,
                step,
            });
        }
        let end = match stages.last() {
            Some(s) if CHAIN_READS.contains(&s.name) => stages.pop(),
            _ => None,
        };
        Some(self.run_chain(source, stages, end, e.span))
    }

    fn run_chain(
        &mut self,
        source: Source<'a>,
        stages: Vec<Stage<'a>>,
        end: Option<Stage<'a>>,
        span: Span,
    ) -> Eval<'a> {
        let all: Vec<ChainStep> = stages.iter().chain(&end).map(|s| s.step).collect();
        let loud = all.iter().filter(|s| s.loud).count();
        // A loud step joins only when nothing else can tell (spec 6.1).
        if loud > 1 || loud == 1 && all.iter().any(|s| !s.loud && s.risky) {
            return self.step_by_step(source, stages, end);
        }
        // The end stops at its answer when nothing can tell; the steps
        // before it still run on the rest when they can fail or panic.
        let stops = loud == 0 && end.as_ref().is_some_and(|s| !s.step.risky);
        let drain = stages.iter().any(|s| s.step.risky);
        let quiet = all.iter().position(|s| s.loud).unwrap_or(all.len());
        let mut sink = match &end {
            None => Sink::List(Rc::new(Items::new(Vec::new()))),
            Some(s) => self.sink_for(s),
        };
        let mut counts = vec![0; stages.len()];
        let mut answered = false;
        let mut i = 0;
        while i < source.len() {
            let item = source.get(i);
            i += 1;
            let mut nothing = Sink::Nothing;
            let to = if answered { &mut nothing } else { &mut sink };
            match self.through(&stages, &mut counts, 0, item, to, end.as_ref(), span) {
                Ok(true) if stops => {
                    answered = true;
                    if !drain {
                        break;
                    }
                }
                Ok(_) => {}
                Err((k, flow)) => {
                    return Err(self.first_failure(&source, &stages, k.min(quiet), flow));
                }
            }
        }
        Ok(self.finish(sink, span))
    }

    /// Stream `s` read to its end `name` with function `f` and what a
    /// `fold` starts from (no name: into a list, as `to_list()` does), item by item, stopping at the end's
    /// answer (spec 2.22).
    pub(crate) fn stream_end(
        &mut self,
        name: Option<&'static str>,
        (f, from): (Value<'a>, Value<'a>),
        span: Span,
        s: &crate::streams::Stream<'a>,
    ) -> Eval<'a> {
        let end = name.map(|name| Stage {
            name,
            f,
            from,
            span,
            step: ChainStep::default(),
        });
        let mut sink = match &end {
            None => Sink::List(Rc::new(Items::new(Vec::new()))),
            Some(e) => self.sink_for(e),
        };
        while let Some(x) = self.pull(s, span)? {
            if self.take(&mut sink, end.as_ref(), x, span)? {
                break;
            }
        }
        Ok(self.finish(sink, span))
    }

    /// The chain as written: each step builds its list.
    fn step_by_step(
        &mut self,
        source: Source<'a>,
        stages: Vec<Stage<'a>>,
        end: Option<Stage<'a>>,
    ) -> Eval<'a> {
        let mut v = match source {
            Source::List(xs) => Value::List(xs),
            Source::Range(a, b, k) => Value::Range(Rc::new((a, b, k))),
        };
        for s in stages.into_iter().chain(end) {
            let args = match s.name {
                "enumerate" => Vec::new(),
                "fold" => vec![s.from, s.f],
                _ => vec![s.f],
            };
            v = self.builtin_method(v, s.name, args, s.span)?;
        }
        Ok(v)
    }

    /// `item` through `stages[i..]`, then into `sink`: whether the end has
    /// its answer, or the step that stopped and how.
    #[allow(clippy::too_many_arguments)]
    fn through(
        &mut self,
        stages: &[Stage<'a>],
        counts: &mut [i128],
        i: usize,
        item: Value<'a>,
        sink: &mut Sink<'a>,
        end: Option<&Stage<'a>>,
        span: Span,
    ) -> Result<bool, Stopped<'a>> {
        let Some(s) = stages.get(i) else {
            return self.take(sink, end, item, span).map_err(|f| (i, f));
        };
        let call = |me: &mut Self, x| {
            me.call_value(s.f.clone(), vec![x], s.span)
                .map_err(|f| (i, f))
        };
        match s.name {
            "map" => {
                let v = call(self, item)?;
                self.through(stages, counts, i + 1, v, sink, end, span)
            }
            "filter" => match call(self, item.clone())? {
                Value::Bool(true) => self.through(stages, counts, i + 1, item, sink, end, span),
                _ => Ok(false),
            },
            "flat_map" => match call(self, item)? {
                Value::List(xs) => {
                    let mut answered = false;
                    for x in xs.iter() {
                        answered |=
                            self.through(stages, counts, i + 1, x.clone(), sink, end, span)?;
                    }
                    Ok(answered)
                }
                v => self.through(stages, counts, i + 1, v, sink, end, span),
            },
            _ => {
                let n = counts[i];
                counts[i] += 1;
                let pair = Value::Tuple(vec![Value::Int(n, Prim::Int), item]);
                self.through(stages, counts, i + 1, pair, sink, end, span)
            }
        }
    }

    fn sink_for(&self, end: &Stage<'a>) -> Sink<'a> {
        match end.name {
            "sum" => match self.sum_type(end.span) {
                Some(p @ (Prim::Float | Prim::Float32)) => {
                    Sink::Exact(Box::new(ExactSum::new()), p)
                }
                _ => Sink::Total(None),
            },
            "count" => Sink::Count(0),
            "any" => Sink::Bool(false, false),
            "all" => Sink::Bool(true, true),
            "find" => Sink::Found(None),
            "fold" => Sink::Fold(end.from.clone()),
            "find_index" | "find_last_index" => Sink::Index(None, 0, end.name != "find_index"),
            _ => Sink::Unit,
        }
    }

    /// One item reaching the end: whether the end has its answer.
    fn take(
        &mut self,
        sink: &mut Sink<'a>,
        end: Option<&Stage<'a>>,
        item: Value<'a>,
        span: Span,
    ) -> Result<bool, Flow<'a>> {
        let (f, at) = end.map_or((Value::Unit, span), |s| (s.f.clone(), s.span));
        let yes = Value::Bool(true);
        match sink {
            Sink::Nothing => {}
            Sink::List(items) => {
                crate::items::push(items, item).map_err(|m| self.panic(m, span))?
            }
            Sink::Exact(sum, _) => match self.call_value(f, vec![item], at)? {
                Value::Float(x) => sum.add(x),
                Value::Float32(x) => sum.add(f64::from(x)),
                _ => {}
            },
            Sink::Total(total) => {
                let v = self.call_value(f, vec![item], at)?;
                *total = Some(match total.take() {
                    Some(t) => self.arith(BinaryOp::Add, t, v, at)?,
                    None => self.summed(v, at),
                });
            }
            Sink::Count(n) => *n += i128::from(self.call_value(f, vec![item], at)? == yes),
            Sink::Bool(b, all) => {
                // `any` has its answer at a `true`, `all` at a `false`.
                if (self.call_value(f, vec![item], at)? == yes) != *all && *b == *all {
                    *b = !*all;
                    return Ok(true);
                }
            }
            Sink::Found(found) => {
                if self.call_value(f, vec![item.clone()], at)? == yes && found.is_none() {
                    *found = Some(item);
                    return Ok(true);
                }
            }
            Sink::Fold(so_far) => {
                let before = std::mem::replace(so_far, Value::Unit);
                *so_far = self.call_value(f, vec![before, item], at)?;
            }
            Sink::Index(found, seen, last) => {
                *seen += 1;
                if self.call_value(f, vec![item], at)? == yes && (found.is_none() || *last) {
                    *found = Some(*seen - 1);
                    return Ok(!*last);
                }
            }
            Sink::Unit => {
                self.call_value(f, vec![item], at)?;
            }
        }
        Ok(false)
    }

    fn finish(&self, sink: Sink<'a>, span: Span) -> Value<'a> {
        match sink {
            Sink::List(xs) => Value::List(xs),
            Sink::Exact(sum, Prim::Float32) => Value::Float32(sum.value32()),
            Sink::Exact(sum, _) => Value::Float(sum.value()),
            Sink::Total(total) => total.unwrap_or_else(|| self.sum_zero(span)),
            Sink::Count(n) => Value::Int(n, Prim::Int),
            Sink::Bool(b, _) => Value::Bool(b),
            Sink::Found(found) => found.unwrap_or(Value::None),
            Sink::Fold(so_far) => so_far,
            Sink::Index(found, ..) => found.map_or(Value::None, |i| Value::Int(i, Prim::Int)),
            Sink::Nothing | Sink::Unit => Value::Unit,
        }
    }

    /// The failure the steps in turn give, when step `k` of a joined
    /// chain stopped with `flow`: the first of the steps before `k` that
    /// fails on any item, found by running them again one at a time with
    /// no lists, or else `flow` (spec 6.1).
    fn first_failure(
        &mut self,
        source: &Source<'a>,
        stages: &[Stage<'a>],
        k: usize,
        flow: Flow<'a>,
    ) -> Flow<'a> {
        if !matches!(flow, Flow::Fail(_) | Flow::Panic(..)) {
            return flow;
        }
        for j in 0..k.min(stages.len()) {
            let mut counts = vec![0; j + 1];
            let mut i = 0;
            while i < source.len() {
                let item = source.get(i);
                i += 1;
                let (mut nothing, span) = (Sink::Nothing, stages[j].span);
                if let Err((_, f)) = self.through(
                    &stages[..=j],
                    &mut counts,
                    0,
                    item,
                    &mut nothing,
                    None,
                    span,
                ) {
                    return f;
                }
            }
        }
        flow
    }
}
