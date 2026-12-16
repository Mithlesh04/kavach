// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a running task's calls set up, in native code, as the
//! interpreter keeps it (`fs_scopes`): the folders of `uses Fs("…")`
//! (spec 8.1), the program of `uses Process("…")` (14.23), and the spans
//! and seeds of blocks given to a call (4.8, decision 0107), and provided
//! values (3.12). One stack a task, swapped as tasks take turns on a
//! thread (`rt_coroutines.rs`), kept by the tasks it spawns, seeds left
//! out. Entries are dropped outside the stack's borrow: letting go of a
//! provided value may pass the turn, and the next task swaps its stack in.

use crate::heap::{release, retain};
use crate::shapes::{str_of, with_str};
use kavach_kir::RtOp;
use kavach_runtime_core::fs_scope::{self as scope, Scope};
use kavach_runtime_core::trace::{Finished, SpanId, parse_traceparent, traceparent};
use std::sync::{Arc, Mutex, OnceLock};

thread_local! {
    /// This task's stack: one entry for each such call or block running.
    static SCOPES: std::cell::RefCell<Vec<Scope>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Where spans that end go: set by `rt_otlp.rs` when `[log.otlp]` names a
/// collector, so a program without one links no network code.
pub static SPAN_SINK: OnceLock<fn(Vec<Finished>)> = OnceLock::new();

/// Puts `scopes` in place of this thread's, giving those: tasks switching
/// on one thread keep their own (`rt_coroutines.rs`).
pub(crate) fn swap_scopes(scopes: Vec<Scope>) -> Vec<Scope> {
    SCOPES.with(|s| std::mem::replace(&mut *s.borrow_mut(), scopes))
}

/// What a task spawned now keeps; a copy of each provided value for a
/// task on `another_thread`, as reference counts aren't atomic. Under
/// `kavach test`, a `Random` fake of its own, seeded with this task's
/// next bits, as the interpreter seeds it (spec 11.5).
pub(crate) fn inherited(another_thread: bool) -> Vec<Scope> {
    let fake = fake_bits().map(Scope::RandomFake);
    let mut kept = SCOPES.with(|s| scope::inherited(&s.borrow()));
    kept.extend(fake);
    for s in kept.iter_mut().filter(|_| another_thread) {
        if let Scope::Provided(p) = s
            && p.counted
        {
            let ty = crate::heap::obj(p.word as i64).ty();
            let word = crate::send::copy(p.word, ty);
            *s = Scope::Provided(scope::Provided {
                key: p.key,
                word,
                counted: true,
                keep: p.keep,
            });
        }
    }
    kept
}

/// Keeps value `word` once more (`more`), or lets go of it.
fn keep_word(word: u64, more: bool) {
    match more {
        true => retain(word as i64),
        false => release(word as i64),
    }
}

pub fn scopes() -> Vec<Scope> {
    SCOPES.with(|s| s.borrow().clone())
}

pub(crate) fn set_scopes(scopes: Vec<Scope>) {
    drop(swap_scopes(scopes));
}

/// The entries above `depth`, taken off the stack.
fn above(depth: usize) -> Vec<Scope> {
    SCOPES.with(|s| {
        let mut s = s.borrow_mut();
        let at = depth.min(s.len());
        s.split_off(at)
    })
}

/// Whether `path` is inside this task's folders.
pub fn allowed(path: &str) -> bool {
    SCOPES.with(|s| scope::inside(&s.borrow(), path))
}

/// Whether `address` has the host and port of this task's `Net(…)`s.
pub fn may_reach(address: &str) -> bool {
    SCOPES.with(|s| scope::may_reach(&s.borrow(), address))
}

/// The span the task runs in.
pub fn current_span() -> Option<SpanId> {
    SCOPES.with(|s| scope::current_span(&s.borrow()))
}

/// The task's place (`on cores(n) x`, `on cpu x`, `on gpu(n) x`), which
/// the runtime core's `cores`, `gpu_mode` and `gpu_place` ask for.
pub fn current_place() -> (usize, scope::GpuPlace) {
    SCOPES
        .try_with(|s| scope::place(&s.borrow()))
        .unwrap_or_default()
}

/// 64 bits from the innermost `random.seeded` block, if any.
pub fn seeded_bits() -> Option<u64> {
    SCOPES.with(|s| scope::seeded_bits(&s.borrow()))
}

/// The next bits of this task's `Random` fake, if it is a spawned task
/// of a native test (`inherited`).
pub(crate) fn task_fake_bits() -> Option<u64> {
    SCOPES.with(|s| {
        s.borrow_mut().iter_mut().find_map(|s| match s {
            Scope::RandomFake(state) => Some(kavach_runtime_core::seeded::split_mix(state)),
            _ => None,
        })
    })
}

/// The `Random` fake of a native test (spec 11.5): `kavach test` gives
/// the test's seed in `KAVACH_TEST_SEED`, and the numbers are drawn from
/// it as the interpreter draws them, so both give the same. The main
/// task draws from the seed; a spawned task from a generator of its own
/// (`inherited`).
pub fn fake_bits() -> Option<u64> {
    static FAKE: OnceLock<Option<Mutex<u64>>> = OnceLock::new();
    let fake = FAKE.get_or_init(|| {
        let seed = std::env::var("KAVACH_TEST_SEED").ok()?;
        seed.parse().ok().map(Mutex::new)
    });
    let fake = fake.as_ref()?;
    task_fake_bits().or_else(|| {
        let mut state = fake.lock().unwrap_or_else(|e| e.into_inner());
        Some(kavach_runtime_core::seeded::split_mix(&mut state))
    })
}

pub fn push(entry: Scope) -> i64 {
    SCOPES.with(|s| {
        let mut s = s.borrow_mut();
        s.push(entry);
        s.len() as i64 - 1
    })
}

// Spans and seeds: an entry of their own, so a program without them
// doesn't link their code (decision 0024).
crate::rt_data::entry!(kv_rt_scopes, |op, a, b, c, code, line| {
    // From the first span or seed on, leaving ends spans too.
    let _ = LEAVE.set(leave_ending_spans);
    match op {
        RtOp::ScopeSpan => {
            let name = str_of(a);
            let remote = (b != 0).then(|| with_str(b, parse_traceparent)).flatten();
            release(a);
            if b != 0 {
                release(b);
            }
            let entry = SCOPES.with(|s| scope::span(&s.borrow(), &name, remote));
            push(entry)
        }
        RtOp::ScopeSeeded => {
            let g = kavach_runtime_core::seeded::Seeded::new(a as u64);
            push(Scope::Seeded(Arc::new(Mutex::new(g))))
        }
        RtOp::ScopeMark => SCOPES.with(|s| s.borrow().len() as i64),
        // `provide T = value { … }` (spec 3.12): value `b` (owned) of type
        // key `a`, a counted reference when `c` is 1.
        RtOp::ScopeProvide => push(Scope::Provided(scope::Provided {
            key: a as u64,
            word: b as u64,
            counted: c != 0,
            keep: keep_word,
        })),
        // `T.current()`: the innermost value of type key `a`, or `none`.
        RtOp::ScopeProvided => {
            let found = SCOPES.with(|s| scope::provided(&s.borrow(), a as u64));
            crate::rt_data::optional(found.map(|w| w as i64), code)
        }
        // `on cores(n) x`, `on cpu x` (spec 4.9): `b` 1 for the CPU, 2
        // when a count is given.
        RtOp::ScopePlace => {
            if b & 2 != 0 && a < 1 {
                crate::rt::panic_with(&kavach_runtime_core::place_count_panic(a), line);
            }
            kavach_runtime_core::set_place_hook(current_place);
            let gpu = match b & 1 {
                0 => scope::GpuPlace::Any,
                _ => scope::GpuPlace::Cpu,
            };
            push(Scope::Place {
                cores: a.max(0) as usize,
                gpu,
            })
        }
        RtOp::ScopeRename => {
            let name = str_of(a);
            release(a);
            SCOPES.with(|s| scope::rename_span(&mut s.borrow_mut(), &name));
            0
        }
        _ => {
            // ScopeTraceId, ScopeTraceparent.
            let text = match (current_span(), op) {
                (Some(id), RtOp::ScopeTraceId) => format!("{:032x}", id.trace),
                (Some(id), _) => traceparent(id),
                (None, _) => String::new(),
            };
            crate::shapes::new_text(&text, crate::rt::type_of(code))
        }
    }
});

/// How `FsScopeLeave` goes back to a depth: a plain cut, until a span or
/// seed has been made, and from then on `leave_ending_spans`.
static LEAVE: OnceLock<fn(usize, bool)> = OnceLock::new();

/// Goes back to `depth`, ending the spans above it (marked as errors when
/// `failed`), sent where `SPAN_SINK` says.
fn leave_ending_spans(depth: usize, failed: bool) {
    let failed = failed.then_some("failed");
    let ended = scope::leave(&mut above(depth), 0, failed);
    if let (false, Some(sink)) = (ended.is_empty(), SPAN_SINK.get()) {
        sink(ended);
    }
}

/// The folder and program scope ops (text operands owned): each `enter`
/// gives the depth that `FsScopeLeave` (with `b` set when the block
/// failed) goes back to.
pub(crate) fn scope_op(op: RtOp, a: i64, b: i64) -> i64 {
    match op {
        RtOp::FsScopeEnter | RtOp::ScopeProgram | RtOp::ScopeNet => {
            let text = str_of(a);
            release(a);
            push(match op {
                RtOp::FsScopeEnter => Scope::Folder(scope::resolve(&text)),
                RtOp::ScopeNet => scope::host_scope(&text),
                _ => Scope::Program(text),
            })
        }
        _ => {
            // FsScopeLeave.
            let depth = a.max(0) as usize;
            match LEAVE.get() {
                Some(leave) => leave(depth, b != 0),
                None => drop(above(depth)),
            }
            0
        }
    }
}
