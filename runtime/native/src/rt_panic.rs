// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A panic (spec 5.8): where it happened, what it prints, and how it
//! stops its task or the program.

use crate::rt::{CALL_LINE, FILES};
use std::io::Write;

/// Set in the line of a panic about a secret (spec 8.7).
const SECRET_LINE: i32 = kavach_kir::SECRET_LINE as i32;

/// The file and the line in it of line `line` of the program.
pub(crate) fn location(line: i32) -> (&'static str, i32) {
    let line = crate::call_places::written(line);
    let files = FILES.get().map_or(&[][..], Vec::as_slice);
    match files.iter().rev().find(|f| f.0 <= line) {
        Some((first, path, _)) => (path, line - first + 1),
        None => ("?", line),
    }
}

/// Whether line `line` of the program is in the standard library's code.
pub(crate) fn in_std(line: i32) -> bool {
    let line = crate::call_places::written(line);
    let files = FILES.get().map_or(&[][..], Vec::as_slice);
    (files.iter().rev().find(|f| f.0 <= line)).is_some_and(|f| f.2)
}

/// Where a panic at line `line` shows: a line in the standard library's
/// code shows as the program's call into it, when one runs, with the
/// library's own line under it (spec 5.6): `  inside std/…:line`.
/// Under it come the calls that led there. Also whether the panic is
/// about a secret, at either.
fn panic_location(line: i32) -> (&'static str, i32, String, bool) {
    let in_std = in_std(line);
    let (at, inside, marks) = match CALL_LINE.with(std::cell::Cell::get) {
        call if in_std && call > 0 => {
            let (lib, lib_line) = location(line);
            let inside = format!("\n  inside {lib}:{lib_line}");
            (location(call), inside, line | call)
        }
        _ => (location(line), String::new(), line),
    };
    let calls = crate::call_places::shown(at);
    (at.0, at.1, inside + &calls, marks & SECRET_LINE != 0)
}

/// A panic unwinding to the start of its task (decision 0065): the error
/// `.wait()` on the task gives.
pub(crate) struct TaskPanic(pub(crate) String);

thread_local! {
    /// The values of the contract that fails next (`RtOp::ContractValues`).
    static VALUES: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Adds to what the contract that fails next shows after its message:
/// `text` as it is when `quote` is 1, else a value, in `quote`s unless 0.
pub(crate) fn contract_values(text: &str, quote: i64) {
    let mark = u8::try_from(quote).ok().filter(|q| *q > 1).map(char::from);
    let shown = match quote {
        1 => text.to_string(),
        _ => kavach_runtime_core::contract_value(text, mark),
    };
    VALUES.with(|v| v.borrow_mut().push_str(&shown));
}

/// Prints `panic: …`. In a spawned task, the panic stops only that task
/// (spec 9.1): it unwinds to the task's start, which gives `.wait()` the
/// error `panicked: … at …`; in a library function that can fail, it
/// unwinds to the function's C entry (`kv_lib_guard`). Anywhere else it
/// ends the program with exit code 101 (spec 5.8).
pub fn panic_with(message: &str, line: i32) -> ! {
    crate::walks::forget();
    crate::rt_tasks::turn();
    let _ = std::io::stdout().flush();
    let (path, line, inside, secret) = panic_location(line);
    let mut hidden = String::new();
    let message = match secret && kavach_runtime_core::hide_values(message, &mut hidden).is_ok() {
        true => hidden.as_str(),
        false => message,
    };
    // Printed only: what a program reads of a panic is the same in every
    // build (spec 7.4).
    let values = VALUES.with(std::cell::RefCell::take);
    let values = if secret { "" } else { &values };
    // In a library function that gives errors to C, too (spec 10.10).
    if crate::rt_task_errors::in_spawned_task() || crate::lib_calls::guarded() {
        crate::send::keep_lent();
        eprintln!("panic: {message}{values}\n  at {path}:{line}{inside}");
        let why = format!("panicked: {message} at {path}:{line}");
        kavach_runtime_core::tasks::panic_shown(&why);
        std::panic::resume_unwind(Box::new(TaskPanic(why)));
    }
    crate::rt_end::run_at_exit();
    eprintln!("panic: {message}{values}\n  at {path}:{line}{inside}");
    // A report too, when the program asked for them (spec 14.30).
    let running = kavach_runtime_core::app::running();
    kavach_runtime_core::app::report(message, &format!("{path}:{line}"), &running);
    // A child of `spawn process` (spec 9.8): its parent's task fails with
    // the panic, as any task's does.
    if kavach_runtime_core::processes::site().is_some() {
        let why = format!("panicked: {message} at {path}:{line}");
        let outcome = kavach_runtime_core::json::Tree::Object(vec![(
            "panicked".into(),
            kavach_runtime_core::json::Tree::Text(why),
        )]);
        let json = kavach_runtime_core::json::write(&outcome, 0);
        let _ = std::io::stdout()
            .write_all(kavach_runtime_core::processes::outcome_line(&json).as_bytes());
        let _ = std::io::stdout().flush();
    }
    crate::rt_end::end_now(101)
}
