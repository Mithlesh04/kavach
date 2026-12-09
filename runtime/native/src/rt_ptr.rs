// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Raw memory for `unsafe` code (spec 6.4) and text passed to C (10.7).
//! The memory is C's own (`calloc` and `free`), so C code may free what
//! Kavach allocated and the other way round, when both use the same C
//! library: on Windows a C library built with the static C runtime
//! (`/MT`) has a heap of its own (spec 10.7). Reads and writes through a
//! `Ptr` don't come here: the backends load and store in place
//! (`compiler/lower/src/lower_ptr.rs`).

use crate::heap::release;
use crate::rt::panic_with;
use crate::shapes::with_str;
use kavach_kir::RtOp;

unsafe extern "C" {
    fn calloc(count: usize, size: usize) -> *mut std::ffi::c_void;
    fn free(p: *mut std::ffi::c_void);
}

/// `alloc(a)` of items of `b` bytes; `free(a)`; the text `a` (owned)
/// copied for C, with a zero byte after it, or as UTF-16; C's text at
/// `a`, UTF-8, ANSI or UTF-16, as an optional text of type `code`.
pub fn ptr_op(op: RtOp, a: i64, b: i64, code: i64, line: i32) -> i64 {
    match op {
        RtOp::PtrReadText | RtOp::PtrReadTextAnsi => {
            if a == 0 {
                return 0;
            }
            // SAFETY: none possible: the program promised, inside
            // `unsafe`, that `a` points to text ending in a zero byte
            // (spec 6.4).
            let bytes = unsafe { std::ffi::CStr::from_ptr(a as *const std::ffi::c_char) };
            let bytes = bytes.to_bytes();
            let ansi = match op {
                RtOp::PtrReadTextAnsi if !bytes.is_ascii() => ansi_text(bytes, line),
                _ => None,
            };
            let text = match (ansi, std::str::from_utf8(bytes)) {
                (Some(text), _) => std::borrow::Cow::Owned(text),
                (None, Ok(text)) => std::borrow::Cow::Borrowed(text),
                (None, Err(_)) => panic_with("text from C that isn't UTF-8 (spec 6.4)", line),
            };
            let ty = match crate::shapes::shape(crate::rt::type_of(code)) {
                kavach_kir::Shape::Optional(t) => *t,
                _ => crate::rt::type_of(code),
            };
            crate::shapes::new_text(&text, ty)
        }
        RtOp::PtrAlloc => {
            let (Ok(count), Ok(size)) = (usize::try_from(a), usize::try_from(b)) else {
                panic_with(&format!("`alloc` of {a} items"), line);
            };
            // SAFETY: `calloc` takes any sizes, and says when it can't.
            let p = unsafe { calloc(count.max(1), size) };
            if p.is_null() {
                panic_with(
                    &format!("out of memory: `alloc` of {count} items of {size} bytes"),
                    line,
                );
            }
            p as i64
        }
        RtOp::PtrFree => {
            // SAFETY: none, and none is possible: `free` is `unsafe` in
            // Kavach too, and the program promised `a` came from `calloc`
            // or C (spec 6.4).
            unsafe { free(a as *mut std::ffi::c_void) };
            0
        }
        RtOp::PtrBytes => c_bytes(a, line),
        RtOp::PtrText16 => c_copy16(a, line),
        RtOp::PtrReadText16 => {
            if a == 0 {
                return 0;
            }
            let units = c_units(a);
            let Ok(text) = String::from_utf16(&units) else {
                panic_with("text from C that isn't UTF-16 (spec 6.4)", line);
            };
            let ty = match crate::shapes::shape(crate::rt::type_of(code)) {
                kavach_kir::Shape::Optional(t) => *t,
                _ => crate::rt::type_of(code),
            };
            crate::shapes::new_text(&text, ty)
        }
        RtOp::PtrReadBytes => {
            let n = usize::try_from(b).unwrap_or(0);
            let data = if a == 0 || n == 0 {
                Vec::new()
            } else {
                // SAFETY: none possible: the program promised, inside
                // `unsafe`, that `a` points to `n` readable bytes (6.4).
                unsafe { std::slice::from_raw_parts(a as *const u8, n).to_vec() }
            };
            crate::rt_bytes::new_bytes(data, crate::rt::type_of(code))
        }
        _ => c_copy(a, line),
    }
}

/// C's text `bytes` in the system's ANSI code page (spec 10.7): Windows
/// converts it, a byte the code page has no character for becoming its
/// stand-in character.
#[cfg(windows)]
fn ansi_text(bytes: &[u8], line: i32) -> Option<String> {
    use windows_sys::Win32::Globalization::{CP_ACP, MultiByteToWideChar};
    let Ok(len) = i32::try_from(bytes.len()) else {
        panic_with("text from C longer than 2 GB (spec 10.7)", line);
    };
    // SAFETY: `bytes` holds `len` bytes; no output asks only how many
    // UTF-16 units the text takes.
    let n = unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0) };
    let mut units = vec![0u16; usize::try_from(n).unwrap_or(0)];
    // SAFETY: `units` has room for the `n` units asked for.
    let n = unsafe { MultiByteToWideChar(CP_ACP, 0, bytes.as_ptr(), len, units.as_mut_ptr(), n) };
    units.truncate(usize::try_from(n).unwrap_or(0));
    Some(String::from_utf16_lossy(&units))
}

/// On other systems C's text is UTF-8, read as `p.text()` reads it (spec
/// 10.7).
#[cfg(not(windows))]
fn ansi_text(_bytes: &[u8], _line: i32) -> Option<String> {
    None
}

/// The bytes `a` (owned) copied for C; C reads only as many as it is told.
fn c_bytes(a: i64, line: i32) -> i64 {
    let data = crate::rt_bytes::with_bytes(a, <[u8]>::to_vec);
    release(a);
    // SAFETY: `calloc` gives at least one zeroed byte or null; the copy
    // fills `data.len()` of them.
    unsafe {
        let p = calloc(data.len().max(1), 1).cast::<u8>();
        if p.is_null() {
            panic_with("out of memory: bytes passed to C", line);
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
        p as i64
    }
}

/// The text `a` (owned) copied for C, with a zero byte after it.
fn c_copy(a: i64, line: i32) -> i64 {
    let text = with_str(a, |s| s.as_bytes().to_vec());
    release(a);
    if text.contains(&0) {
        panic_with("text passed to C has a zero byte in it (spec 10.7)", line);
    }
    // SAFETY: `calloc` gives `len + 1` zeroed bytes or null; the copy
    // fills all but the last, which stays the zero C needs.
    unsafe {
        let p = calloc(text.len() + 1, 1).cast::<u8>();
        if p.is_null() {
            panic_with("out of memory: text passed to C", line);
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
        p as i64
    }
}

/// The UTF-16 units at `a`, up to the first zero unit.
fn c_units(a: i64) -> Vec<u16> {
    let p = a as *const u16;
    let mut n = 0;
    // SAFETY: none possible: the program promised, inside `unsafe`, that
    // `a` points to UTF-16 text ending in a zero unit (spec 6.4).
    unsafe {
        while p.add(n).read_unaligned() != 0 {
            n += 1;
        }
        (0..n).map(|i| p.add(i).read_unaligned()).collect()
    }
}

/// The text `a` (owned) copied for C as UTF-16, with a zero unit after
/// it (spec 10.7).
fn c_copy16(a: i64, line: i32) -> i64 {
    let units: Vec<u16> = with_str(a, |s| s.encode_utf16().collect());
    release(a);
    if units.contains(&0) {
        panic_with(
            "text passed to C has a zero character in it (spec 10.7)",
            line,
        );
    }
    // SAFETY: `calloc` gives `len + 1` zeroed units or null; the copy
    // fills all but the last, which stays the zero C needs.
    unsafe {
        let p = calloc(units.len() + 1, 2).cast::<u16>();
        if p.is_null() {
            panic_with("out of memory: text passed to C", line);
        }
        std::ptr::copy_nonoverlapping(units.as_ptr(), p, units.len());
        p as i64
    }
}

/// A `String` argument of a library's exported function (spec 10.10):
/// the caller's C text, copied into a new text of type `code`.
///
/// # Safety
/// `p` is null (a panic) or points to text ending in a zero byte, as C's
/// caller promises.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_lib_text_in(p: i64, code: i64) -> i64 {
    if p == 0 {
        panic_with(
            "a library function got a null pointer for text (spec 10.10)",
            0,
        );
    }
    // SAFETY: the caller's promise above; `p` isn't null.
    let bytes = unsafe { std::ffi::CStr::from_ptr(p as *const std::ffi::c_char) };
    let Ok(text) = bytes.to_str() else {
        panic_with(
            "text given to a library function isn't UTF-8 (spec 10.10)",
            0,
        );
    };
    crate::shapes::new_text(text, crate::rt::type_of(code))
}

/// A `String` result of a library's exported function (owned): a C copy,
/// which the caller gives back to `kv_lib_free`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_text_out(p: i64) -> i64 {
    c_copy(p, 0)
}

thread_local! {
    /// The text of the last error a library function failed with on this
    /// thread (decision 0035).
    static LAST_ERROR: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// A library function failed with `error` (owned): its number for C,
/// the variant counting from 1 (1 for an error that isn't a union), and
/// its text kept for `<package>_last_error` (spec 10.10).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_error(error: i64) -> i64 {
    let ty = crate::heap::obj(error).ty();
    let code = match crate::shapes::shape(ty) {
        kavach_kir::Shape::Union { .. } => i64::from(crate::heap::tag_of(error)) + 1,
        _ => 1,
    };
    let text = crate::display::show_error(error);
    release(error);
    LAST_ERROR.set(Some(text));
    code
}

/// Keeps `text` as the calling thread's last library error.
pub(crate) fn set_last_error(text: String) {
    LAST_ERROR.set(Some(text));
}

/// `<package>_last_error`: the calling thread's last error as C text,
/// for `<package>_free`, or null before any.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_last_error() -> i64 {
    let last = LAST_ERROR.with_borrow(|e| e.clone());
    let Some(text) = last else {
        return 0;
    };
    // SAFETY: `calloc` gives `len + 1` zeroed bytes or null; the copy
    // fills all but the last, which stays the zero C needs.
    unsafe {
        let p = calloc(text.len() + 1, 1).cast::<u8>();
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
        }
        p as i64
    }
}

/// `<package>_free`: frees text a library gave (spec 10.10).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_lib_free(p: i64) {
    if p != 0 {
        // SAFETY: none possible: the caller promised `p` came from this
        // library's `kv_lib_text_out`, which got it from `calloc`.
        unsafe { free(p as *mut std::ffi::c_void) };
    }
}
