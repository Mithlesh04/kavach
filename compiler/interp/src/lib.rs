// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A development interpreter for Kavach (decision 0014). It runs a checked
//! program straight from its syntax tree, for `kavach run`, `kavach test`
//! and the conformance tests. Shipped programs are compiled to native code.

mod agents;
mod ai;
mod ai_checks;
mod arena;
mod baton;
mod bigint;
mod builtins;
mod bytes;
mod call_frames;
mod calls;
mod channels;
mod cli;
mod collect;
mod contracts;
mod conversions;
mod decimal_places;
mod destructure;
mod distinct;
mod drops;
mod enums;
mod eval;
mod fake_net;
mod fake_script;
mod fake_window;
mod fakes;
mod files;
mod frozen;
mod generics;
mod gpu_choice;
mod gpu_groups;
mod gpu_run;
mod grouped_sums;
mod guard;
mod hooks;
mod hot;
mod hot_fields;
mod inout;
mod interp;
mod items;
mod joined;
mod journal;
mod json;
mod json_dates;
mod json_decode;
mod json_encode;
mod json_texts;
mod known_calls;
mod left_out;
mod list_items;
mod literal_checks;
mod literal_values;
mod made_values;
mod map;
mod members;
mod module_consts;
mod more_methods;
mod names;
#[cfg(feature = "system")]
mod net;
mod numbers;
mod on_threads;
mod ops;
mod own_order;
mod panic_places;
mod parallel_map;
mod partial_values;
mod patterns;
mod places;
mod plugin_child;
mod processes;
mod provided;
mod reads;
mod receivers;
mod recorded;
mod reflect;
mod run;
mod shared_update;
mod shown;
mod sizes;
mod slicing;
mod stack;
mod statics;
mod std_agents;
mod std_app;
#[cfg(feature = "system")]
mod std_audio;
mod std_base64;
mod std_compress;
#[cfg(feature = "crypto")]
mod std_crypto;
mod std_devices;
mod std_font;
mod std_fs;
#[cfg(feature = "system")]
mod std_gpu;
mod std_image;
mod std_lib;
mod std_log;
mod std_math;
mod std_matrix;
mod std_ops;
#[cfg(feature = "system")]
mod std_process;
mod std_random;
mod std_readers;
mod std_time;
mod std_tray;
#[cfg(feature = "system")]
mod std_video;
#[cfg(feature = "system")]
mod std_watch;
#[cfg(feature = "system")]
mod std_window;
#[cfg(feature = "system")]
mod std_window_access;
mod std_writers;
mod stmts;
mod streams;
mod tagged_templates;
mod task_errors;
mod task_waits;
mod tasks;
mod testing;
mod text_methods;
mod text_views;
mod timeouts;
mod type_args;
#[cfg(feature = "system")]
mod udp_batch;
mod value;
mod wide;

use kavach_driver::Compiled;
pub use plugin_child::{Ask, Calls, serve_plugin};
pub use processes::set_restart;
pub use run::{longest_running, run_fn_live, stop_generated_case};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(feature = "system")]
pub use std_gpu::give_pipelines;
pub use testing::{Kept, NativeKind, NativeOutcome, NativeRunner, NativeTest, TestOptions};
use value::Flow;

// The OTLP export and the GPU's checks, or what stands in for them in a
// build without the system's parts (decision 0170).
#[cfg(feature = "system")]
use kavach_runtime_gpu as gpu;
#[cfg(feature = "system")]
use kavach_runtime_net::{otlp, otlp_metrics};
#[cfg(not(feature = "system"))]
use left_out::{gpu, otlp, otlp_metrics};

/// Whether this build has the system's parts (the `system` feature):
/// without them it is the browser playground's (decision 0170).
pub const SYSTEM: bool = left_out::SYSTEM;

/// What a run printed, and how it ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}

/// Interpreted code recurses on the native stack, so it gets a large one:
/// a small Kavach call uses about 14 KB of it in a debug build and 5 KB in
/// a release build, and spec 3.8 promises a few thousand calls deep in
/// every build. It is address space only; memory is used only as deep as
/// a program goes. In WebAssembly the program runs on the engine's own
/// thread, whose stack the playground sets when it is linked: 16 MB
/// (`tools/playground/build.rs`, decision 0170).
pub(crate) const STACK_SIZE: usize = match THREADS {
    true => 256 * 1024 * 1024,
    false => 16 * 1024 * 1024,
};

/// Runs `main` (or the top-level statements) of a program that has no
/// compile errors. Exit codes follow spec 5.8: 1 when `main` returns an
/// error, 101 after a panic.
pub fn run(program: &Compiled) -> Output {
    run_with_args(program, &[])
}

/// Like [`run`], with the program's command-line arguments (spec 14.6).
pub fn run_with_args(program: &Compiled, args: &[String]) -> Output {
    run_main(program, args, false, false)
}

/// Like [`run_with_args`], with what the program prints shown as it
/// comes (`kavach run`): a question appears before the program waits for
/// the answer. The `Output` then holds only the exit code.
pub fn run_live_with_args(program: &Compiled, args: &[String]) -> Output {
    run_main(program, args, false, true)
}

/// `kavach run --hot` (spec 10.5): as [`run_live_with_args`], swapping
/// in changed functions as `reloader` gives them. A change that needs a
/// restart ends the run with `reloader.restart` saying why.
pub fn run_hot(program: &'static Compiled, args: &[String], reloader: Reloader) -> Output {
    let hot = std::sync::Mutex::new(Some(reloader));
    on_big_stack(program, true, Arc::default(), move |i| {
        if let Some(r) = hot.lock().unwrap_or_else(|e| e.into_inner()).take() {
            i.hot = Some(Box::new(hot::Hot::new(i.c, r)));
        }
        main_of(i, args, false)
    })
}

pub use hot::{Reload, Reloader};

/// `kavach run --dry-run` (spec 8.5): capability calls are checked and
/// logged, but answered with generated values instead of running.
pub fn run_dry_with_args(program: &Compiled, args: &[String]) -> Output {
    run_main(program, args, true, false)
}

/// The exit code of a run stopped from outside ([`run_stoppable`]), as
/// the `timeout` command gives.
pub const STOPPED: i32 = 124;

/// Like [`run`], stopped at its next loop round or call once `stop` is
/// set, with exit code [`STOPPED`]: for a time limit (`kavach mcp`).
pub fn run_stoppable(program: &Compiled, stop: Arc<AtomicBool>) -> Output {
    on_big_stack(program, false, stop, |i| main_of(i, &[], false))
}

/// Like [`test`], stopped as [`run_stoppable`] is.
pub fn test_stoppable(program: &Compiled, opts: &TestOptions, stop: Arc<AtomicBool>) -> Output {
    on_big_stack(program, false, stop, |i| {
        // Tests run on a machine people use: nothing they call may end
        // its programs, change its users or lock it (spec 14.25).
        i.no_changes = true;
        if let Some(why) = i.missing_fn(opts) {
            i.err.push_str(&why);
            return 1;
        }
        let (failed, examples_failed) = i.run_tests(opts);
        let failed = failed + i.generated_tests(opts, &examples_failed);
        i32::from(failed != 0)
    })
}

fn run_main(program: &Compiled, args: &[String], dry_run: bool, live: bool) -> Output {
    on_big_stack(program, live, Arc::default(), |i| main_of(i, args, dry_run))
}

/// Runs `main` in interpreter `i`: its exit code.
fn main_of(i: &mut interp::Interp<'_>, args: &[String], dry_run: bool) -> i32 {
    let program = i.c;
    i.args = args.to_vec();
    i.dry_run = dry_run;
    // With `[build] version_flag`, `--version` alone prints what
    // builds the program, before `main` runs, as native code does
    // (spec 10.5).
    let (version, answers) = program.program_version();
    // `[run] cores` (spec 4.9), before anything asks how many; a wrong
    // `KAVACH_CORES` stops the program first.
    if let Err(why) = kavach_runtime_core::cores_asked() {
        i.err.push_str(&format!("error: {why}\n"));
        return 2;
    }
    let run = &program.config.run;
    if let Some(n) = run.cores {
        kavach_runtime_core::set_file_cores(n as usize);
    }
    if run.on_cpu() {
        kavach_runtime_core::set_file_gpu_cpu();
    }
    // The NaN watch (spec 5.9): only `run`, never `test`.
    i.watch_nan = program.watch_nan;
    // Every GPU the code or `[run] gpu` names must be there (spec 15.6).
    if let Err(why) = i.gpu_start(run.gpu.as_deref()) {
        i.err.push_str(&format!("error: {why}\n"));
        return 1;
    }
    if let (Some(n), Some(tasks)) = (run.threads, &i.tasks) {
        tasks.rounds.set_most(n as usize);
    }
    if answers && args == ["--version"] {
        i.out.push_str(&format!("{version}\n"));
        return 0;
    }
    // A child started by `spawn process` runs only its call (9.8).
    let result = match kavach_runtime_core::processes::site() {
        Some(site) => i.run_as_child(site as u32),
        None => i.run_main(),
    };
    let mut exit_code = 0;
    match result {
        // `main` is never cancelled.
        Ok(()) | Err(Flow::Return(_) | Flow::Break(_) | Flow::Continue(_) | Flow::Cancelled) => {}
        Err(Flow::Exit(code)) => exit_code = code,
        Err(Flow::Fail(e)) => {
            // A task's panic printed already isn't printed again (9.1).
            let line = kavach_runtime_core::tasks::main_error_line(&e.display());
            i.err.push_str(&format!("{line}\n"));
            // Where it came from (spec 5.8): `kavach run` only. A panic
            // printed above shows its own place.
            if !line.ends_with("the panic above ended the program") {
                let trace = i.trace_lines(&e);
                i.err.push_str(&trace);
            }
            exit_code = 1;
        }
        Err(Flow::Panic(message, span)) => {
            let (path, line) = i.c.shown_location(span.start);
            let shown = i.panic_lines(&message, span);
            i.err.push_str(&shown);
            // A report too, when the program asked for them (spec 14.30).
            let calls = &i.panic_trail.calls;
            kavach_runtime_core::app::report(&message, &format!("{path}:{line}"), calls);
            exit_code = 101;
        }
    }
    // The last log events go to the collector, if there is one.
    // `std.log` events and agents' audit entries still waiting.
    otlp::finish();
    // A GPU still opening in the background is let finish, so the end
    // never stops a thread inside the driver (it can hang the process).
    gpu::settle(std::time::Duration::from_secs(10));
    exit_code
}

/// What runs before `kavach run` ends on Ctrl+C or `SIGTERM`: the last
/// log events and audit entries are sent, output is flushed, and the
/// errors of tasks nobody waited for are printed (spec 9.1).
pub fn end_hooks() {
    otlp::finish();
    gpu::settle(std::time::Duration::from_secs(10));
    let _ = std::io::Write::flush(&mut std::io::stdout());
    task_errors::show_on_stop();
}

/// Runs each tag's checker on each tagged literal (spec 10.15), each
/// model's provider's `check` and `price` (spec 8.4), and the `require`s
/// of standard calls given known arguments (spec 7.7): the problems join
/// the program's messages, as compile errors and warnings.
pub fn check_literals(program: &Compiled) -> Vec<kavach_driver::Message> {
    let asks = program.resolution.builtin_fn("std.ai", "wire").is_some();
    let none = program.literal_uses.is_empty() && program.known_calls.is_empty();
    if none && program.ai_written.is_empty() && !asks {
        return Vec::new();
    }
    let found = std::sync::Mutex::new((Vec::new(), Default::default()));
    on_big_stack(program, false, Arc::default(), |i| {
        let mut problems = i.literal_problems();
        problems.extend(i.model_problems());
        // Standard calls that always break a `require` (spec 7.7).
        problems.extend(i.broken_requires());
        let prices = i.model_prices();
        *found.lock().unwrap_or_else(|e| e.into_inner()) = (problems, prices);
        0
    });
    let (problems, prices) = found.into_inner().unwrap_or_default();
    let _ = program.ai_prices.set(prices);
    problems
}

/// From now on, nothing in this process may change the machine: for a
/// process that only runs tests, as `kavach test` is (spec 14.25).
pub fn forbid_changes() {
    // A build without the system's parts can't change the machine.
    #[cfg(feature = "system")]
    kavach_runtime_process::acts::forbid();
}

/// Runs every `example` and `test` block, then generated tests for every
/// function (spec 11). Exits with 1 if anything failed.
pub fn test(program: &Compiled, opts: &TestOptions) -> Output {
    test_stoppable(program, opts, Arc::default())
}

/// `kavach test --keep` (spec 11.4): the found cases that now pass, as
/// `example` clauses for their functions.
pub fn keep(program: &Compiled, opts: &TestOptions) -> Kept {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn_scoped(scope, || {
                let mut i = interp::Interp::new(program);
                i.no_changes = true;
                i.keep_found(opts)
            })
            .expect("start the interpreter thread")
            .join()
            .expect("the interpreter thread finished")
    })
}

/// Whether threads can be started. In WebAssembly (the browser
/// playground, decision 0170) they can't: the program runs on the
/// engine's own thread, whose stack was set when it was linked.
const THREADS: bool = !cfg!(target_family = "wasm");

/// Runs `body` on a thread with a big stack. Tasks the program spawns
/// (spec 9) run on threads of their own, started here when asked.
fn on_big_stack(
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
                .spawn_scoped(scope, job)
                .expect("start a task thread");
        }
        main.join().expect("the interpreter thread finished")
    });
    // Every thread has ended, so every value but those in a cycle is
    // gone. A program that panicked or exited stopped where it was.
    if matches!(output.exit_code, 0 | 1) {
        let report = leak_report(program, &tasks::leaked_shared(&made));
        if live {
            eprint!("{report}");
        } else {
            output.stderr.push_str(&report);
        }
    }
    // The program's agents end with it: their folders are free again
    // (decision 0073), for the next program this process runs.
    kavach_runtime_core::agents::unlock_all();
    output
}

/// The `Shared` values made at `offsets` that were never freed, one line
/// per place (spec 6.2).
fn leak_report(program: &Compiled, offsets: &[u32]) -> String {
    let mut places: Vec<(String, usize)> = offsets
        .iter()
        .map(|&at| program.shown_location(at))
        .collect();
    places.sort();
    let mut report = String::new();
    for (i, place) in places.iter().enumerate() {
        if i > 0 && places[i - 1] == *place {
            continue;
        }
        let n = places.iter().filter(|p| *p == place).count();
        let shown = format!("{}:{}", place.0, place.1);
        report.push_str(&kavach_runtime_core::leak_message(n, &shown));
        report.push('\n');
    }
    if !report.is_empty() {
        report.push_str(kavach_runtime_core::LEAK_HINT);
        report.push('\n');
    }
    report
}

#[cfg(test)]
mod tests;
