// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `on threads(n) for …` (spec 4.9) in the interpreter: each round a task
//! of its own, as `parallel_map` makes them (9.3), at most `n` at once.
//! A round starts with its sums at 0, and gives back its slot values and
//! sums, which are applied when it is waited for, in round order, so the
//! loop's result is the one-core result. A list a round names only in
//! `out[i] = …` at its own slot isn't given to it: what it writes there is
//! kept apart, so no round copies the list whole, as in native code
//! (`compiler/lower/src/lower_round.rs`).

use crate::interp::Interp;
use crate::places::Step;
use crate::tasks::{TaskRef, Work};
use crate::value::{Eval, Flow, Value};
use kavach_ast::rounds::{RoundWrites, round_writes};
use kavach_ast::visit::{VisitMut, walk_expr, walk_pattern, walk_stmt};
use kavach_ast::{AssignOp, BinaryOp, Block, Expr, ExprKind, Pattern, PatternKind, Span, Stmt};
use kavach_ast::{StmtKind, rounds::root_name};
use kavach_resolver::DefId;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A loop's writes, worked out once per loop: the slot targets, then the
/// sums', which a round reads back at its end.
pub(crate) struct Rounds {
    writes: RoundWrites,
    reads: Vec<Expr>,
    /// Per slot: the round names its list only in `out[i] = …` at its own
    /// slot, so the list needn't be given to it.
    only_written: Vec<bool>,
}

/// A list not given to a round: its slot's place among the writes, its
/// variable and its length.
pub(crate) type Lent = (usize, DefId, usize);

/// A list not given to the round running, in the frame that runs it, and
/// what the round wrote at its slot.
pub(crate) struct LentSlot<'a> {
    slot: usize,
    def: DefId,
    len: usize,
    depth: usize,
    value: Option<Value<'a>>,
}

/// Each loop's `Rounds` in a run, by the address of its body: one run's,
/// as tests run many programs in one process, where two loops can have
/// the same place in different files.
pub(crate) type Loops = Arc<Mutex<HashMap<usize, &'static Rounds>>>;

fn rounds_of(loops: Option<&Loops>, body: &Block, pattern: &Pattern) -> &'static Rounds {
    let key = body as *const Block as usize;
    let known = |l: &Loops| {
        l.lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
            .copied()
    };
    if let Some(r) = loops.and_then(known) {
        return r;
    }
    // The round's slot: the loop's name, or the index of `(i, x)`.
    let slot = match &pattern.kind {
        PatternKind::Binding(id) => Some(id.name.as_str()),
        PatternKind::Tuple(ps) => match ps.first().map(|p| &p.kind) {
            Some(PatternKind::Binding(id)) => Some(id.name.as_str()),
            _ => None,
        },
        _ => None,
    };
    let writes = round_writes(body, slot);
    let reads = (writes.slots.iter().cloned())
        .chain(writes.sums.iter().map(|s| s.target.clone()))
        .collect();
    let only_written = only_written(body, slot, &writes);
    // Kept for the program's run: one per loop in the source.
    let r: &'static Rounds = Box::leak(Box::new(Rounds {
        writes,
        reads,
        only_written,
    }));
    if let Some(l) = loops {
        l.lock().unwrap_or_else(|e| e.into_inner()).insert(key, r);
    }
    r
}

impl<'a> Interp<'a> {
    /// Runs the rounds over `items` as tasks, at most `n` at once (0: no
    /// limit). `None` when the body can leave early: then the caller runs
    /// the rounds in order.
    pub(crate) fn on_threads(
        &mut self,
        n: usize,
        pattern: &'a Pattern,
        items: Vec<Value<'a>>,
        body: &'a Block,
        span: Span,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        let rounds = rounds_of(self.tasks.as_ref().map(|t| &t.loops), body, pattern);
        if rounds.writes.leaves {
            return Ok(None);
        }
        let mut started: Vec<(Arc<TaskRef<'a>>, Value<'a>)> = Vec::new();
        let mut applied = 0;
        let all_rounds = self.tasks.as_ref().map(|t| Arc::clone(&t.rounds));
        let full = || all_rounds.as_ref().is_some_and(|r| r.full());
        let lent = self.lent_lists(rounds);
        for item in items {
            // At most `n` at once, and `[run] threads` in all the
            // program's loops; one with none running starts one (4.9).
            let running = started.len() - applied;
            if (n > 0 && running >= n) || (running > 0 && full()) {
                let round = &started[applied];
                self.apply_round(rounds, &lent, pattern, round, span, &started)?;
                applied += 1;
            }
            self.bind_round(pattern, &item)?;
            // Each round adds into sums of its own, from 0.
            let mut saved = Vec::new();
            for s in &rounds.writes.sums {
                let v = self.eval(&s.target)?;
                self.assign(&s.target, zero_like(&v), span)?;
                saved.push(v);
            }
            // The lists the round isn't given are out of the frame while
            // it is made from it.
            let kept: Vec<Value<'a>> = (lent.iter())
                .map(|(_, def, _)| self.frame().vars.remove(def).unwrap_or(Value::Unit))
                .collect();
            let task = self.spawn_work(Work::Round(body, rounds, lent.clone()), span);
            for ((_, def, _), v) in lent.iter().zip(kept) {
                self.frame().vars.insert(*def, v);
            }
            let task = task?;
            for (s, v) in rounds.writes.sums.iter().zip(saved) {
                self.assign(&s.target, v, span)?;
            }
            if let Some(r) = &all_rounds {
                r.add(1);
            }
            match task {
                Value::Task(t) => started.push((t, item)),
                _ => unreachable!("spawning gives a task"),
            }
        }
        for k in applied..started.len() {
            self.apply_round(rounds, &lent, pattern, &started[k], span, &started)?;
        }
        Ok(Some(Value::Unit))
    }

    /// `on cores(n) x` and `on cpu x` (spec 4.9): `x`, as where it runs
    /// can't change it; a count under 1 panics.
    pub(crate) fn placed(
        &mut self,
        place: &'a kavach_ast::ValuePlace,
        value: &'a Expr,
        span: Span,
    ) -> Eval<'a> {
        // `on gpu(n) x` (spec 15.6).
        if let kavach_ast::ValuePlace::Gpu(n) = place {
            return self.on_gpu(n, value);
        }
        if let kavach_ast::ValuePlace::Cores(Some(n)) = place
            && let Value::Int(k, _) = self.eval(n)?
            && k < 1
        {
            let why = kavach_runtime_core::place_count_panic(k as i64);
            return Err(self.panic(why, span));
        }
        self.eval(value)
    }

    fn bind_round(&mut self, pattern: &'a Pattern, item: &Value<'a>) -> Result<(), Flow<'a>> {
        if let Some(bindings) = self.matches(pattern, item)? {
            for (def, v) in bindings {
                self.frame().vars.insert(def, v);
            }
        }
        Ok(())
    }

    /// Waits for a round and applies what it gives: its slot values, and
    /// its sums added in.
    fn apply_round(
        &mut self,
        rounds: &'a Rounds,
        lent: &[Lent],
        pattern: &'a Pattern,
        (task, item): &(Arc<TaskRef<'a>>, Value<'a>),
        span: Span,
        all: &[(Arc<TaskRef<'a>>, Value<'a>)],
    ) -> Result<(), Flow<'a>> {
        let waited = self.wait_task(task, None, span);
        if let Some(t) = &self.tasks {
            t.rounds.add(-1);
        }
        let values = match waited {
            Ok(Value::Tuple(values)) => values,
            Ok(_) => Vec::new(),
            Err(e) => {
                // The first error in round order is the loop's: the other
                // rounds' errors are no one else's to read.
                for (t, _) in all {
                    t.unread
                        .read
                        .store(true, std::sync::atomic::Ordering::Relaxed);
                }
                // A round can't fail, only panic: the loop panics then, as
                // on one core, and nothing catches it.
                return Err(match e {
                    Flow::Fail(why) => {
                        let why = self.shown_in_line(&why, true);
                        self.panic(format!("a round of `on threads` {why}"), span)
                    }
                    e => e,
                });
            }
        };
        self.bind_round(pattern, item)?;
        let slots = rounds.writes.slots.len();
        for (j, (target, v)) in rounds.writes.slots.iter().zip(&values).enumerate() {
            // A list not given to the round: its slot, when written.
            let v = match (lent.iter().any(|l| l.0 == j), v) {
                (false, v) => v,
                (true, Value::Tuple(written)) => &written[0],
                (true, _) => continue,
            };
            self.assign(target, v.clone(), span)?;
        }
        for (s, part) in rounds
            .writes
            .sums
            .iter()
            .zip(&values[slots.min(values.len())..])
        {
            let total = self.eval(&s.target)?;
            let mut sum = self.arith(BinaryOp::Add, total, part.clone(), span)?;
            if let Some(m) = s.modulo {
                let m = Value::Int(i128::from(m), kavach_checker::Prim::Int);
                sum = self.arith(BinaryOp::Rem, sum, m, span)?;
            }
            self.assign(&s.target, sum, span)?;
        }
        Ok(())
    }

    /// A round's body as a task, then the slot and sum values it ends with:
    /// for a list it isn't given, `(v)` when it wrote `v` at its slot, and
    /// `()` when it wrote nothing there.
    pub(crate) fn run_round(
        &mut self,
        body: &'a Block,
        rounds: &'a Rounds,
        lent: Vec<Lent>,
    ) -> Eval<'a> {
        let depth = self.frames.len();
        let mine = (lent.into_iter())
            .map(|(slot, def, len)| LentSlot {
                slot,
                def,
                len,
                depth,
                value: None,
            })
            .collect();
        let outer = std::mem::replace(&mut self.round_slots, mine);
        let ran = self.block(body);
        let mut mine = std::mem::replace(&mut self.round_slots, outer);
        match ran {
            Ok(_) | Err(Flow::Continue(None)) => {}
            Err(e) => return Err(e),
        }
        let mut values = Vec::new();
        for (j, r) in rounds.reads.iter().enumerate() {
            values.push(match mine.iter_mut().find(|s| s.slot == j) {
                Some(s) => match s.value.take() {
                    Some(v) => Value::Tuple(vec![v]),
                    None => Value::Unit,
                },
                None => self.eval(r)?,
            });
        }
        Ok(Value::Tuple(values))
    }

    /// The lists this loop's rounds aren't given (`Rounds::only_written`):
    /// lists in this frame's variables.
    fn lent_lists(&mut self, rounds: &Rounds) -> Vec<Lent> {
        let mut lent = Vec::new();
        for (j, target) in rounds.writes.slots.iter().enumerate() {
            let ExprKind::Index { base, .. } = &target.kind else {
                continue;
            };
            let ExprKind::Name(id) = &base.kind else {
                continue;
            };
            let Some(&def) = self.c.resolution.uses.get(&id.span.start) else {
                continue;
            };
            if rounds.only_written[j]
                && let Some(Value::List(items)) = self.frame().vars.get(&def)
            {
                lent.push((j, def, items.len()));
            }
        }
        lent
    }

    /// Whether storing at `steps` in variable `def` writes the running
    /// round's slot of a list it isn't given: which one, and the index.
    pub(crate) fn lent_slot(&self, def: DefId, steps: &[Step<'a>]) -> Option<(usize, i128)> {
        if self.round_slots.is_empty() {
            return None;
        }
        let [Step::Index(Value::Int(i, _))] = steps else {
            return None;
        };
        let depth = self.frames.len();
        let k = (self.round_slots.iter()).position(|s| s.def == def && s.depth == depth)?;
        Some((k, *i))
    }

    /// Keeps `value`, written at index `i` of lent slot `k`, for the
    /// round's end, once `i` is in the list, as a write there checks.
    pub(crate) fn keep_slot(
        &mut self,
        k: usize,
        i: i128,
        value: Value<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let s = &mut self.round_slots[k];
        if usize::try_from(i).is_ok_and(|i| i < s.len) {
            s.value = Some(value);
            return Ok(());
        }
        let why = kavach_runtime_core::list_index_panic(i, s.len);
        Err(self.panic(why, span))
    }
}

/// 0 of a whole number's type.
fn zero_like<'a>(v: &Value<'a>) -> Value<'a> {
    match v {
        Value::Int(_, p) => Value::Int(0, *p),
        Value::BigInt(_) => Value::BigInt(std::rc::Rc::new(kavach_runtime_core::BigInt::from(0))),
        _ => Value::Int(0, kavach_checker::Prim::Int),
    }
}

/// Whether native code runs this loop's rounds as tasks too
/// (`compiler/lower/src/lower_threads.rs`): names, not other patterns, and
/// `(i, x)` only over `.enumerate()`. Other loops run in order.
pub(crate) fn as_tasks(pattern: &Pattern, iter: &Expr) -> bool {
    let plain = |p: &Pattern| matches!(p.kind, PatternKind::Binding(_) | PatternKind::Wildcard);
    match &pattern.kind {
        PatternKind::Tuple(ps) => {
            ps.len() == 2
                && ps.iter().all(plain)
                && matches!(&iter.kind, ExprKind::Call { callee, args, .. }
                    if args.is_empty() && matches!(&callee.kind, ExprKind::Field { name, .. } if name.name == "enumerate"))
        }
        _ => plain(pattern),
    }
}

/// Per slot of `writes`: whether `body` names the slot's list only in
/// `out[i] = …` with `i` the round's `slot`, outside lambdas, tasks and
/// inner placed loops, and nothing in it is named as the slot is.
fn only_written(body: &Block, slot: Option<&str>, writes: &RoundWrites) -> Vec<bool> {
    let Some(slot) = slot else {
        return vec![false; writes.slots.len()];
    };
    let mut v = Uses {
        slot,
        lists: (writes.slots.iter())
            .map(|t| (root_name(t).cloned().unwrap_or_default(), 0, 0))
            .collect(),
        plain: true,
        shadowed: false,
    };
    kavach_ast::visit::walk_block(&mut v, &mut body.clone());
    (v.lists.iter())
        .map(|(_, names, writes)| !v.shadowed && *writes > 0 && names == writes)
        .collect()
}

/// How often a round's body names each list, and writes its slot.
struct Uses<'s> {
    slot: &'s str,
    /// Each list's name, its names, its slot writes.
    lists: Vec<(String, usize, usize)>,
    /// Not inside something that runs on a copy of its own.
    plain: bool,
    shadowed: bool,
}

impl VisitMut for Uses<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Assign {
            target,
            op: AssignOp::Set,
            ..
        } = &s.kind
            && self.plain
            && let ExprKind::Index { base, index } = &target.kind
            && let (ExprKind::Name(list), ExprKind::Name(i)) = (&base.kind, &index.kind)
            && i.name == self.slot
            && let Some(l) = self.lists.iter_mut().find(|l| l.0 == list.name)
        {
            l.2 += 1;
        }
        let plain = self.plain;
        if let StmtKind::For { place: Some(_), .. } = &s.kind {
            self.plain = false;
        }
        walk_stmt(self, s);
        self.plain = plain;
    }

    fn expr(&mut self, e: &mut Expr) {
        match &e.kind {
            ExprKind::Name(id) => {
                if let Some(l) = self.lists.iter_mut().find(|l| l.0 == id.name) {
                    l.1 += 1;
                }
            }
            ExprKind::Lambda { params, .. } => {
                self.shadowed |= params.iter().any(|p| p.name.name == self.slot);
            }
            _ => {}
        }
        let plain = self.plain;
        self.plain &= matches!(
            e.kind,
            ExprKind::If { .. }
                | ExprKind::IfLet { .. }
                | ExprKind::Match { .. }
                | ExprKind::Block(_)
        );
        walk_expr(self, e);
        self.plain = plain;
    }

    fn pattern(&mut self, p: &mut Pattern) {
        if let PatternKind::Binding(id) = &p.kind {
            self.shadowed |= id.name == self.slot;
        }
        walk_pattern(self, p);
    }
}
