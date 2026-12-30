// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Run-time functions that native code calls: printing, panics and the
//! stack limit. Their output must match the interpreter exactly (decision 0014):
//! the conformance cross-check compares the two.

use kavach_kir::Type;
use std::io::Write;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The program's files: (first line in the program, path, whether it is
/// a standard library module), by first line.
static FILES: OnceLock<Vec<(i32, String, bool)>> = OnceLock::new();

thread_local! {
    /// The line of the program's call into the standard library that
    /// runs now on this thread, or 0 (`RtOp::CallLineSwap`).
    static CALL_LINE: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// Sets the line of the program's call into the standard library that
/// runs now; gives the line it was.
pub(crate) fn call_line(line: i32) -> i32 {
    CALL_LINE.with(|c| c.replace(line))
}

/// The lowest stack address generated code may reach: below it, a call
/// is a stack overflow, a panic (spec 3.8). Each function compares the
/// stack pointer with it on entry and calls `kv_stack_overflow` below it.
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static kv_stack_limit: AtomicUsize = AtomicUsize::new(0);

/// 1 when `main` must free its objects before it returns: only when
/// leaks are checked (`KAVACH_CHECK_LEAKS`). Otherwise the operating
/// system takes back all memory at once when the program ends, so
/// freeing millions of objects one by one would be wasted work.
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static kv_free_at_exit: AtomicUsize = AtomicUsize::new(0);

/// In a program built by `kavach build`, tasks run on several threads at
/// once (decision 0020), so each thread has its own stack limit: a
/// thread-local the generated module defines, whose address this
/// function gives, for the thread that calls it. The generated `main`
/// passes it to `kv_main`. Without it (`kavach run --native`), tasks take
/// turns and the global above is enough.
static LIMIT_SLOT: OnceLock<extern "C-unwind" fn() -> *mut usize> = OnceLock::new();

/// Whether tasks may run on several threads at once (`LIMIT_SLOT`).
static PARALLEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_limit_slot(slot: extern "C-unwind" fn() -> *mut usize) {
    let _ = LIMIT_SLOT.set(slot);
    PARALLEL.store(true, Ordering::Relaxed);
}

/// Whether tasks may run on several threads at once: then the pool and
/// the stack limit are per thread.
pub fn parallel() -> bool {
    PARALLEL.load(Ordering::Relaxed)
}

/// Room left below the limit for the runtime's own calls.
const STACK_RESERVE: usize = 8 * 1024 * 1024;

/// Sets the stack limit for the current thread, which has a stack of
/// `size` bytes and is about to run generated code: a thread of the
/// program's, which C may call callbacks on (`rt_c_threads.rs`).
pub fn set_stack_limit(size: usize) {
    crate::rt_c_threads::mark_ours();
    set_stack_use(size - STACK_RESERVE);
}

/// Puts back a task's stack limit, kept while another task ran on this
/// thread (`rt_coroutines.rs`). `shared`: also the one limit all threads
/// read when tasks take turns (`kavach run --native`), which belongs to
/// the task whose turn it is, maybe on another thread.
pub fn restore_stack_limit(limit: usize, shared: bool) {
    if shared {
        kv_stack_limit.store(limit, Ordering::Relaxed);
    }
    if let Some(slot) = LIMIT_SLOT.get() {
        // SAFETY: as in `set_stack_use`.
        #[allow(unsafe_code)]
        unsafe {
            *slot() = limit;
        }
    }
}

/// Sets the stack limit for the current thread: generated code may use
/// `usable` bytes below here, and the rest of the thread's stack is left
/// for the runtime.
pub fn set_stack_use(usable: usize) {
    let here = 0u8;
    let top = std::ptr::addr_of!(here) as usize;
    let limit = top.saturating_sub(usable);
    kv_stack_limit.store(limit, Ordering::Relaxed);
    if let Some(slot) = LIMIT_SLOT.get() {
        // SAFETY: the generated module's function gives the address of
        // this thread's own limit, a thread-local `i64` that lives as long
        // as the thread.
        #[allow(unsafe_code)]
        unsafe {
            *slot() = limit;
        }
    }
    // Each task's thread has its own stack (`rt_tasks.rs`).
    crate::rt_tasks::LIMIT.set(limit);
}

/// Sets the file table: `first line<TAB>path` per file (KIR's
/// `Program::path`), with `<TAB>std` after a standard library module's,
/// or a plain path for a single file.
pub fn set_path(table: &str) {
    let files = table
        .lines()
        .map(|l| {
            let mut parts = l.split('\t');
            match (parts.next(), parts.next()) {
                (Some(n), Some(p)) => {
                    let std = parts.next() == Some("std");
                    (n.parse().unwrap_or(1), p.to_string(), std)
                }
                _ => (1, l.to_string(), false),
            }
        })
        .collect();
    let _ = FILES.set(files);
}

/// The program's main file, as messages show it: the first file.
pub fn main_file() -> &'static str {
    FILES
        .get()
        .and_then(|f| f.first())
        .map_or("", |f| f.1.as_str())
}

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

/// The type codes are the compiler's (`kavach_kir::TYPE_CODES`), so the
/// two sides can never drift apart.
pub use kavach_kir::type_code;

pub fn type_of(code: i64) -> Type {
    if code >= 100 {
        return Type::Ref((code - 100) as u32);
    }
    kavach_kir::TYPE_CODES
        .get(code as usize)
        .copied()
        .unwrap_or(Type::I64)
}

pub fn out(text: &str) {
    crate::rt_tasks::turn();
    let _ = std::io::stdout().lock().write_all(text.as_bytes());
}

thread_local! {
    /// The line the running task's `print` is making, with tasks on all
    /// cores: it is written whole at its end, so tasks on other cores
    /// never print into the middle of it (decision 0049). Moved with the
    /// task when coroutines switch (`rt_coroutines.rs`).
    static LINE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Puts `s` in place of this thread's line being printed, giving that one.
pub(crate) fn swap_line(s: String) -> String {
    LINE.replace(s)
}

/// A piece of what `print` prints: on one core written at once, as the
/// turn orders it; on all cores kept for the line's end.
pub(crate) fn print_piece(text: &str) {
    piece(text)
}

fn piece(text: &str) {
    if kavach_runtime_core::tasks::many_workers() {
        crate::rt_tasks::turn();
        LINE.with(|l| l.borrow_mut().push_str(text));
    } else {
        out(text);
    }
}

/// A panic unwinding to the start of its task (decision 0065): the error
/// `.wait()` on the task gives.
pub(crate) struct TaskPanic(pub(crate) String);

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
    // In a library function that gives errors to C, too (spec 10.10).
    if crate::rt_task_errors::in_spawned_task() || crate::lib_calls::guarded() {
        crate::send::keep_lent();
        eprintln!("panic: {message}\n  at {path}:{line}{inside}");
        let why = format!("panicked: {message} at {path}:{line}");
        kavach_runtime_core::tasks::panic_shown(&why);
        std::panic::resume_unwind(Box::new(TaskPanic(why)));
    }
    crate::rt_end::run_at_exit();
    eprintln!("panic: {message}\n  at {path}:{line}{inside}");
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

/// Shows `bits` as a value of integer type `t`.
pub fn show_int(bits: i64, t: Type) -> String {
    // A `Char` converted to a number shows as itself: `é` (spec 2.1).
    if t == Type::Char {
        return char::from_u32(bits as u32).map_or_else(|| bits.to_string(), String::from);
    }
    if t.is_signed() {
        bits.to_string()
    } else {
        (bits as u64).to_string()
    }
}

pub use kavach_runtime_core::format_float;

/// Text from native code: a pointer to UTF-8 bytes and their length.
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live for `'a`. Native
/// code passes only string constants that the code generator leaked for
/// the life of the program, copied from Rust strings.
#[allow(unsafe_code)]
pub(crate) unsafe fn text<'a>(ptr: *const u8, len: usize) -> &'a str {
    // SAFETY: the caller's promise above.
    unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(ptr, len)) }
}

/// Prints a text constant.
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live as long as the
/// program: a text constant the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_print_str(ptr: *const u8, len: usize) {
    // SAFETY: the caller's promise above.
    piece(unsafe { text(ptr, len) });
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_i64(v: i64) {
    piece(&v.to_string());
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_u64(v: u64) {
    piece(&v.to_string());
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_f64(v: f64) {
    piece(&format_float(v));
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_bool(v: i8) {
    piece(if v != 0 { "true" } else { "false" });
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_end() {
    if kavach_runtime_core::tasks::many_workers() {
        let mut line = LINE.take();
        line.push('\n');
        out(&line);
    } else {
        out("\n");
    }
}

/// Panics with a text constant as the message.
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live as long as the
/// program: a text constant the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_panic(ptr: *const u8, len: usize, line: i32) {
    // SAFETY: the caller's promise above.
    panic_with(unsafe { text(ptr, len) }, line)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_overflow(op: i32, a: i64, b: i64, ty: i32, line: i32) {
    let t = type_of(ty as i64);
    // Shifts come as their first character.
    let op = match char::from_u32(op as u32).unwrap_or('?') {
        '<' => "<<".to_string(),
        '>' => ">>".to_string(),
        c => c.to_string(),
    };
    panic_with(
        &format!(
            "integer overflow: {} {op} {} doesn't fit in {}",
            show_int(a, t),
            show_int(b, t),
            t.kavach_name()
        ),
        line,
    )
}

/// `a ** b` in whole numbers of type `t` (spec 1.8), panicking as `*`
/// does when the result doesn't fit.
pub(crate) fn int_pow(a: i64, b: i64, t: Type, line: i32) -> i64 {
    let wide = |v: i64| {
        if t.is_signed() {
            v as i128
        } else {
            v as u64 as i128
        }
    };
    let (x, y) = (wide(a), wide(b));
    if y < 0 {
        panic_with(
            &format!("{x} ** {y}: a whole number to a negative power isn't whole; use floats"),
            line,
        )
    }
    let bits = t.bits();
    let (lo, hi) = if t.is_signed() {
        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
    } else {
        (0, (1i128 << bits) - 1)
    };
    match kavach_runtime_core::int_pow(x, y) {
        Some(n) if (lo..=hi).contains(&n) => n as i64,
        _ => panic_with(
            &format!(
                "integer overflow: {x} ** {y} doesn't fit in {}",
                t.kavach_name()
            ),
            line,
        ),
    }
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_neg_overflow(a: i64, ty: i32, line: i32) {
    let t = type_of(ty as i64);
    panic_with(
        &format!(
            "integer overflow: -({}) doesn't fit in {}",
            show_int(a, t),
            t.kavach_name()
        ),
        line,
    )
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_div_zero(line: i32) {
    panic_with("division by zero", line)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_fmod(a: f64, b: f64) -> f64 {
    a % b
}

/// Checks that integer `bits` (of type `from`) fits in type `to`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_check_int(bits: i64, from: i32, to: i32, line: i32) -> i64 {
    let (from, to) = (type_of(from as i64), type_of(to as i64));
    let value: i128 = if from.is_signed() {
        bits as i128
    } else {
        bits as u64 as i128
    };
    let (lo, hi) = range(to);
    if value < lo || value > hi {
        panic_with(
            &format!(
                "{} doesn't fit in {}",
                show_int(bits, from),
                to.kavach_name()
            ),
            line,
        )
    }
    value as i64
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_float_to_int(f: f64, to: i32, line: i32) -> i64 {
    let to = type_of(to as i64);
    let (lo, hi) = range(to);
    let t = f.trunc();
    // `hi + 1` is a power of two, so the float compares with it exactly:
    // `hi as f64` rounds up to it, and 2⁶³ would pass as `Int`.
    if !t.is_finite() || t < lo as f64 || t >= (hi + 1) as f64 {
        panic_with(
            &format!("{} doesn't fit in {}", format_float(f), to.kavach_name()),
            line,
        )
    }
    t as i128 as i64
}

pub fn range(t: Type) -> (i128, i128) {
    match t {
        Type::I8 => (i8::MIN as i128, i8::MAX as i128),
        Type::I16 => (i16::MIN as i128, i16::MAX as i128),
        Type::I32 => (i32::MIN as i128, i32::MAX as i128),
        Type::U8 => (0, u8::MAX as i128),
        Type::U16 => (0, u16::MAX as i128),
        Type::U32 => (0, u32::MAX as i128),
        Type::U64 => (0, u64::MAX as i128),
        _ => (i64::MIN as i128, i64::MAX as i128),
    }
}

/// A call went below the stack limit.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_stack_overflow(line: i32) {
    panic_with(
        "stack overflow: calls are nested too deeply (spec 3.8)",
        line,
    )
}

pub fn flush() {
    let _ = std::io::stdout().flush();
}
