// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text in native code: making it, printing values into it (string
//! interpolation), its length, comparing and joining it (`+`, which grows
//! text with one holder in place, spec 6.1). Split from `rt_data.rs`,
//! which re-exports these.

use crate::display::{append_display, display};
use crate::equality::compare;
use crate::heap::{Data, new_str, obj, release, str_of, unique, with_str};
use crate::rt::{text, type_of};
use crate::send::crossed::shown_at;

/// A new text of type `code` holding a text constant.
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live as long as the
/// program: a text constant the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_str_new(ptr: *const u8, len: usize, code: i64) -> i64 {
    // SAFETY: the caller's promise above.
    crate::heap::new_text(unsafe { text(ptr, len) }, type_of(code))
}

/// Whether the text `p`, which the caller keeps, is a text constant: no
/// object is made for the constant.
///
/// # Safety
/// As for `kv_str_new`.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_str_same(p: i64, ptr: *const u8, len: usize) -> i8 {
    // SAFETY: the caller's promise above.
    let constant = unsafe { text(ptr, len) };
    with_str(p, |s| s == constant) as i8
}

/// Appends the printed form of a value to the text `acc` (0 starts new
/// text), for the template at `line`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_format(
    acc: i64,
    slot: i64,
    code: i64,
    str_code: i64,
    line: i32,
) -> i64 {
    let ty = type_of(code);
    // Let go of even when showing it panics (spec 6.2).
    let held = crate::rc::Owned(slot, ty);
    let add = |s: &mut crate::text::Text| shown_at(line, || append_display(s, slot, ty));
    let acc = format_into(acc, str_code, add);
    drop(held);
    if ty.is_ref() {
        crate::walks::check(line);
    }
    acc
}

/// The number of characters of text `p` (borrowed): `len()` (spec 2.2).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_str_len(p: i64) -> i64 {
    with_str(p, |s| {
        if s.is_ascii() {
            s.len()
        } else {
            s.chars().count()
        }
    }) as i64
}

/// Appends constant text to the text `acc` (0 starts new text).
///
/// # Safety
/// `ptr` points to `len` bytes of valid UTF-8 that live as long as the
/// program: a text constant the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_format_text(
    acc: i64,
    ptr: *const u8,
    len: usize,
    str_code: i64,
) -> i64 {
    // SAFETY: the caller's promise above.
    let text = unsafe { text(ptr, len) };
    format_into(acc, str_code, |s| s.push_str(text))
}

/// Text being built by string interpolation: `acc` (0 starts new text),
/// with `add` appending to it. The text is only ever held here, so it
/// grows in place.
pub(crate) fn format_into(
    acc: i64,
    str_code: i64,
    add: impl FnOnce(&mut crate::text::Text),
) -> i64 {
    let acc = if acc == 0 {
        crate::heap::alloc(
            type_of(str_code),
            Data::Str(crate::text::Text::with_capacity(0)),
        )
    } else {
        unique(acc)
    };
    // The text so far is let go of if `add` panics.
    let held = crate::rc::Owned(acc, type_of(str_code));
    if let Data::Str(s) = &mut *crate::heap::data(acc).borrow_mut() {
        add(s);
    }
    held.done();
    acc
}

/// Prints a value, for the `print` at `line`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_print_value(slot: i64, code: i64, line: i32) {
    let ty = type_of(code);
    let held = crate::rc::Owned(slot, ty);
    let shown = shown_at(line, || display(slot, ty, true));
    drop(held);
    crate::walks::check(line);
    crate::rt::print_piece(&shown);
}

/// -1, 0 or 1, comparing two texts.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_cmp(a: i64, b: i64) -> i64 {
    let order = compare(a, b) as i64;
    release(a);
    release(b);
    crate::walks::check(0);
    order
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_concat(a: i64, b: i64) -> i64 {
    // Text with no other holder grows in place (spec 6.1), so `s += part`
    // in a loop copies each part once, not the whole text each time.
    // A view (spec 2.18) is never grown: its text is copied below.
    if obj(a).rc == 1 && a != b {
        let grown = match &mut *crate::heap::data(a).borrow_mut() {
            Data::Str(s) => {
                with_str(b, |more| s.push_str(more));
                true
            }
            _ => false,
        };
        if grown {
            release(b);
            return a;
        }
    }
    let ty = obj(a).ty();
    let joined = str_of(a) + &str_of(b);
    release(a);
    release(b);
    new_str(joined, ty)
}
