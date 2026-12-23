// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a `Task` object holds (spec 9.1, `rt_tasks.rs`).

use kavach_runtime_core::tasks::TaskId;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Arc, OnceLock};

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
    pub(crate) read: AtomicBool,
    pub(crate) quiet: Cell<bool>,
    pub(crate) called_off: AtomicBool,
    pub(crate) line: i32,
    /// The event it runs again after a restart: `event #17 of request`.
    pub(crate) event: RefCell<Option<String>>,
    /// Its error's text in plain form, kept on its thread when it failed:
    /// a stop's hooks show it without the error, which another thread may
    /// free meanwhile (`rt_task_errors::show_ended`).
    pub(crate) text: OnceLock<String>,
    /// How many of the program's objects share this cell: one, and one
    /// more for each copy sent to another thread. The runtime's own
    /// (tagged [`RUNTIME`]) aren't counted. When the last goes, the value
    /// the task gave goes with it (`rt_task_errors::let_go`).
    pub(crate) handles: AtomicUsize,
    /// Set when the function that spawned it returns (spec 9.2): a
    /// `Task` handed out of it was cancelled then, so `.wait()` fails
    /// (9.6), unless a `.wait()` had already got its result.
    pub(crate) returned: Option<Arc<AtomicBool>>,
    /// Whether the first `.wait()` after it ended failed for that reason:
    /// every later one, on any thread, does as the first did.
    pub(crate) refused: OnceLock<bool>,
    /// A `Tasks` took it over (spec 9.2): the function that spawned it
    /// returning doesn't cancel it.
    pub(crate) adopted: AtomicBool,
}
