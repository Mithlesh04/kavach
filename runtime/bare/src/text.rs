// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text kept by value (spec 10.19, `kavach_kir::by_value`): a
//! `String<max: n>` is written piece by piece, as `print` writes, but
//! into its room instead of through the board. While a text is being
//! written, everything printed goes into the room as far as it fits;
//! the bytes that don't fit are counted, so the program can say how long
//! the text was. One thread runs the program's code, and a task switch
//! never comes between the start and the end of one text.

use core::sync::atomic::AtomicBool;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering::Relaxed;

/// Whether a text is being written, its room's address and size, and how
/// many bytes it has so far.
static ON: AtomicBool = AtomicBool::new(false);
static ROOM: AtomicUsize = AtomicUsize::new(0);
static SIZE: AtomicUsize = AtomicUsize::new(0);
static LEN: AtomicUsize = AtomicUsize::new(0);

/// `bytes` written into the text being written, if one is: whether it
/// took them.
pub(crate) fn capture(bytes: &[u8]) -> bool {
    if !ON.load(Relaxed) {
        return false;
    }
    let (room, size, len) = (ROOM.load(Relaxed), SIZE.load(Relaxed), LEN.load(Relaxed));
    let fit = size.saturating_sub(len).min(bytes.len());
    if fit > 0 {
        // SAFETY: the generated code gives the address of a room of
        // `size` bytes in a frame that lives while the text is written
        // (`RtOp::BoardBuffer`); `len + fit <= size`. The bytes may be
        // read from the same room, so the copy allows overlap.
        unsafe { core::ptr::copy(bytes.as_ptr(), (room + len) as *mut u8, fit) }
    }
    LEN.store(len + bytes.len(), Relaxed);
    true
}

/// Starts writing a text into the `size` bytes at `room`, from byte
/// `len` on.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_capture(room: u64, size: u64, len: u64) {
    ROOM.store(room as usize, Relaxed);
    SIZE.store(size as usize, Relaxed);
    LEN.store(len as usize, Relaxed);
    ON.store(true, Relaxed);
}

/// Stops writing the text: how many bytes it has, those that didn't fit
/// its room counted too.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_captured() -> i64 {
    ON.store(false, Relaxed);
    LEN.load(Relaxed) as i64
}

/// Prints the `len` bytes at `at`: text kept by value.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_text(at: u64, len: u64) {
    if len == 0 {
        return;
    }
    // SAFETY: the generated code gives the address and length of text
    // in a live room or in the program's read-only data.
    let bytes = unsafe { core::slice::from_raw_parts(at as usize as *const u8, len as usize) };
    crate::exports::write(bytes);
}

/// The `len` bytes at `at`: text kept by value.
fn bytes<'a>(at: i64, len: i64) -> &'a [u8] {
    if len <= 0 {
        return &[];
    }
    // SAFETY: the generated code gives the address and length of text
    // in a live room or in the program's read-only data.
    unsafe { core::slice::from_raw_parts(at as usize as *const u8, len as usize) }
}

/// Whether two texts have the same bytes (`a == b`).
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_text_eq(a: i64, a_len: i64, b: i64, b_len: i64) -> i64 {
    i64::from(bytes(a, a_len) == bytes(b, b_len))
}

/// How many characters a text has (`s.len()`).
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_text_chars(at: i64, len: i64) -> i64 {
    crate::text_read::chars(bytes(at, len)) as i64
}

/// Whether `part` starts (`kind` 0), ends (1) or is in (2) the text;
/// a `part_len` of -1 makes `part` a `Char`.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_text_has(kind: i64, at: i64, len: i64, part: i64, part_len: i64) -> i64 {
    let mut one = [0u8; 4];
    let part = match part_len {
        -1 => char::from_u32(part as u32)
            .unwrap_or('\u{fffd}')
            .encode_utf8(&mut one)
            .as_bytes(),
        _ => bytes(part, part_len),
    };
    i64::from(crate::text_read::has(kind, bytes(at, len), part))
}

/// The byte where character `k` of the text starts, clamped to it.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_text_offset(at: i64, len: i64, k: i64) -> i64 {
    crate::text_read::offset(bytes(at, len), k) as i64
}

/// The character at byte `p` of the text.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_char_at(at: i64, len: i64, p: i64) -> i64 {
    crate::text_read::char_at(bytes(at, len), p as usize) as i64
}

/// How many bytes the character at byte `p` of the text takes.
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_char_width(at: i64, len: i64, p: i64) -> i64 {
    crate::text_read::width(bytes(at, len), p as usize) as i64
}

/// Prints the text between `"`s, as inside a record (spec 1.11).
#[unsafe(no_mangle)]
pub extern "C" fn kv_board_quoted(at: i64, len: i64) {
    let text = core::str::from_utf8(bytes(at, len)).unwrap_or("?");
    crate::text_read::quoted(text, &mut |b| crate::exports::write(b));
}
