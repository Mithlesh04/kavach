// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a task's own thread does (spec 9, decision 0020): runs its work
//! when its turn comes, lets go of what it held, hands over its result,
//! and gives the turn up.

use crate::baton::{Baton, end_turn};
use crate::interp::Interp;
use crate::tasks::{TaskHandle, Work, copy_flow};
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use std::sync::Arc;
use std::time::Instant;

impl<'a> Interp<'a> {
    /// Runs task `x` on this (new) thread, when its turn comes.
    pub(crate) fn run_work(&mut self, work: Work<'a>) -> Eval<'a> {
        match work {
            Work::Expr(x, held) => {
                let outer = std::mem::replace(&mut self.held, held);
                let result = self.eval(x);
                self.held = outer;
                match result {
                    Err(Flow::Return(v)) => Ok(v),
                    other => other,
                }
            }
            Work::Call(f, item, span) => self.call_value(f, vec![item], span),
            // A wait like `sleep`'s: under `kavach test` the fake clock
            // moves on at once (spec 11.5).
            Work::Replay(r) => self.replay(r),
            Work::Process(p) => self.run_process(p),
            Work::Round(body, rounds, lent) => self.run_round(body, rounds, lent),
            Work::After(ms, f, span) => {
                let wait = std::time::Duration::from_millis(ms);
                let now = Instant::now();
                self.journaled_sleep(Some(now), now + wait, span)?;
                self.call_value(f, Vec::new(), span)
            }
        }
    }

    /// Runs `work` as task `self.task`, then gives its turn up for good.
    /// Everything that holds values (`self`, `work`, `handle`) goes
    /// before that: the parent may let its own handle go as soon as the
    /// turn passes, and then this thread's would be the last (`Baton`).
    pub(crate) fn run_task(mut self, work: Work<'a>, span: Span, handle: Arc<TaskHandle<'a>>) {
        let json = self.c.resolution.builtin_type("std.json", "Json");
        crate::json::set_json_type(json);
        let tasks = self.tasks.clone().expect("a task has tasks");
        let id = self.task;
        crate::drops::set_here(id);
        if tasks.sched.begin(id).is_ok() {
            // One that stopped at its time limit before a crash stays so.
            let before = self.stopped_before();
            let result = match before {
                None => self.run_work(work),
                Some(_) => Err(Flow::Cancelled),
            };
            let result = self.join_spawned(result, span);
            // What the task was given goes, and its `drop`s run (6.1).
            self.end_frame();
            let result = self.drops_at_end(result, span);
            let result = match result {
                // Whoever waits for a cancelled task gets an error; it
                // is no error nobody read.
                Err(Flow::Cancelled) => {
                    let cancelled = &handle.unread.cancelled;
                    cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
                    let passed = before.or_else(|| tasks.sched.timed_out(id));
                    let why = match passed {
                        Some(ms) => kavach_runtime_core::tasks::timed_out(ms),
                        None => "the task was cancelled".into(),
                    };
                    let written = match passed.filter(|_| before.is_none()) {
                        Some(ms) => self.stops_now(ms, span),
                        None => Ok(()),
                    };
                    written.and(Err(Flow::Fail(Value::BuiltinError(why.into()))))
                }
                // A panic stops only this task (spec 9.1): printed now, and
                // `.wait()` gets it as an error, printed nowhere else.
                Err(Flow::Panic(message, at)) => {
                    let (path, line) = self.c.shown_location(at.start);
                    // Where the task was started, as a call's line is.
                    if !matches!(self.c.shown_location(span.start), (p, l) if p == path && l == line)
                    {
                        self.note_reading(span);
                    }
                    let shown = self.panic_lines(&message, at);
                    self.err.push_str(&shown);
                    // Shown before its `drop`s print.
                    self.flush();
                    let quiet = &handle.unread.cancelled;
                    quiet.store(true, std::sync::atomic::Ordering::Relaxed);
                    let why = format!("panicked: {message} at {path}:{line}");
                    kavach_runtime_core::tasks::panic_shown(&why);
                    // The `drop`s of what its frames held run now (5.6); one
                    // that panics ends the program (decision 0160).
                    self.clean_up(true);
                    let ran = self.run_drops(span);
                    self.clean_up(false);
                    match ran {
                        Err(f @ (Flow::Panic(..) | Flow::Exit(_))) => Err(f),
                        _ => Err(Flow::Fail(Value::BuiltinError(why.into()))),
                    }
                }
                other => other,
            };
            if let Err(f @ (Flow::Panic(..) | Flow::Exit(_))) = &result {
                let mut ended = tasks.ended.lock().unwrap_or_else(|e| e.into_inner());
                if ended.is_none() {
                    *ended = Some(Baton(copy_flow(f)));
                }
                tasks.sched.stop();
            }
            self.flush();
            // Its error's text is kept now, for a stop's hooks.
            let quiet = &handle.unread.cancelled;
            if let Err(Flow::Fail(e)) = &result
                && !quiet.load(std::sync::atomic::Ordering::Relaxed)
            {
                crate::task_errors::note_failed(&handle.unread, e);
            }
            *handle.result.lock().unwrap_or_else(|e| e.into_inner()) = Some(Baton(result));
        } else {
            // The program is ending: the task never ran.
            drop(work);
        }
        // Everything this task holds goes before the turn passes on.
        drop(handle);
        drop(self);
        let sched = Arc::clone(&tasks.sched);
        drop(tasks);
        end_turn(&sched, id);
    }
}
