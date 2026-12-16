// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The functions native code calls, by the names and with the types the
//! LLVM backend gives them: addresses and lengths come as 64-bit numbers,
//! as on every other system, and are narrowed here. Everything goes out
//! through the board's `kv_board_write`; a panic ends with
//! `kv_board_halt(101)` (spec 10.19).

use crate::show::{self, Line};

unsafe extern "C" {
    fn kv_board_write(bytes: *const u8, len: usize);
    fn kv_board_halt(code: i32) -> !;
}

/// Writes `bytes` through the board, or into the text being written
/// (`kv_board_capture`).
pub(crate) fn write(bytes: &[u8]) {
    if crate::text::capture(bytes) {
        return;
    }
    // SAFETY: the board's function reads `len` bytes from `bytes`, which
    // is a live slice, and keeps nothing (spec 10.19).
    unsafe { kv_board_write(bytes.as_ptr(), bytes.len()) }
}

/// Ends the program with `code`.
pub(crate) fn halt(code: i32) -> ! {
    // SAFETY: the board's function takes a number and never returns.
    unsafe { kv_board_halt(code) }
}

/// The file table (KIR's `Program::path`), in the program's read-only
/// data: set once by `kv_start`, before any Kavach code runs, on the one
/// thread. An address and a length, 0 until then.
static FILES: [core::sync::atomic::AtomicUsize; 2] = [
    core::sync::atomic::AtomicUsize::new(0),
    core::sync::atomic::AtomicUsize::new(0),
];

/// The text the compiler keeps at `ptr`, `len` bytes long.
fn text<'a>(ptr: u64, len: u64) -> &'a str {
    if len == 0 {
        return "";
    }
    // SAFETY: the compiler passes the address and length of UTF-8 text
    // in the program's read-only data, which lives as long as it runs.
    let bytes = unsafe { core::slice::from_raw_parts(ptr as usize as *const u8, len as usize) };
    core::str::from_utf8(bytes).unwrap_or("?")
}

/// Keeps the file table, for the lines panics name.
#[unsafe(no_mangle)]
pub extern "C" fn kv_bare_files(ptr: u64, len: u64) {
    use core::sync::atomic::Ordering::Relaxed;
    FILES[0].store(ptr as usize, Relaxed);
    FILES[1].store(len as usize, Relaxed);
}

/// Starts a panic's message: what follows is printed after `panic: `,
/// through the board, even while text is being written.
#[unsafe(no_mangle)]
pub extern "C" fn kv_panic_start() {
    crate::text::kv_board_captured();
    write(b"panic: ");
}

/// Ends a panic's message with its place, and the program with 101.
#[unsafe(no_mangle)]
pub extern "C" fn kv_panic_finish(line: i32) -> ! {
    use core::sync::atomic::Ordering::Relaxed;
    let files = text(FILES[0].load(Relaxed) as u64, FILES[1].load(Relaxed) as u64);
    let (path, at) = show::location(files, line);
    let mut out = Line::default();
    use core::fmt::Write;
    let _ = write!(out, "\n  at {path}:{at}\n");
    write(out.as_bytes());
    halt(101)
}

/// Panics with `message` at `line` (spec 5.6).
pub(crate) fn panic_with(message: &str, line: i32) -> ! {
    kv_panic_start();
    if line & show::SECRET_LINE != 0 {
        let mut hidden = Line::default();
        let _ = crate::secret_text::hide_values(message, &mut hidden);
        write(hidden.as_bytes());
    } else {
        write(message.as_bytes());
    }
    kv_panic_finish(line)
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_panic(ptr: u64, len: u64, line: i32) -> ! {
    panic_with(text(ptr, len), line)
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_str(ptr: u64, len: u64) {
    write(text(ptr, len).as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_i64(v: i64) {
    let mut out = Line::default();
    show::int(&mut out, v, 3);
    write(out.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_u64(v: i64) {
    let mut out = Line::default();
    show::int(&mut out, v, 7);
    write(out.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_f64(v: f64) {
    let mut out = Line::default();
    show::float(&mut out, v);
    write(out.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_bool(v: i8) {
    write(if v != 0 { b"true" } else { b"false" });
}

/// A `Char` (code 11) or a `Float32` (code 12), in a 64-bit slot.
#[unsafe(no_mangle)]
pub extern "C" fn kv_print_value(slot: i64, code: i64, line: i32) {
    let mut out = Line::default();
    match code {
        11 => show::int(&mut out, slot, 11),
        12 => show::float32(&mut out, f32::from_bits(slot as u32)),
        _ => panic_with("this value can't be printed on a board yet", line),
    }
    write(out.as_bytes());
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_print_end() {
    write(b"\n");
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_overflow(op: i32, a: i64, b: i64, ty: i32, line: i32) -> ! {
    panic_with(show::overflow(op, a, b, ty).as_str(), line)
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_neg_overflow(a: i64, ty: i32, line: i32) -> ! {
    panic_with(show::neg_overflow(a, ty).as_str(), line)
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_div_zero(line: i32) -> ! {
    panic_with("division by zero", line)
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_stack_overflow(line: i32) -> ! {
    panic_with(
        "stack overflow: calls are nested too deeply (spec 3.8)",
        line,
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_bad_index(i: i64, n: i64, line: i32) -> ! {
    panic_with(show::bad_index(i, n).as_str(), line)
}

/// Checks that integer `bits`, of type `from`, fits in type `to`.
#[unsafe(no_mangle)]
pub extern "C" fn kv_check_int(bits: i64, from: i32, to: i32, line: i32) -> i64 {
    let value: i128 = match show::int_type(from).1 {
        true => bits as i128,
        false => bits as u64 as i128,
    };
    let (lo, hi) = show::range(to);
    if value < lo || value > hi {
        panic_with(show::doesnt_fit(bits, from, to).as_str(), line)
    }
    value as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_float_to_int(f: f64, to: i32, line: i32) -> i64 {
    let (lo, hi) = show::range(to);
    let t = if f < 0.0 {
        -((-f) as i128 as f64)
    } else {
        f as i128 as f64
    };
    if !f.is_finite() || t < lo as f64 || t > hi as f64 {
        let mut out = Line::default();
        show::float(&mut out, f);
        out.push(" doesn't fit in ");
        out.push(show::int_type(to).0);
        panic_with(out.as_str(), line)
    }
    t as i128 as i64
}
