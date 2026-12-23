// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a program runs: a thread with a big stack, and a thread for
//! each task it spawns.

use crate::{Output, STACK_SIZE, THREADS, baton, interp, leaks, stack, tasks};
use kavach_driver::Compiled;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Runs `body` on a thread with a big stack. Tasks the program spawns
/// (spec 9) run on threads of their own, started here when asked.
pub(crate) fn on_big_stack(
    program: &Compiled,
    live: bool,
    stop: Arc<AtomicBool>,
    body: impl FnOnce(&mut interp::Interp<'_>) -> i32 + Send,
) -> Output {
    let (spawner, jobs) = std::sync::mpsc::channel::<tasks::Job<'_>>();
    let made = std::sync::Arc::default();
    let for_main = std::sync::Arc::clone(&made);
    let mut output = std::thread::scope(|scope| {
        let run = move || {
            stack::start();
            baton::start_turn();
            let mut i = interp::Interp::new(program);
            let mut shared = tasks::Tasks::new(spawner);
            shared.live = live;
            shared.made = for_main;
            shared.stop = stop;
            i.tasks = Some(shared.clone());
            let exit_code = body(&mut i);
            i.flush();
            // What holds values goes before the turn passes on: the
            // program's state, and what ended it (`tasks::Baton`).
            drop(i);
            let (sched, out, err) = (shared.sched.clone(), shared.out.clone(), shared.err.clone());
            drop(shared);
            baton::end_turn(&sched, 0);
            let take = |s: &std::sync::Mutex<String>| {
                std::mem::take(&mut *s.lock().unwrap_or_else(|e| e.into_inner()))
            };
            Output {
                stdout: take(&out),
                stderr: take(&err),
                exit_code,
            }
        };
        if !THREADS {
            return run();
        }
        let main = std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn_scoped(scope, run)
            .expect("start the interpreter thread");
        // Every task thread holds a sender, so this ends when the last
        // task has ended.
        for job in jobs {
            std::thread::Builder::new()
                .stack_size(STACK_SIZE)
                .spawn_scoped(scope, || {
                    stack::start();
                    job();
                })
                .expect("start a task thread");
        }
        main.join().expect("the interpreter thread finished")
    });
    // Every thread has ended, so every value but those in a cycle is
    // gone. A program that panicked or exited stopped where it was.
    if matches!(output.exit_code, 0 | 1) {
        let report = leaks::leak_report(program, &tasks::leaked_shared(&made));
        if live {
            eprint!("{report}");
        } else {
            output.stderr.push_str(&report);
        }
    }
    // Only a program run for real: a test's process runs several at once.
    if live {
        eprint!("{}", kavach_runtime_core::journal::under_way::left());
    }
    // The program's agents end with it: their folders are free again
    // (decision 0073), for the next program this process runs.
    kavach_runtime_core::agents::unlock_all();
    output
}
