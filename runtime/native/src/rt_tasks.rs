// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tasks in native code (spec 9, decisions 0020 and 0048). They take
//! turns through the scheduler the interpreter uses too
//! (`kavach_runtime_core::tasks`), so both run tasks in the same order.
//!
//! A task spawned on the main task's thread is a coroutine on that
//! thread (`rt_coroutines.rs`): passing the turn switches stacks. A task
//! spawned elsewhere (a library call's thread, decision 0035) is a thread
//! of its own, and the turn passes through a mutex, which orders memory
//! between the threads. Only the task holding the turn runs, so
//! reference counts, the allocation pool and `kv_stack_limit` need no
//! atomics; the stack limit is set again whenever a task's turn comes.
//!
//! Off the main thread, in a program built by `kavach build`
//! (`rt::parallel`), a new task gets a copy of its values (`send.rs`)
//! and runs ahead: its thread starts computing at once, on its copies,
//! and waits for its turn only before its first effect another task
//! could see (`turn`): printing, a panic, files, channels, spawning,
//! waiting, ending.
//!
//! `spawn` hands the runtime a closure around the task's *thunk*
//! (`compiler/lower/src/lower_tasks.rs`), which runs the task and hands its
//! value or error back through `TaskDone` or `TaskFail`.

use crate::heap::{Data, alloc, release, retain};
use crate::rt::{panic_with, type_of};
use crate::rt_task_joins::{join, let_go_of_finished, owner_flag};
use crate::shapes::shape;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::tasks::{Scheduler, TaskId};
use std::cell::{Cell, RefCell};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

pub use crate::rt_waits::{cancelling, me, note_cancel, refuse_if_held, sleep_until, wait_outside};
use crate::rt_waits::{limited, wait};
pub(crate) use crate::rt_waits::{park, resumed, unpark};
/// This thread's stack limit, also for `kv_stack_limit` at its turn.
pub use kavach_runtime_core::walks::LIMIT;

/// What a `Task` object holds: the task, and once it has ended, its
/// value and its error (one of them 0).
pub struct TaskObj {
    pub(crate) id: TaskId,
    /// What shows its error, if it fails: held here, so that freeing
    /// objects links no printing into a program that makes no task.
    pub(crate) show: fn(i64) -> String,
    pub(crate) result: Cell<Option<(u64, i64)>>,
    /// A `.wait()` read the result (atomic: waiters on several cores may
    /// set it at once); the task was cancelled (so its error is none);
    /// `cancel()` was called before it ended (so `.wait()` fails, spec
    /// 9.6); the line it was spawned at: for an error nobody reads.
    pub(crate) read: std::sync::atomic::AtomicBool,
    pub(crate) quiet: Cell<bool>,
    pub(crate) called_off: std::sync::atomic::AtomicBool,
    pub(crate) line: i32,
    /// The event it runs again after a restart: `event #17 of request`.
    pub(crate) event: std::cell::RefCell<Option<String>>,
    /// Its error's text in plain form, kept on its thread when it failed:
    /// a stop's hooks show it without the error, which another thread may
    /// free meanwhile (`rt_task_errors::show_ended`).
    pub(crate) text: OnceLock<String>,
    /// How many of the program's objects share this cell: one, and one
    /// more for each copy sent to another thread. The runtime's own
    /// (tagged [`RUNTIME`]) aren't counted. When the last goes, the value
    /// the task gave goes with it (`rt_task_errors::let_go`).
    pub(crate) handles: std::sync::atomic::AtomicUsize,
    /// Set when the function that spawned it returns (spec 9.2): a
    /// `Task` handed out of it was cancelled then, so `.wait()` fails
    /// (9.6), unless a `.wait()` had already got its result.
    pub(crate) returned: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// Whether the first `.wait()` after it ended failed for that reason:
    /// every later one, on any thread, does as the first did.
    pub(crate) refused: OnceLock<bool>,
}

/// The tag of the runtime's own objects around a task's cell: the one
/// the join of the function that spawned it and the task itself hold.
pub(crate) const RUNTIME: u32 = 1;

pub(crate) static SCHED: OnceLock<Arc<Scheduler>> = OnceLock::new();

pub(crate) fn sched() -> &'static Arc<Scheduler> {
    SCHED.get_or_init(Scheduler::new)
}

thread_local! {
    /// The task this thread runs: 0 is `main`.
    pub static ME: Cell<TaskId> = const { Cell::new(0) };
    /// The `Task` object of this thread's task (0 for `main`).
    pub(crate) static TASK: Cell<i64> = const { Cell::new(0) };
    /// The task is cancelled and on its way out (spec 9.6): a wait ended
    /// because of it, and generated code returns from each function
    /// until the task's thunk (`compiler/passes/src/cancel.rs`).
    pub(crate) static CANCELLING: Cell<bool> = const { Cell::new(false) };
    /// The panic of a `drop` the cancelled task ran on its way out
    /// (`clean_up`): the task then ends as one that panicked.
    pub(crate) static DROP_PANIC: Cell<DropPanic> = const { Cell::new(None) };
    /// Whether this thread holds its task's turn: false while a task runs
    /// ahead, before its first visible effect.
    pub(crate) static HAS_TURN: Cell<bool> = const { Cell::new(true) };
    /// The tasks this task spawned that no join has waited for yet
    /// (each holds a reference to the runtime's own object).
    pub(crate) static SPAWNED: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
    /// The results of the sends to agents running now, innermost last
    /// (`rt_events.rs`): an event's thunk hands its value or error here.
    pub(crate) static EVENTS: RefCell<Vec<Option<(u64, i64)>>> = const { RefCell::new(Vec::new()) };
    /// The marks of the functions running on this task that spawn tasks,
    /// innermost last: `SPAWNED` from the last one on is that function's.
    pub(crate) static MARKS: RefCell<Vec<crate::rt_task_joins::Mark>> = const { RefCell::new(Vec::new()) };
}

/// A caught panic, as `std::thread::Result` has it.
pub(crate) type DropPanic = Option<Box<dyn std::any::Any + Send>>;

/// This thread's task is `me` (a worker's placeholder, `rt_workers.rs`).
pub(crate) fn set_me(me: TaskId) {
    ME.set(me);
    HAS_TURN.set(true);
}

/// The scheduler, for the coroutines' host (`rt_coroutines.rs`).
pub(crate) fn scheduler() -> &'static Arc<Scheduler> {
    sched()
}

/// Before an effect other tasks could see: a task running ahead waits
/// for its turn, so effects happen in the order of turns (spec 9.7).
pub fn turn() {
    crate::lib_calls::turn();
    if !HAS_TURN.get() {
        let _ = sched().begin(ME.get());
        HAS_TURN.set(true);
    }
}

/// A time limit on a wait (`.timeout`, spec 9.6): when it ends, and the
/// milliseconds it was given (for the error).
pub(crate) type Limit = Option<(Instant, i64)>;

/// The limit of `ms` milliseconds from now. In a durable handler its end
/// is journaled, so after a restart it ends when it would have (spec 8.5,
/// decision 0062).
pub(crate) fn limit(ms: i64, line: i32) -> Limit {
    let ms = ms.max(0);
    let left = crate::rt_std::journaled_wait("time.timeout", ms, line);
    Some((Instant::now() + std::time::Duration::from_millis(left), ms))
}

/// The task ops (all operands owned). `code` is the result type.
pub fn task_op(op: RtOp, a: i64, b: i64, code: i64, line: i32) -> i64 {
    // A function's start or a loop's round (`stop_points.rs`): one read
    // of a flag unless some task was cancelled with `cancel()`.
    if op == RtOp::TaskStopPoint {
        let stop = kavach_runtime_core::tasks::any_stop_now()
            && SCHED.get().is_some_and(|s| s.must_stop(ME.get()));
        if stop {
            CANCELLING.set(true);
        }
        return i64::from(stop);
    }
    if !matches!(op, RtOp::TaskMark | RtOp::TaskCancelling) {
        turn();
    }
    match op {
        RtOp::TaskSpawn => spawn(a, b, code, line),
        // First of all, in a program that reaches a `spawn cores`
        // (`lower_drops.rs`): the scheduler gets a worker per core. Here,
        // not in `sched`, so a program without it doesn't link the workers
        // (decision 0024).
        RtOp::TaskParallel => {
            let workers = crate::rt_workers::count();
            if workers > 1 && SCHED.set(Scheduler::with_workers(workers)).is_ok() {
                crate::rt_workers::start(sched());
            }
            0
        }
        // After each call that can wait: what the call held drops before
        // what this function holds (spec 6.1).
        RtOp::TaskCancelling => {
            let cancelling = CANCELLING.get();
            if cancelling {
                clean_up();
            }
            i64::from(cancelling)
        }
        RtOp::TaskCancel => crate::rt_task_errors::cancel(a),
        // `spawn … within b` (9.6): task `a`, given back, stops once `b`
        // milliseconds have passed.
        RtOp::TaskWithin => {
            sched().set_within(task_of(a).0, b);
            a
        }
        RtOp::TaskWait | RtOp::TaskWaitFor => {
            let (id, value_ty) = task_of(a);
            let waited = match op {
                RtOp::TaskWaitFor => limited(b, line, |l| wait(id, l, line)),
                _ => Some(wait(id, None, line)),
            };
            if waited != Some(true) {
                release(a);
                return 0;
            }
            let result = crate::rt_task_errors::taken(a, value_ty, line);
            release(a);
            result
        }
        RtOp::TaskMark => {
            let mark = SPAWNED.with(|s| s.borrow().len());
            MARKS.with(|m| m.borrow_mut().push((mark, None)));
            mark as i64
        }
        // Waiting is in `turn` order, and copies share the task's cell.
        RtOp::TaskJoin => {
            // What the function held drops before its tasks end; a
            // cancelled one's `drop`s still wait (`passes/src/cancel.rs`).
            let cancelling = CANCELLING.get();
            if cancelling {
                clean_up();
            } else {
                crate::rc::run_waiting_drops();
            }
            let owner = MARKS.with(|m| m.borrow_mut().pop()).and_then(|(_, o)| o);
            join(a.max(0) as usize, b == 0 || cancelling, line);
            // The function returned: a task it handed out was cancelled
            // (spec 9.2, 9.6). An arena's end (`b` 1) is no return.
            if let Some(owner) = owner.filter(|_| b == 0) {
                owner.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            0
        }
        RtOp::TaskDone | RtOp::TaskFail => {
            let task = TASK.get();
            let pair = if op == RtOp::TaskDone {
                (a as u64, 0)
            } else {
                (0, a)
            };
            // The thunk of a send to an agent gives its sender the result.
            let event = EVENTS.with(|e| e.borrow_mut().last_mut().map(|r| *r = Some(pair)));
            if event.is_some() {
                return 0;
            }
            if task != 0 {
                with_task(task, |t| t.result.set(Some(pair)));
                if op == RtOp::TaskFail {
                    crate::rt_task_errors::note_failed(task);
                }
            }
            0
        }
        _ => {
            let _ = code;
            0
        }
    }
}

/// A new task running `closure` (owned), as a `Task` of type `code`.
/// How a task runs (spec 9.8, decision 0069): the second operand of
/// `TaskSpawn`.
const THREAD: i64 = 1;
const CORES: i64 = 2;

/// A coroutine task running closure `closure`: an event run again after
/// a restart (`rt_replays.rs`).
pub(crate) fn spawn_task(closure: i64, code: i64, line: i32) -> i64 {
    spawn(closure, 0, code, line)
}

/// The scheduler's id of task object `task`.
pub(crate) fn task_id(task: i64) -> TaskId {
    task_of(task).0
}

fn spawn(closure: i64, kind: i64, code: i64, line: i32) -> i64 {
    let s = sched();
    // A coroutine when it can be one: on the host, unless it asked for a
    // thread of its own.
    let host = kind != THREAD && crate::rt_coroutines::on_host();
    // `spawn cores`, with a worker per core (decision 0049): the next
    // worker in turn.
    let away = (kind == CORES && s.workers() > 1 && host)
        .then(|| crate::rt_workers::place(s.workers()))
        .filter(|w| *w != s.worker_of(ME.get()));
    // A task that runs ahead gets its own copy of everything its closure
    // holds, so the two threads share no object, as does a task on
    // another worker. On the host, a task is a coroutine instead.
    let ahead = away.is_none() && crate::rt::parallel() && !host;
    let closure = if ahead || away.is_some() {
        let copied = crate::send::copy(closure as u64, crate::heap::obj(closure).ty());
        release(closure);
        copied as i64
    } else {
        closure
    };
    // Addresses can cross threads; the objects behind them are only used
    // by the thread holding the turn, or by a task running ahead on its
    // own copies.
    let closure = closure as usize;
    // A task keeps the folders file access is kept inside (spec 8.1),
    // and the provided values (3.12), copied for another thread.
    let scopes = crate::rt_scopes::inherited(ahead || away.is_some());
    // And runs inside the agent running where it was spawned (spec 8.3).
    let agent = crate::rt_inside::inherited(ahead || away.is_some());
    let ty = type_of(code);
    let returned = owner_flag();
    // The program's task object; the runtime's own, which the join of
    // the function that spawned it holds, so the program's objects alone
    // say when it lets go of the task (spec 9.1); and the task's own
    // reference: on another worker, a copy around the same cell, so no
    // thread shares an object.
    let objects = move |id: TaskId| -> (i64, i64, i64) {
        let cell = Arc::new(TaskObj {
            id,
            result: Cell::new(None),
            read: std::sync::atomic::AtomicBool::new(false),
            quiet: Cell::new(false),
            called_off: std::sync::atomic::AtomicBool::new(false),
            line,
            event: std::cell::RefCell::new(None),
            text: OnceLock::new(),
            show: crate::display::show_error,
            handles: std::sync::atomic::AtomicUsize::new(1),
            returned: returned.clone(),
            refused: OnceLock::new(),
        });
        let task = alloc(ty, Data::Task(Arc::clone(&cell)));
        let ours = crate::heap::new_obj(ty, RUNTIME, Vec::new(), Data::Task(cell));
        let theirs = if away.is_some() {
            crate::send::copy(ours as u64, ty) as i64
        } else {
            retain(ours);
            ours
        };
        (task, ours, theirs)
    };
    let body = move |id: TaskId, theirs: i64| {
        let object = theirs as usize;
        move || {
            crate::rt_scopes::set_scopes(scopes);
            crate::rt_inside::inherit(agent);
            run(id, closure as i64, object as i64, ahead)
        }
    };
    if let Some(worker) = away {
        let mut ours = 0;
        let task = crate::rt_workers::send_to(s, worker, |id| {
            let (task, kept, theirs) = objects(id);
            ours = kept;
            (task, Box::new(body(id, theirs)))
        });
        let_go_of_finished();
        SPAWNED.with(|s| s.borrow_mut().push(ours));
        return task;
    }
    let id = s.add_on(s.worker_of(ME.get()));
    s.share_limit(ME.get(), id);
    let (task, ours, theirs) = objects(id);
    let_go_of_finished();
    SPAWNED.with(|s| s.borrow_mut().push(ours));
    let body = body(id, theirs);
    // A coroutine on the host (decision 0048); a thread elsewhere (a
    // library call's thread, a task running ahead).
    let started = if !ahead && host {
        crate::rt_coroutines::start(id, body)
    } else {
        std::thread::Builder::new()
            .stack_size(crate::STACK_SIZE)
            .spawn(body)
            .is_ok()
    };
    if !started {
        panic_with("can't start the task", 0);
    }
    task
}

/// The thread of task `id`: runs the thunk of `closure` when its turn
/// comes.
fn run(id: TaskId, closure: i64, task: i64, ahead: bool) {
    let s = sched();
    ME.set(id);
    HAS_TURN.set(!ahead);
    if ahead || s.begin(id).is_ok() {
        TASK.set(task);
        crate::rt::set_stack_limit(crate::STACK_SIZE);
        crate::rt::call_line(0);
        // SAFETY: the code generator compiled a task's thunk as
        // `fn(closure)`. The thunk borrows the closure
        // (`kavach_kir::borrows`), which is let go of after.
        let thunk: extern "C-unwind" fn(i64) = unsafe { crate::shapes::closure_fn(closure) };
        // A panic stops only this task (spec 9.1, decision 0065): it
        // unwinds to here, and `.wait()` gets it as an error.
        // Its list of calls ends here too (spec 5.6).
        let here = 0u8;
        crate::call_places::start_at(&here, false);
        // One that stopped at its time limit before a crash stays so
        // (spec 8.5).
        let journaled = crate::rt_std::JOURNALED.get();
        let before = journaled.and_then(|j| (j.stopped_at)());
        let ran = match before {
            None => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| thunk(closure))),
            Some(ms) => {
                s.out_of_time_at(id, ms);
                CANCELLING.set(true);
                Ok(())
            }
        };
        release(closure);
        // What it held is let go of, and the `drop`s run now. One that
        // panics, in a task that didn't, is the task's panic.
        let ran = ran.and_then(|()| {
            if CANCELLING.get() {
                clean_up();
                return DROP_PANIC.take().map_or(Ok(()), Err);
            }
            let drops = std::panic::AssertUnwindSafe(crate::rc::run_waiting_drops);
            std::panic::catch_unwind(drops)
        });
        if let Err(payload) = ran {
            crate::rt_task_errors::panicked(task, payload);
            s.cleaning_up(id, true);
            crate::rt_task_errors::drops_after_panic();
            s.cleaning_up(id, false);
        }
        // The thunk's body joined its own tasks; nothing is left.
        turn();
        join(0, true, 0);
        if CANCELLING.get()
            && before.is_none()
            && let (Some(j), Some(ms)) = (journaled, s.timed_out(id))
        {
            (j.stops_at)(ms, 0);
        }
        crate::rt_inside::leave();
        // Its provided values are let go of while the runtime still runs.
        crate::rt_scopes::set_scopes(Vec::new());
        if CANCELLING.replace(false) {
            crate::rt_task_errors::cancelled(task);
        }
        release(task);
        // A thread of its own lets go of the constants it kept (spec
        // 1.13) while it holds the turn; a host keeps them for its other
        // tasks.
        if !crate::rt_coroutines::is_host() {
            crate::rt_consts::forget_thread();
        }
    }
    crate::heap::flush_live();
    s.end(id);
}

/// The running task is cancelled and on its way out: the `drop`s waiting
/// now run, whole, as no cancel or time limit stops them (spec 9.6). One
/// that panics leaves the others to run, and its panic for the task's end
/// (`DROP_PANIC`): the first one's, as a panic stops a task only once.
fn clean_up() {
    let s = sched();
    let me = ME.get();
    CANCELLING.set(false);
    s.cleaning_up(me, true);
    while let Err(payload) = std::panic::catch_unwind(crate::rc::run_waiting_drops) {
        let first = DROP_PANIC.take().unwrap_or(payload);
        DROP_PANIC.set(Some(first));
    }
    s.cleaning_up(me, false);
    CANCELLING.set(true);
}

pub(crate) fn with_task<R>(task: i64, f: impl FnOnce(&TaskObj) -> R) -> R {
    match &*crate::heap::data(task).borrow() {
        Data::Task(t) => f(t),
        _ => unreachable!("a task object"),
    }
}

/// The task's id and value type.
pub(crate) fn task_of(task: i64) -> (TaskId, Type) {
    let value_ty = match shape(crate::heap::obj(task).ty()) {
        Shape::Task(t) => *t,
        _ => Type::Unit,
    };
    (with_task(task, |t| t.id), value_ty)
}

pub(crate) fn data_of(task: i64) -> Option<(u64, i64)> {
    with_task(task, |t| t.result.get())
}

// The group's runtime entry (`RtOp::entry`, decision 0024).
crate::rt_data::entry!(kv_rt_tasks, |op, a, b, c, code, line| {
    if crate::rt_channels::is_chan_op(op) {
        crate::rt_channels::chan_op(op, a, b, c, code, line)
    } else {
        task_op(op, a, b, code, line)
    }
});
