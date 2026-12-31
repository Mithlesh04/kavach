// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tasks (spec 9, decision 0020). Each task runs on its own thread, and
//! they take turns through the scheduler in `kavach_runtime_core::tasks`,
//! the one native code uses, so both run tasks in the same order.
//!
//! A task is an `Interp` of its own, with the program's tables and a copy
//! of the frame that spawned it (spec 9.5: a task works on copies). It
//! moves what it printed into the program's output whenever it hands the
//! turn on, so the output is in the order things happened.

use crate::baton::Baton;
use crate::interp::{Frame, Interp};
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Span};
use kavach_runtime_core::tasks::{Scheduler, TaskId};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

/// Work for the thread that owns the scope task threads live in: it
/// starts each as a thread (`on_big_stack` in `lib.rs`).
pub(crate) type Job<'a> = Box<dyn FnOnce() + Send + 'a>;

/// What every task of one run shares.
#[derive(Clone)]
pub(crate) struct Tasks<'a> {
    pub(crate) sched: Arc<Scheduler>,
    pub(crate) spawner: mpsc::Sender<Job<'a>>,
    pub(crate) out: Arc<Mutex<String>>,
    pub(crate) err: Arc<Mutex<String>>,
    /// Output goes to the terminal as it comes (`kavach run`), instead of
    /// being gathered for the caller (tests).
    pub(crate) live: bool,
    /// What ended the program, when a task other than `main` panicked
    /// (or called `cli.exit`).
    pub(crate) ended: Arc<Mutex<Option<Baton<Flow<'a>>>>>,
    /// Every `Shared` made and where, so one a cycle keeps alive to the
    /// end is reported (spec 6.2).
    pub(crate) made: Arc<Mutex<Vec<Baton<MadeShared<'a>>>>>,
    /// Set from outside to stop the whole program at its next loop round
    /// or call: a time limit (`kavach mcp`, spec 13.8).
    pub(crate) stop: Arc<std::sync::atomic::AtomicBool>,
    /// The `on threads` rounds running in this run (spec 4.9).
    pub(crate) rounds: Arc<kavach_runtime_core::RoundCount>,
    /// What each `on threads` loop writes, worked out once a run.
    pub(crate) loops: crate::on_threads::Loops,
}

/// A `Shared` value, without keeping it alive, and the offset of the
/// call that made it.
pub(crate) type MadeShared<'a> = (std::rc::Weak<std::cell::RefCell<Value<'a>>>, u32);

impl<'a> Tasks<'a> {
    pub(crate) fn new(spawner: mpsc::Sender<Job<'a>>) -> Tasks<'a> {
        Tasks {
            sched: Scheduler::new(),
            spawner,
            out: Arc::default(),
            err: Arc::default(),
            live: false,
            ended: Arc::default(),
            made: Arc::default(),
            stop: Arc::default(),
            rounds: Arc::default(),
            loops: Arc::default(),
        }
    }
}

impl<'a> Tasks<'a> {
    /// Notes a `Shared` value just made, at offset `at`.
    pub(crate) fn made_shared(&self, v: &std::rc::Rc<std::cell::RefCell<Value<'a>>>, at: u32) {
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.push(Baton((std::rc::Rc::downgrade(v), at)));
    }
}

/// The offsets of the `Shared` values still alive once every task has
/// ended: only a cycle keeps one alive then.
pub(crate) fn leaked_shared(made: &Mutex<Vec<Baton<MadeShared<'_>>>>) -> Vec<u32> {
    let made = made.lock().unwrap_or_else(|e| e.into_inner());
    made.iter()
        .filter(|b| b.0.0.strong_count() > 0)
        .map(|b| b.0.1)
        .collect()
}

/// The parts of a spawned call worked out before its task starts, by
/// span (spec 9.1).
pub(crate) type Held<'a> = Vec<((u32, u32), Value<'a>)>;

/// What a task runs: `spawn x`, with the parts of its call worked out
/// before (spec 9.1), or a function value on one item (`parallel_map`,
/// spec 9.3).
pub(crate) enum Work<'a> {
    Expr(&'a Expr, Held<'a>),
    Call(Value<'a>, Value<'a>, Span),
    /// `time.after(d, f)` (spec 14.4): `f` after `d` milliseconds.
    After(u64, Value<'a>, Span),
    /// A durable agent's event run again after a restart (decision 0072).
    Replay(crate::journal::Replayed<'a>),
    /// `spawn process f(args)` (spec 9.8): the call, run in a child.
    Process(crate::processes::Process),
    /// A round of an `on threads` loop, then what it reads back, and
    /// the lists it isn't given (4.9).
    Round(
        &'a kavach_ast::Block,
        &'a crate::on_threads::Rounds,
        Vec<crate::on_threads::Lent>,
    ),
}

/// A time limit on a wait (`.timeout(d)`, spec 9.6): when it ends, and
/// the milliseconds it was given (for the error).
pub(crate) type Limit = (Instant, i64);

/// A spawned task: its id, and its result once it has ended.
pub struct TaskHandle<'a> {
    pub(crate) id: TaskId,
    pub(crate) result: Mutex<Option<Baton<Eval<'a>>>>,
    /// For an error nobody reads (`task_errors.rs`); a stop's hooks
    /// hold it too.
    pub(crate) unread: Arc<crate::task_errors::Unread>,
}

impl std::fmt::Debug for TaskHandle<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Task({})", self.id)
    }
}

/// The program's hold on a task, which a `Value::Task` and its copies
/// share. The frame that spawned it and the task's thread hold the
/// `TaskHandle` itself.
#[derive(Debug)]
pub struct TaskRef<'a>(pub(crate) Arc<TaskHandle<'a>>);

impl<'a> std::ops::Deref for TaskRef<'a> {
    type Target = Arc<TaskHandle<'a>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// When the program lets go of a task, it can no longer wait for it, so
/// a value the task gave goes now: at the end of the block that held the
/// `Task`, as one value with the copies `.wait()` gave (spec 9.1, 6.1).
/// An error stays, for the join to print if nobody read it. A task still
/// running hands its value over later, and that goes with the handle.
impl Drop for TaskRef<'_> {
    fn drop(&mut self) {
        let mut result = self.0.result.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(Baton(Ok(v))) = result.as_mut() {
            *v = Value::Unit;
        }
    }
}

/// A frame's variables and its `self`.
type Given<'a> = (crate::vars::Vars<'a>, Option<Value<'a>>);

/// A copy of a task's result, to give to whoever waits for it.
pub(crate) fn copy<'a>(r: &Eval<'a>) -> Eval<'a> {
    match r {
        Ok(v) => Ok(v.clone()),
        Err(f) => Err(copy_flow(f)),
    }
}

pub(crate) fn copy_flow<'a>(f: &Flow<'a>) -> Flow<'a> {
    match f {
        Flow::Return(v) => Flow::Return(v.clone()),
        Flow::Break(l) => Flow::Break(l.clone()),
        Flow::Continue(l) => Flow::Continue(l.clone()),
        Flow::Fail(v) => Flow::Fail(v.clone()),
        Flow::Panic(m, s) => Flow::Panic(m.clone(), *s),
        Flow::Exit(c) => Flow::Exit(*c),
        Flow::Cancelled => Flow::Cancelled,
    }
}

impl<'a> Interp<'a> {
    /// `spawn x` (spec 9.1): a new task that will evaluate `x`, once the
    /// parts of its call are worked out here.
    pub(crate) fn spawn(&mut self, x: &'a Expr) -> Eval<'a> {
        let held = self.spawn_parts(x)?;
        self.spawn_work(Work::Expr(x, held), x.span)
    }

    /// The parts of spawned call `x` that are worked out before its task
    /// starts (spec 9.1, found by the checker), in the order they are
    /// written: the value a method is called on or the function worked
    /// out from an expression, then the arguments.
    fn spawn_parts(&mut self, x: &'a Expr) -> Result<Held<'a>, Flow<'a>> {
        let kavach_ast::ExprKind::Call { callee, args, .. } = &x.kind else {
            return Ok(Vec::new());
        };
        // The value before the dot, or a function worked out from an
        // expression; the checker leaves out a plain name.
        let receiver = match &callee.kind {
            kavach_ast::ExprKind::Field { base, .. } => Some(&**base),
            _ => Some(&**callee),
        };
        // A part of this task's own spawned call, not yet used, is no part
        // of this one.
        let outer = std::mem::take(&mut self.held);
        let mut held = Vec::new();
        let mut found = Ok(());
        for p in receiver.into_iter().chain(args.iter().map(|a| &a.value)) {
            let span = (p.span.start, p.span.end);
            if !self.c.spawn_parts.contains(&span) {
                continue;
            }
            match self.eval(p) {
                Ok(v) => held.push((span, v)),
                Err(f) => {
                    found = Err(f);
                    break;
                }
            }
        }
        self.held = outer;
        found.map(|()| held)
    }

    /// A part of a spawned call worked out before its task started.
    pub(crate) fn take_held(&mut self, e: &Expr) -> Option<Value<'a>> {
        let span = (e.span.start, e.span.end);
        let i = self.held.iter().position(|(s, _)| *s == span)?;
        Some(self.held.swap_remove(i).1)
    }

    /// A new task that will run `work`.
    pub(crate) fn spawn_work(&mut self, work: Work<'a>, span: Span) -> Eval<'a> {
        // A build with no threads to run it on (decision 0170).
        self.refuse_tasks(span)?;
        let (path, line) = self.c.shown_location(span.start);
        let at = format!("{path}:{line}");
        let event = match &work {
            Work::Replay(r) => Some(r.event()),
            _ => None,
        };
        let Some(tasks) = self.tasks.clone() else {
            // No scheduler: the task runs at once.
            let result = self.run_work(work);
            let handle = TaskHandle {
                id: 0,
                result: Mutex::new(Some(Baton(result))),
                unread: Arc::new(crate::task_errors::Unread {
                    at,
                    event,
                    ..Default::default()
                }),
            };
            return Ok(Value::Task(Arc::new(TaskRef(Arc::new(handle)))));
        };
        let id = tasks.sched.add();
        tasks.sched.share_limit(self.task, id);
        let frame = self.frames.last_mut().expect("a frame");
        let returned = Arc::clone(frame.returned.get_or_insert_with(Default::default));
        let handle = Arc::new(TaskHandle {
            id,
            result: Mutex::new(None),
            unread: Arc::new(crate::task_errors::Unread {
                at,
                event,
                sink: Some((Arc::clone(&tasks.err), tasks.live)),
                returned: Some(returned),
                ..Default::default()
            }),
        });
        let child = self.child(tasks.clone(), id, &work);
        let job = Baton((child, Arc::clone(&handle), work));
        let start: Job<'a> = Box::new(move || {
            let (child, handle, work) = job.into_inner();
            child.run_task(work, span, handle);
        });
        if tasks.spawner.send(start).is_err() {
            return Err(self.panic("the program is ending", span));
        }
        let frame = self.frames.last_mut().expect("a frame");
        // A loop that never returns (a server's) would keep every task it
        // spawned: finished ones are let go of as the list grows. The join
        // skips finished tasks anyway, and a handle the program holds
        // still has the result.
        if frame.spawned.len() >= 64 && frame.spawned.len().is_power_of_two() {
            frame.spawned.retain(|t| !tasks.sched.is_done(t.id));
        }
        frame.spawned.push(Arc::clone(&handle));
        Ok(Value::Task(Arc::new(TaskRef(handle))))
    }

    /// The variables and `self` a task doing `work` is given of the frame
    /// that spawns it: those a spawned call or block uses, past the parts
    /// worked out before, as native code gives it (spec 9.5). With more, a
    /// `Drop` value of the spawner's would live until its task ended. A
    /// round of a loop is given all, as its loop waits for it.
    fn given(&mut self, work: &Work<'a>) -> Given<'a> {
        let (x, held) = match work {
            Work::Expr(x, held) => (*x, held),
            Work::Round(..) => {
                let top = self.frames.last().expect("a frame");
                return (top.vars.clone(), top.self_value.clone());
            }
            _ => return Given::default(),
        };
        let before: Vec<(u32, u32)> = held.iter().map(|(at, _)| *at).collect();
        let used = self.uses_in(x, &before);
        let uses_self = kavach_checker::mentions_self(self.text(x.span));
        let top = self.frames.last().expect("a frame");
        let vars = (used.iter())
            .filter_map(|d| Some((*d, top.vars.get(d)?.clone())))
            .collect();
        (vars, top.self_value.clone().filter(|_| uses_self))
    }

    /// The interpreter task `id` runs `work` in: the program's tables, and
    /// a frame with what it is given of the one that spawned it.
    fn child(&mut self, tasks: Tasks<'a>, id: TaskId, work: &Work<'a>) -> Interp<'a> {
        let (vars, self_value) = self.given(work);
        let top = self.frames.last().expect("a frame");
        let frame = Frame {
            vars,
            self_value,
            its: top.its.clone(),
            spawned: Vec::new(),
            returned: None,
            generics: top.generics.clone(),
            site: None,
        };
        Interp {
            c: self.c,
            tables: self.tables.clone(),
            decl: self.decl.clone(),
            fns: self.fns.clone(),
            records: self.records.clone(),
            unions: self.unions.clone(),
            agents: self.agents.clone(),
            capabilities: self.capabilities.clone(),
            // A task keeps the agent of the handler that spawned it.
            running: self.running.clone(),
            calls: self.calls.clone(),
            // What a call's implementation spawns isn't the event's.
            place: match self.calls.is_empty() {
                true => self.place.spawn(),
                false => self.place.clone(),
            },
            totals: None,
            handles: self.handles.clone(),
            dry_run: self.dry_run,
            // A task a test spawns can't change the machine either.
            no_changes: self.no_changes,
            shows_values: self.shows_values,
            dry_calls: 0,
            log: self.log.clone(),
            methods: self.methods.clone(),
            ext_methods: self.ext_methods.clone(),
            consts: self.consts.clone(),
            consts_busy: Default::default(),
            frames: vec![frame],
            result: Vec::new(),
            invariant_of: Vec::new(),
            emptying: false,
            read_places: Vec::new(),
            held_receiver: None,
            panic_trail: Default::default(),
            out: String::new(),
            err: String::new(),
            steps: self.steps,
            step_limit: self.step_limit,
            std_modules: self.std_modules.clone(),
            args: self.args.clone(),
            entry: None,
            // A `test` block's scripts are its tasks' too (spec 11.8).
            ai_script: self.ai_script.clone(),
            native_script: Default::default(),
            approval_script: self.approval_script.clone(),
            // A call in a task is the scenario's too (spec 11.6).
            scene: self.scene.clone(),
            testing: self.testing,
            fake_ai: self.fake_ai,
            tasks: Some(tasks),
            task: id,
            fs_scopes: kavach_runtime_core::fs_scope::inherited(&self.fs_scopes),
            provided: self.provided.clone(),
            test_impls: self.test_impls.clone(),
            lambda_uses: self.lambda_uses.clone(),
            gen_rng: crate::testing::values::Rng::new(0),
            // Under `kavach test`, a `Random` fake of its own, seeded with
            // this task's next bits, as native code seeds it (spec 11.5).
            random: self
                .random
                .as_mut()
                .map(|r| crate::testing::values::Rng::new(r.next())),
            inout_out: Vec::new(),
            round_slots: Vec::new(),
            checked_ctor: None,
            next_generics: None,
            filled: self.filled.clone(),
            case: self.case,
            leaving: false,
            fake: self.fake.clone(),
            frozen: self.frozen.clone(),
            reached_c: false,
            cleaning: false,
            drops: std::rc::Rc::clone(&self.drops),
            drop_types: self.drop_types.clone(),
            shells: Default::default(),
            block_lets: Vec::new(),
            drop_floor: 0,
            // A task spawned in a handler makes its calls for the event.
            events: self.events.clone(),
            // A task runs the code it started with (spec 10.5).
            hot: None,
            plugin_ask: None,
            watch_nan: self.watch_nan,
            held: Vec::new(),
            spare_args: Vec::new(),
            spare_values: Vec::new(),
            spare_vars: Vec::new(),
            spare_lets: Vec::new(),
            lent: Vec::new(),
        }
    }

    /// Moves what this task printed into the program's output: onto the
    /// terminal when it is shown live.
    pub(crate) fn flush(&mut self) {
        let Some(tasks) = &self.tasks else { return };
        if tasks.live {
            use std::io::Write;
            let _ = std::io::stdout().write_all(std::mem::take(&mut self.out).as_bytes());
            let _ = std::io::stdout().flush();
            let _ = std::io::stderr().write_all(std::mem::take(&mut self.err).as_bytes());
            return;
        }
        let mut out = tasks.out.lock().unwrap_or_else(|e| e.into_inner());
        out.push_str(&std::mem::take(&mut self.out));
        let mut err = tasks.err.lock().unwrap_or_else(|e| e.into_inner());
        err.push_str(&std::mem::take(&mut self.err));
    }
}
