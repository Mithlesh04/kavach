// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Drop` (spec 6.1): a value of a type that implements it runs `drop`
//! once, when the last holder of it ends. A block's variables end at the
//! block's end, the last made first (`stmts.rs`), a temporary at the end
//! of its statement, a function's parameters when it returns.
//!
//! The interpreter's values are copies, so a value of such a type
//! carries an identity its copies share (`value::Life`). When the last
//! one goes, the value waits in a queue, and `run_drops` runs `drop` at
//! the next statement boundary: in the same order as native code, which
//! frees the object when its count reaches 0.

use crate::interp::Interp;
use crate::type_args::TypeArgs;
use crate::value::{Eval, Field, Flow, Life, Value};
use kavach_ast::{Block, Expr, Span};
use kavach_resolver::DefId;
use kavach_runtime_core::tasks::TaskId;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

thread_local! {
    /// The task this thread runs, whose queue a value's last holder that
    /// ends here puts it in.
    static HERE: Cell<TaskId> = const { Cell::new(0) };
}

/// This thread runs task `id` from now on.
pub(crate) fn set_here(id: TaskId) {
    HERE.set(id);
}

/// The values waiting for their `drop`, by the task whose statement let go
/// of them: only that task runs them, as another may have its turn before
/// the statement ends, or while a `drop` waits.
#[derive(Debug, Default)]
pub struct Waiting<'a> {
    /// How many wait in all: usually none, and then nothing is looked up.
    count: Cell<usize>,
    by_task: RefCell<HashMap<TaskId, Vec<Value<'a>>>>,
}

impl<'a> Waiting<'a> {
    pub(crate) fn push(&self, v: Value<'a>) {
        self.count.set(self.count.get() + 1);
        let mut by_task = self.by_task.borrow_mut();
        by_task.entry(HERE.get()).or_default().push(v);
    }

    /// Whether none waits, for any task: almost always, so a statement's
    /// end has nothing to look up.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.count.get() == 0
    }

    /// How many wait for this thread's task.
    #[inline]
    pub(crate) fn len(&self) -> usize {
        if self.count.get() == 0 {
            return 0;
        }
        let by_task = self.by_task.borrow();
        by_task.get(&HERE.get()).map_or(0, Vec::len)
    }

    /// Lets go of those past the first `floor` with no `drop`: what a
    /// decode that failed had read, which was never a value (spec 2.12).
    pub(crate) fn forget(&self, floor: usize) {
        while let Some(v) = self.take(floor) {
            drop(v);
        }
    }

    /// Takes the oldest of this thread's task, past the first `floor`.
    fn take(&self, floor: usize) -> Option<Value<'a>> {
        if self.count.get() == 0 {
            return None;
        }
        let mut by_task = self.by_task.borrow_mut();
        let mine = by_task.get_mut(&HERE.get())?;
        if mine.len() <= floor {
            return None;
        }
        let v = mine.remove(floor);
        if mine.is_empty() {
            by_task.remove(&HERE.get());
        }
        self.count.set(self.count.get() - 1);
        Some(v)
    }
}

impl<'a> Interp<'a> {
    /// The identity of a new value of record type `def`, made with type
    /// arguments `args`, when the type implements `Drop`.
    pub(crate) fn life_for(
        &self,
        def: DefId,
        name: &Rc<str>,
        fields: &[Field<'a>],
        args: &TypeArgs,
    ) -> Option<Rc<Life<'a>>> {
        self.drop_types.contains(&def).then(|| {
            Rc::new(Life {
                def,
                name: Rc::clone(name),
                variant: false,
                args: args.clone(),
                fields: RefCell::new(fields.to_vec()),
                queue: Rc::clone(&self.drops),
            })
        })
    }

    /// The identity of a new value of union `union`, variant `name`, made
    /// with type arguments `args`, when the union implements `Drop`.
    pub(crate) fn variant_life(
        &self,
        union: DefId,
        name: &Rc<str>,
        fields: &[Field<'a>],
        args: &TypeArgs,
    ) -> Option<Rc<Life<'a>>> {
        self.drop_types.contains(&union).then(|| {
            Rc::new(Life {
                def: union,
                name: Rc::clone(name),
                variant: true,
                args: args.clone(),
                fields: RefCell::new(fields.to_vec()),
                queue: Rc::clone(&self.drops),
            })
        })
    }

    /// Runs the waiting `drop`s as a block or a call that gave `result`
    /// ends. A cancelled task's run too, whole: no stop point, cancel or
    /// time limit stops them (spec 9.6). After a panic they wait for the
    /// task's end (5.6).
    pub(crate) fn drops_at_end(&mut self, result: Eval<'a>, span: Span) -> Eval<'a> {
        match result {
            Err(Flow::Panic(..) | Flow::Exit(_)) => {}
            Err(Flow::Cancelled) if !self.cleaning => {
                self.clean_up(true);
                let ran = self.run_drops(span);
                self.clean_up(false);
                ran?;
            }
            _ => self.run_drops(span)?,
        }
        result
    }

    /// A call starts. What waits now ended in its caller's statement, and
    /// waits for that statement's end (spec 6.1), so the call's own
    /// statements run only what ends in it. Gives the floor to put back
    /// when the call ends.
    #[inline]
    pub(crate) fn hold_waiting(&mut self) -> usize {
        std::mem::replace(&mut self.drop_floor, self.drops.len())
    }

    /// A `match` arm's or an `if let`'s body: what its statement made
    /// before it, the value it looks at too, waits for the statement's end.
    #[inline]
    pub(crate) fn holding(&mut self, body: impl FnOnce(&mut Self) -> Eval<'a>) -> Eval<'a> {
        let floor = self.hold_waiting();
        let made = body(self);
        self.drop_floor = floor;
        made
    }

    /// `if cond { then } else { otherwise }`. What its statement made
    /// before it waits for the statement's end, as in a call; what the
    /// condition made drops as the block starts.
    #[inline(never)]
    pub(crate) fn if_expr(
        &mut self,
        cond: &'a Expr,
        then: &'a Block,
        otherwise: Option<&'a Expr>,
    ) -> Eval<'a> {
        let floor = self.hold_waiting();
        let made = match self.eval(cond) {
            Ok(Value::Bool(true)) => self.block(then),
            Ok(_) => match otherwise {
                Some(o) => self.eval(o),
                None => Ok(Value::Unit),
            },
            Err(stop) => Err(stop),
        };
        self.drop_floor = floor;
        made
    }

    /// This stopped task runs its `drop`s now, or goes on ending.
    pub(crate) fn clean_up(&mut self, now: bool) {
        self.cleaning = now;
        if let Some(t) = &self.tasks {
            t.sched.cleaning_up(self.task, now);
        }
    }

    /// Ends the running call's frame and lets go of what it holds, the last
    /// made first: its parameters, or what a lambda or a task was given.
    pub(crate) fn end_frame(&mut self) {
        let Some(mut frame) = self.frames.pop() else {
            return;
        };
        if !self.drop_types.is_empty() {
            last_made_first(&mut frame.vars);
        }
        // Its variables go first, as when the frame is dropped.
        let mut vars = std::mem::take(&mut frame.vars);
        vars.clear();
        if self.spare_vars.len() < 64 {
            self.spare_vars.push(vars);
        }
    }

    /// Runs `drop` for the values whose last holder has ended, oldest
    /// first: dropping one may end others. Inside a `drop`, only the
    /// values that ended in it run here; the others wait for it to finish,
    /// as in native code, where each runs when its count reaches 0.
    #[inline]
    pub(crate) fn run_drops(&mut self, span: Span) -> Result<(), Flow<'a>> {
        match self.drops.is_empty() {
            true => Ok(()),
            false => self.run_waiting_drops(span),
        }
    }

    /// `run_drops` when some value waits.
    #[inline(never)]
    fn run_waiting_drops(&mut self, span: Span) -> Result<(), Flow<'a>> {
        loop {
            let Some(next) = self.drops.take(self.drop_floor) else {
                return Ok(());
            };
            let def = match &next {
                Value::Record { def, .. } => def,
                Value::Variant { union, .. } => union,
                // A `Tasks` let go of: its tasks end (spec 9.2).
                Value::Tasks(owner) => {
                    self.end_owned(owner, span)?;
                    continue;
                }
                _ => continue,
            };
            let drop = self.methods.get(def).and_then(|m| m.get("drop")).copied();
            if let Some(f) = drop {
                let floor = std::mem::replace(&mut self.drop_floor, self.drops.len());
                // What the ending call gives its `inout` places back waits.
                let back = std::mem::take(&mut self.inout_out);
                let ran: Eval<'a> = self.call_fn(f, Some(next), Vec::new(), span);
                self.inout_out = back;
                self.drop_floor = floor;
                if let Err(e @ (Flow::Panic(..) | Flow::Exit(_))) = ran {
                    return Err(e);
                }
            }
        }
    }
}

/// Lets go of variables, the last made first (spec 6.1).
fn last_made_first(vars: &mut crate::vars::Vars<'_>) {
    // Dropped from the front, one by one.
    vars.take_last_made_first().into_iter().for_each(drop);
}

/// A lambda let go of: what it kept goes the last made first too.
impl Drop for crate::value::Closure<'_> {
    fn drop(&mut self) {
        // Lambdas in lambdas, too many levels for the stack.
        if kavach_runtime_core::walks::past_limit() {
            let captured = std::mem::take(&mut self.captured).into_values();
            return captured.for_each(crate::fields::drop_flat);
        }
        last_made_first(&mut self.captured);
    }
}

/// After `fields` changed: the value's identity keeps up. Changed in
/// place (`new` false) and held by nobody else, it is the same value;
/// otherwise it is a value of its own, with an identity of its own.
pub(crate) fn renew<'a>(life: &mut Option<Rc<Life<'a>>>, fields: &[Field<'a>], new: bool) {
    let Some(old) = life.as_mut() else { return };
    if !new && let Some(only) = Rc::get_mut(old) {
        *only.fields.get_mut() = fields.to_vec();
        return;
    }
    let fresh = Life {
        def: old.def,
        name: Rc::clone(&old.name),
        variant: old.variant,
        args: old.args.clone(),
        fields: RefCell::new(fields.to_vec()),
        queue: Rc::clone(&old.queue),
    };
    *life = Some(Rc::new(fresh));
}

#[cfg(test)]
mod tests {
    use super::Waiting;
    use crate::value::Value;

    /// `run_drops` looks at nothing while no value waits, and finds a
    /// value as soon as one does.
    #[test]
    fn the_queue_is_empty_only_while_nothing_waits() {
        let w = Waiting::default();
        assert!(w.is_empty());
        w.push(Value::Unit);
        assert!(!w.is_empty() && w.len() == 1);
        assert!(w.take(1).is_none() && !w.is_empty());
        assert!(w.take(0).is_some());
        assert!(w.is_empty());
    }
}
