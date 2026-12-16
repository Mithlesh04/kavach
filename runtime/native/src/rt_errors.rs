// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Run-time functions for errors as values (spec 5): `context`, the
//! error a failed built-in call (`parse`) leaves behind, and the error
//! trace of `kavach run --native` (spec 5.8).

use crate::display::display;
use crate::heap::{Data, alloc, items_of, obj, release, shape, tag_of};
use crate::rt::type_of;
use kavach_kir::{Shape, Type};
use std::cell::{Cell, RefCell};

thread_local! {
    /// The error of the last built-in call that failed, until taken.
    static LAST_ERROR: Cell<i64> = const { Cell::new(0) };
    /// The running task's error trace (spec 5.8): the error the last
    /// `try` passed on, past any `context`, and the line of each `try` it
    /// passed, innermost first. Only `kavach run --native`'s code records
    /// one (`RtOp::ErrorTried`).
    static TRACE: RefCell<Trace> = const { RefCell::new((0, Vec::new())) };
}

/// An error, by its address, and the lines of the `try`s it passed.
pub(crate) type Trace = (i64, Vec<i32>);

/// Puts `t` in place of this thread's error trace, giving that one: each
/// task keeps its own (`rt_coroutines.rs`).
pub(crate) fn swap_trace(t: Trace) -> Trace {
    TRACE.replace(t)
}

/// The address `error` (borrowed) is traced by: its own, past any
/// `context`, and past the inline union a `try` made it a member of
/// (spec 5.2).
fn traced_as(error: i64) -> i64 {
    let p = crate::shapes::innermost(error);
    match shape(obj(p).ty()) {
        Shape::Union { name, variants } if kavach_kir::is_inline_union(name) => {
            match variants[tag_of(p) as usize].fields[0].ty.is_ref() {
                true => traced_as(items_of(p)[0] as i64),
                false => p,
            }
        }
        _ => p,
    }
}

/// A `try` at `line` passes `error` (borrowed) on. Another error starts
/// a new trace; a `context` around the same one keeps it.
pub(crate) fn tried(error: i64, line: i32) {
    let p = traced_as(error);
    TRACE.with_borrow_mut(|(traced, lines)| {
        if *traced != p {
            *traced = p;
            lines.clear();
        }
        lines.push(line);
    });
}

/// A `catch` handles `error` (borrowed): its trace ends, so an error at
/// the same address later starts a new one.
pub(crate) fn caught(error: i64) {
    let p = traced_as(error);
    TRACE.with_borrow_mut(|(traced, lines)| {
        if *traced == p {
            *traced = 0;
            lines.clear();
        }
    });
}

/// The error trace `main` prints under `error` (borrowed): `  at
/// file:line` for each `try` it passed, innermost first.
pub(crate) fn trace_lines(error: i64) -> String {
    let p = traced_as(error);
    TRACE.with_borrow(|(traced, lines)| {
        let lines = lines.iter().filter(|_| *traced == p);
        lines
            .map(|&line| {
                let (path, at) = crate::rt::location(line);
                format!("  at {path}:{at}\n")
            })
            .collect()
    })
}

/// Puts `p` in place of this thread's last error, giving that one: tasks
/// switching on one thread keep their own (`rt_coroutines.rs`).
pub(crate) fn swap_error(p: i64) -> i64 {
    LAST_ERROR.replace(p)
}

pub fn set_error(p: i64) {
    release(LAST_ERROR.replace(p));
}

/// The error of the built-in call just made, or 0 when it succeeded.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_take_error() -> i64 {
    LAST_ERROR.replace(0)
}

/// The error `error` holds, past any `context`, when it is of type
/// `want`, as a new reference; 0 (`none`) otherwise: a `match` on an
/// `Error` (spec 5.5). `error` is borrowed.
pub fn error_as(error: i64, want: Type) -> i64 {
    let mut p = error;
    while p != 0 {
        let inner = match &*crate::heap::data(p).borrow() {
            Data::Context(c) => c.1 as i64,
            _ => break,
        };
        p = inner;
    }
    if p == 0 || crate::heap::obj(p).ty() != want {
        return 0;
    }
    crate::rc::retain(p);
    p
}

/// `error` with `text` added in front (`try … context "…"`, spec 5.7).
/// Both references move into the new error.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_context(text: i64, error: i64, code: i64) -> i64 {
    let message = display(text, crate::heap::obj(text).ty(), true);
    release(text);
    alloc(
        type_of(code),
        Data::Context(Box::new((message, error as u64))),
    )
}
