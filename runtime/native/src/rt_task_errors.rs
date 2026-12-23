// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What an ended task leaves for whoever waits for it, when it didn't end
//! with its value: the error of a task that was cancelled or panicked
//! (spec 9.6, 9.1). A value it gave goes when the program lets go of the
//! task, with the block that held it (9.1), not at the join of the
//! function that spawned it. And an error nobody reads is not lost
//! (decision 0075): a task that failed and whose error no `.wait()` read
//! prints it, with where it was spawned, when it is freed, or when the
//! program ends, since objects still held then aren't freed one by one.
//! On a stop, it prints the text the error had when its task failed,
//! kept then (spec 9.1).
//! An event run again after a restart was spawned by no line of the
//! program: its error says which event it is (spec 8.6).

use crate::heap::Data;
use crate::rt_tasks::TaskObj;
use kavach_runtime_core::tasks::Scheduler;
use std::sync::atomic::Ordering;

/// Tasks that failed, for the errors nobody reads by the program's end.
static FAILED: std::sync::Mutex<Vec<std::sync::Weak<TaskObj>>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn note_failed(task: i64) {
    static AT_EXIT: std::sync::Once = std::sync::Once::new();
    AT_EXIT.call_once(|| crate::rt_end::at_exit(unread_at_exit));
    if let Data::Task(t) = &*crate::heap::data(task).borrow() {
        keep_text(t);
        let mut failed = FAILED.lock().unwrap_or_else(|e| e.into_inner());
        failed.retain(|w| w.strong_count() > 0);
        failed.push(std::sync::Arc::downgrade(t));
    }
}

/// Keeps the text of task `t`'s error, in its plain form, on the task's
/// own thread as it fails. A stop's hooks show this text: they can't read
/// the error itself, which another thread letting go of the task's last
/// copy (`free_task`) may free meanwhile, and they run no `Display`
/// closure, as the program's code may need what the stop let go of.
fn keep_text(t: &TaskObj) {
    if let Some((_, error)) = t.result.get()
        && error != 0
    {
        let text = crate::rt_display::without_own_forms(|| (t.show)(error));
        let _ = t.text.set(text);
    }
}

/// The program ends: the objects still held aren't freed one by one, so
/// the errors nobody read are printed here. Unless `main` returned, other
/// threads may still run the program's code, and this may be a stop
/// signal's thread: the errors show as the text kept when their tasks
/// failed (`keep_text`).
fn unread_at_exit() {
    let failed = std::mem::take(&mut *FAILED.lock().unwrap_or_else(|e| e.into_inner()));
    show_ended(&failed, crate::rt_tasks::sched());
}

/// Shows the unread errors of the `failed` tasks that `s` says have
/// ended. A task that failed but hasn't ended may still replace its error
/// on its own thread, when it is cancelled or panics on its way out, and
/// free the old one; its cell is read only after `is_done` saw it end
/// under the scheduler's lock, which orders its writes before the reads
/// (the `TaskObj` argument in `send.rs`). After `main` returned, every
/// task has ended; on a stop, one still ending shows nothing.
fn show_ended(failed: &[std::sync::Weak<TaskObj>], s: &Scheduler) {
    let main_returned = crate::rt_end::after_main();
    for t in failed.iter().filter_map(std::sync::Weak::upgrade) {
        if !s.is_done(t.id) {
            continue;
        }
        if main_returned {
            unread(&t);
        } else if let Some(text) = kept(&t) {
            say(&t, text);
        }
    }
}

/// Prints task `t`'s error if it failed and nobody read it (spec 9.1,
/// decision 0075), once.
pub(crate) fn unread(t: &TaskObj) {
    let Some((_, error)) = t.result.get() else {
        return;
    };
    let was_read = t.read.swap(true, Ordering::Relaxed);
    if error != 0 && !was_read && !t.quiet.get() {
        say(t, &(t.show)(error));
    }
}

/// The text kept for task `t`'s error (`keep_text`), if it failed and
/// nobody read it, once.
fn kept(t: &TaskObj) -> Option<&str> {
    let text = t.text.get()?;
    let was_read = t.read.swap(true, Ordering::Relaxed);
    (!was_read && !t.quiet.get()).then_some(text.as_str())
}

/// Prints `shown`, task `t`'s error that nobody read, with where it was
/// spawned or which event it runs again.
fn say(t: &TaskObj, shown: &str) {
    if let Some(event) = &*t.event.borrow() {
        eprintln!("error in an event run again after a restart: {event}: {shown}");
        return;
    }
    let (path, line) = crate::rt::location(t.line);
    eprintln!("error in a task nobody waited for: {shown} (spawned at {path}:{line})");
}

/// What `.wait()` gives once task object `task` (borrowed), of value type
/// `value_ty`, has ended: its value (owned), or 0 with its error set.
pub(crate) fn taken(task: i64, value_ty: kavach_kir::Type, line: i32) -> i64 {
    // Cancelled before it ended, or handed out of the function that
    // spawned it, which cancelled it as it returned (spec 9.2), unless a
    // `.wait()` already got its result (9.1): its value is not given (9.6).
    let off = crate::rt_tasks::with_task(task, |t| {
        t.read.store(true, Ordering::Relaxed);
        // A `Tasks` took it over (spec 9.2): its function returning
        // cancelled nothing.
        let returned = || {
            !t.adopted.load(Ordering::Relaxed)
                && (t.returned.as_ref()).is_some_and(|r| r.load(Ordering::Relaxed))
        };
        let refused = *t.refused.get_or_init(returned);
        if t.called_off.load(Ordering::Relaxed) {
            return Some("the task was cancelled");
        }
        refused.then_some(kavach_runtime_core::tasks::RETURNED)
    });
    if let Some(why) = off {
        let text = crate::heap::first_of(&kavach_kir::Shape::Str);
        let error = crate::shapes::new_text(why, text);
        crate::rt_errors::set_error(error);
        return 0;
    }
    // When copies of the task may be on other cores, each waiter gets a
    // copy of the result, as from a `Shared` (`send.rs`): two waiters
    // holding the result itself would change its count at once. With one
    // copy of the task left, only this thread can reach it: the task has
    // ended, so its own copy is gone, and the join's is on this thread.
    let many = kavach_runtime_core::tasks::many_workers()
        && crate::rt_tasks::with_task(task, |t| t.handles.load(Ordering::Acquire)) > 1;
    let held = |p: i64, ty| {
        if many {
            crate::send::copy(p as u64, ty) as i64
        } else {
            crate::heap::retain(p);
            p
        }
    };
    match crate::rt_tasks::data_of(task) {
        Some((value, 0)) if value_ty.is_ref() && value != 0 => held(value as i64, value_ty),
        Some((value, 0)) => value as i64,
        Some((_, error)) => {
            crate::rt_errors::set_error(held(error, crate::heap::obj(error).ty()));
            0
        }
        None => crate::rt::panic_with("the task has no result", line),
    }
}

/// Releases what a `Task` object holds, when it is freed. An error nobody
/// read is printed then.
pub fn free_task(t: &TaskObj, value_ty: kavach_kir::Type) {
    unread(t);
    if let Some((value, error)) = t.result.get() {
        crate::heap::release_slot(value as i64, value_ty);
        crate::heap::release(error);
    }
}

/// One of the program's objects around task cell `t` is freed while the
/// runtime's own still holds the cell. When it was the last, the program
/// can no longer wait for the task, so the value the task gave goes now:
/// at the end of the block that held the `Task`, and with the copies
/// `.wait()` gave, as one value (spec 9.1, 6.1). An error stays, for the
/// join to print if nobody read it. A task still running hands its value
/// over later, and that goes with the cell.
pub(crate) fn let_go(t: &TaskObj, value_ty: kavach_kir::Type) {
    if t.handles.fetch_sub(1, Ordering::AcqRel) != 1 || !value_ty.is_ref() {
        return;
    }
    // Read only once the scheduler saw the task end (`show_ended`).
    if !crate::rt_tasks::sched().is_done(t.id) {
        return;
    }
    if let Some((value, 0)) = t.result.get() {
        t.result.set(Some((0, 0)));
        crate::heap::release_slot(value as i64, value_ty);
    }
}

/// Whether a task panicked: in code that doesn't free what a panic's
/// frames held (Cranelift's, decision 0160), `KAVACH_CHECK_LEAKS` doesn't
/// count those values as leaks.
pub(crate) static PANICKED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Set by a built program's `main`, and for the code `run --native` makes
/// (`unwind_cleanup.rs`): its functions free their heap locals as a panic unwinds through them (decision 0160), so the leak check counts
/// what a panicking task left too.
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static kv_frees_on_panic: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Whether the leak check skips objects left after a task's panic.
pub(crate) fn leaks_after_panic() -> bool {
    PANICKED.load(std::sync::atomic::Ordering::Relaxed)
        && kv_frees_on_panic.load(std::sync::atomic::Ordering::Relaxed) == 0
}

/// After a task's or a handler's panic was caught: the `drop`s of what its
/// unwound frames held run now, before the task ends (spec 5.6). A `drop`
/// that panics then ends the program with code 101, its panic already
/// printed (decision 0160).
pub(crate) fn drops_after_panic() {
    if std::panic::catch_unwind(crate::rc::run_waiting_drops).is_err() {
        crate::rt::flush();
        crate::rt_end::run_at_exit();
        crate::rt_end::end_now(101);
    }
}

/// Whether the running code is a spawned task's, where a panic stops only
/// that task; not the main task's.
pub(crate) fn in_spawned_task() -> bool {
    crate::rt_tasks::TASK.get() != 0 || crate::rt_tasks::EVENTS.with(|e| !e.borrow().is_empty())
}

/// How many queues this thread made, and what lets go of them.
pub type GpuSums = (fn() -> i64, fn(i64));

/// The GPU sums a loop doesn't wait for (spec 15.2), for a panic: how
/// many queues this thread made so far, and letting go of the running
/// task's queues from one on. `rt_gpu/later.rs`, in the features crate,
/// sets it with the first queue, so other programs link no GPU code.
pub static GPU_SUMS: std::sync::OnceLock<GpuSums> = std::sync::OnceLock::new();

/// How many queues of GPU sums this thread has made.
pub(crate) fn gpu_queues() -> i64 {
    GPU_SUMS.get().map_or(0, |(made, _)| made())
}

/// Lets go of the running task's GPU sums under way, in the queues
/// numbered `from` on.
pub(crate) fn gpu_sums_let_go(from: i64) {
    if let Some((_, let_go)) = GPU_SUMS.get() {
        let_go(from);
    }
}

/// What a task that panicked leaves for whoever waits for it: the error
/// `panicked: … at …`, already printed when it happened. The functions it
/// unwound out of left their marks of spawned tasks; the task's end joins
/// those tasks all the same.
pub(crate) fn panicked(task: i64, payload: Box<dyn std::any::Any + Send>) {
    PANICKED.store(true, std::sync::atomic::Ordering::Relaxed);
    let why = panic_text(payload);
    crate::rt_tasks::MARKS.with(|m| m.borrow_mut().clear());
    crate::send::let_go_after_panic();
    gpu_sums_let_go(0);
    crate::rt_tasks::CANCELLING.set(false);
    let text = crate::heap::first_of(&kavach_kir::Shape::Str);
    let error = crate::shapes::new_text(&why, text);
    crate::rt_tasks::with_task(task, |t| t.quiet.set(true));
    let old = crate::rt_tasks::with_task(task, |t| t.result.replace(Some((0, error))));
    if let Some((_, e)) = old {
        crate::heap::release(e);
    }
}

/// A library call's panic, caught at its exported function (spec 10.10,
/// decision 0221): what the unwound calls held is let go of and their
/// `drop`s run, as for a task. Gives the panic's text.
pub(crate) fn lib_call_panicked(payload: Box<dyn std::any::Any + Send>) -> String {
    PANICKED.store(true, std::sync::atomic::Ordering::Relaxed);
    let why = panic_text(payload);
    crate::rt_tasks::MARKS.with(|m| m.borrow_mut().clear());
    crate::send::let_go_after_panic();
    gpu_sums_let_go(0);
    drops_after_panic();
    why
}

/// What a cancelled task leaves for whoever waits for it: an error, the
/// time limit's when its time ran out (`within`). (Its body handed over
/// a placeholder, 0, which holds nothing.)
pub(crate) fn cancelled(task: i64) {
    let text = crate::heap::first_of(&kavach_kir::Shape::Str);
    let why = crate::rt_tasks::sched()
        .timed_out(crate::rt_tasks::task_id(task))
        .map_or_else(
            || "the task was cancelled".to_string(),
            kavach_runtime_core::tasks::timed_out,
        );
    let error = crate::shapes::new_text(&why, text);
    crate::rt_tasks::with_task(task, |t| t.quiet.set(true));
    let old = crate::rt_tasks::with_task(task, |t| t.result.replace(Some((0, error))));
    if let Some((_, e)) = old {
        crate::heap::release(e);
    }
}

/// `task.cancel()` (spec 9.6): it stops at its next wait or stop point,
/// even while it computes, and `.wait()` fails from now on. A task that
/// has ended is left as it is: `.wait()` gives its result (decision 0075).
pub(crate) fn cancel(task: i64) -> i64 {
    if crate::rt_tasks::sched().cancel_now(crate::rt_tasks::task_id(task)) {
        crate::rt_tasks::with_task(task, |t| t.called_off.store(true, Ordering::Relaxed));
    }
    crate::heap::release(task);
    0
}

/// The error text of a panic's `payload`: `panicked: … at …`.
pub(crate) fn panic_text(payload: Box<dyn std::any::Any + Send>) -> String {
    match payload.downcast::<crate::rt::TaskPanic>() {
        Ok(p) => p.0,
        Err(other) => match other.downcast::<String>() {
            Ok(s) => format!("panicked: {s}"),
            Err(other) => match other.downcast::<&str>() {
                Ok(s) => format!("panicked: {s}"),
                Err(_) => "panicked".to_string(),
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::sync::atomic::AtomicBool;

    /// A task of scheduler task `id` that failed with `error`.
    fn failed(id: kavach_runtime_core::tasks::TaskId, error: i64) -> std::sync::Arc<TaskObj> {
        std::sync::Arc::new(TaskObj {
            id,
            result: Cell::new(Some((0, error))),
            read: AtomicBool::new(false),
            quiet: Cell::new(false),
            called_off: AtomicBool::new(false),
            line: 0,
            event: RefCell::new(None),
            show: crate::display::show_error,
            text: std::sync::OnceLock::new(),
            handles: std::sync::atomic::AtomicUsize::new(1),
            returned: None,
            refused: std::sync::OnceLock::new(),
            adopted: AtomicBool::new(false),
        })
    }

    /// The end's hooks show a failed task's error only once the task has
    /// ended: before that, its thread may still replace the error (a
    /// cancel or a panic after it failed) while a stop's hooks read it.
    #[test]
    fn an_unread_error_shows_only_once_its_task_ended() {
        crate::send::tests::set_shapes();
        let s = Scheduler::new();
        let id = s.add();
        let text = crate::heap::first_of(&kavach_kir::Shape::Str);
        let error = crate::shapes::new_text("boom", text);
        let t = failed(id, error);
        keep_text(&t);
        let tasks = [std::sync::Arc::downgrade(&t)];
        show_ended(&tasks, &s);
        assert!(!t.read.load(Ordering::SeqCst), "read before it ended");
        s.end(id);
        show_ended(&tasks, &s);
        assert!(t.read.load(Ordering::SeqCst), "not shown once it ended");
        crate::heap::release(error);
    }

    /// A stop's hooks show the text the error had when its task failed,
    /// without the error: another thread letting go of the task's last
    /// copy may free it while they run.
    #[test]
    fn a_stop_shows_the_text_kept_when_the_task_failed() {
        crate::send::tests::set_shapes();
        let text = crate::heap::first_of(&kavach_kir::Shape::Str);
        let error = crate::shapes::new_text("boom", text);
        let t = failed(Scheduler::new().add(), error);
        keep_text(&t);
        t.result.set(None);
        crate::heap::release(error);
        assert_eq!(kept(&t), Some("boom"));
        assert_eq!(kept(&t), None, "shown twice");
    }
}
