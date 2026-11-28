// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Display` in native code (spec 1.11), as in the interpreter
//! (`compiler/interp/src/shown.rs`): the program registers each type's
//! `display` at its start (`DisplayRegister`), and `display.rs` shows the
//! type's values as it gives. A program without `Display` types never
//! fills the table.

use crate::heap::{release, retain, str_of};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Each type's closure around its `display`, kept for the whole program.
static TABLE: OnceLock<Mutex<HashMap<u32, i64>>> = OnceLock::new();

/// Whether any type registered: the common case reads only this.
static ANY: AtomicBool = AtomicBool::new(false);

fn table() -> std::sync::MutexGuard<'static, HashMap<u32, i64>> {
    TABLE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// `DisplayRegister`: values of type number `ty` show as closure
/// `display` (owned) gives.
pub fn register(ty: i64, display: i64) -> i64 {
    if let Some(old) = table().insert(ty as u32, display) {
        release(old);
    }
    ANY.store(true, Ordering::Release);
    static AT_EXIT: std::sync::Once = std::sync::Once::new();
    AT_EXIT.call_once(|| crate::rt_end::free_at_end(forget_all));
    0
}

/// Lets go of the closures when `main` returns, for the leak check: a
/// freeing hook (`rt_end`), never run while other threads run.
fn forget_all() {
    ANY.store(false, Ordering::Release);
    for (_, closure) in table().drain() {
        release(closure);
    }
}

thread_local! {
    /// Whether this thread shows values without their `Display` closures
    /// (`without_own_forms`).
    static PLAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` with values shown in their plain form, as if no type
/// implemented `Display`: for a thread that may not run the program's
/// code, a stop signal's (`rt_task_errors::unread_at_exit`).
pub(crate) fn without_own_forms<R>(f: impl FnOnce() -> R) -> R {
    let was = PLAIN.replace(true);
    let r = f();
    PLAIN.set(was);
    r
}

/// The text `display()` gives for the value `p` of type number `ty`, when
/// its type implements `Display`.
pub fn own_form(p: i64, ty: u32) -> Option<String> {
    if !ANY.load(Ordering::Acquire) || p == 0 || PLAIN.get() {
        return None;
    }
    let closure = table().get(&ty).copied()?;
    // SAFETY: the code generator compiled a `display` closure as
    // `fn(closure, value) -> String`, borrowing the closure and taking the
    // value (held once more here). `closure` isn't
    // retained for the call: its count isn't atomic, and any thread may
    // show a value. It stays alive all the same: the table lets go of a
    // closure only in `register`, at the program's start before any task,
    // and in `forget_all`, a freeing hook (`rt_end`) that runs after
    // `main` waited for every task and never while a stop's hooks run.
    #[allow(unsafe_code)]
    let f: extern "C-unwind" fn(i64, i64) -> i64 = unsafe { crate::shapes::closure_fn(closure) };
    retain(p);
    let text = f(closure, p);
    let shown = str_of(text);
    release(text);
    Some(shown)
}
