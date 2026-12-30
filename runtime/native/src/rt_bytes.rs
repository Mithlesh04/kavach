// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Bytes` in native code (spec 2.13), as in the interpreter
//! (`compiler/interp/src/bytes.rs`): raw data kept in one buffer, one
//! byte per byte.

use crate::heap::{Data, alloc, alloc_slots, release};
use crate::rt::{panic_with, type_of};
use crate::shapes::{first_of, shape, with_str};
use kavach_kir::{RtOp, Shape, Type};

/// A new `Bytes` object of type `ty`.
pub fn new_bytes(b: Vec<u8>, ty: Type) -> i64 {
    alloc(ty, Data::Bytes(b))
}

/// The bytes of `p` (borrowed).
pub fn with_bytes<R>(p: i64, f: impl FnOnce(&[u8]) -> R) -> R {
    match &*crate::heap::data(p).borrow() {
        Data::Bytes(b) => f(b),
        Data::Words(w) => f(&words_as_bytes(&w.0)[..w.1]),
        Data::Mapped(m) => f(m.bytes()),
        _ => f(&[]),
    }
}

/// The bytes `range(len)` of `p` as text, in an optional of type `ty`:
/// 0 (`none`) when they aren't UTF-8. Copied once, straight from the
/// bytes. A mapped file's bytes are copied first and the copy checked:
/// another program can change them between two reads (spec 14.3), so
/// bytes checked in place and then copied might not be the bytes checked.
fn text_of(p: i64, ty: Type, range: impl FnOnce(usize) -> std::ops::Range<usize>) -> i64 {
    let Shape::Optional(inner) = shape(ty) else {
        return 0;
    };
    let mapped = matches!(&*crate::heap::data(p).borrow(), Data::Mapped(_));
    with_bytes(p, |d| {
        let d = &d[range(d.len())];
        if mapped {
            return String::from_utf8(d.to_vec()).map_or(0, |t| crate::shapes::new_str(t, *inner));
        }
        std::str::from_utf8(d).map_or(0, |t| crate::shapes::new_text(t, *inner))
    })
}

/// A new `Bytes` object of type `ty` holding the mapped file `m`.
pub fn new_mapped(m: std::sync::Arc<crate::rt_map::Mapping>, ty: Type) -> i64 {
    alloc(ty, Data::Mapped(m))
}

/// A new `Bytes` of type `code` over an embedded file's bytes (spec
/// 10.16), read in place in the program's read-only data: no copy.
///
/// # Safety
/// `ptr` points to `len` bytes that live as long as the program and never
/// change: a blob the code generator wrote.
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_bytes_embedded(ptr: *const u8, len: usize, code: i64) -> i64 {
    // SAFETY: the caller's promise above.
    let data = unsafe { crate::rt_map::Mapping::fixed(ptr, len) };
    new_mapped(std::sync::Arc::new(data), type_of(code))
}

/// A new `Bytes` object of type `ty` holding `len` bytes in `words`.
pub fn new_words(words: Vec<u64>, len: usize, ty: Type) -> i64 {
    alloc(ty, Data::Words(Box::new((words, len))))
}

#[allow(unsafe_code)]
fn words_as_bytes(words: &[u64]) -> &[u8] {
    // SAFETY: any `u64` can be read as 8 bytes, and a byte's alignment is 1.
    unsafe { std::slice::from_raw_parts(words.as_ptr() as *const u8, words.len() * 8) }
}

/// The `Bytes` type of the program (for `"…".bytes()`).
fn bytes_type() -> Type {
    first_of(&Shape::Bytes)
}

/// The `Bytes` ops (operands owned). `code` is the result type.
pub fn bytes_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    let result = type_of(code);
    if matches!(op, RtOp::BytesOfNumber) {
        // `a` is the number, `b` the flag, `c` its size: no bytes to let go.
        let mut out = (a as u64).to_le_bytes()[..c.clamp(1, 8) as usize].to_vec();
        if b != 0 {
            out.reverse();
        }
        return new_bytes(out, result);
    }
    if matches!(op, RtOp::BytesWrite) {
        return write_over(a, b, c, result, line);
    }
    if matches!(op, RtOp::BytesPushVarint | RtOp::BytesPushSvarint) {
        let mut piece = Vec::new();
        match op {
            RtOp::BytesPushVarint => kavach_runtime_core::push_varint(&mut piece, b as u64),
            _ => kavach_runtime_core::push_svarint(&mut piece, b),
        }
        return grow(a, &piece, result);
    }
    if matches!(op, RtOp::BytesOfList) {
        let out = numbers_as_bytes(a, b != 0, c.clamp(1, 8) as usize);
        release(a);
        return new_bytes(out, result);
    }
    let out = match op {
        RtOp::BytesNew => new_bytes(list_bytes(a), result),
        RtOp::StrBytes => new_bytes(with_str(a, |s| s.as_bytes().to_vec()), bytes_type()),
        RtOp::BytesAt => {
            let at = with_bytes(a, |d| {
                usize::try_from(b).ok().and_then(|i| d.get(i).copied())
            });
            match at {
                Some(x) => x as i64,
                None => {
                    let n = with_bytes(a, <[u8]>::len);
                    release(a);
                    panic_with(
                        &kavach_runtime_core::bytes_index_panic(i128::from(b), n),
                        line,
                    )
                }
            }
        }
        RtOp::BytesLen => with_bytes(a, <[u8]>::len) as i64,
        RtOp::BytesGet => {
            let at = with_bytes(a, |d| {
                usize::try_from(b).ok().and_then(|i| d.get(i).copied())
            });
            crate::rt_data::optional(at.map(|x| x as i64), code)
        }
        RtOp::BytesTextRange => text_of(a, result, |len| {
            let clamp = |n: i64| n.clamp(0, len as i64) as usize;
            let (start, end) = (clamp(b), clamp(c));
            start..end.max(start)
        }),
        RtOp::BytesText => text_of(a, result, |len| 0..len),
        RtOp::BytesCrc32c => {
            let crc = with_bytes(a, crc32c_fast);
            crate::heap::release(a);
            return crc as i64;
        }
        RtOp::BytesXxhash64 => {
            let h = with_bytes(a, kavach_runtime_core::files::xxhash64);
            crate::heap::release(a);
            return h as i64;
        }
        RtOp::BytesIndexOf => {
            let at = with_bytes(a, |x| {
                with_bytes(b, |y| kavach_runtime_core::files::find_bytes(x, y))
            });
            release(b);
            crate::rt_data::optional(at.map(|i| i as i64), code)
        }
        RtOp::BytesToList => {
            let slots = with_bytes(a, |d| d.iter().map(|x| *x as u64).collect());
            alloc_slots(result, 0, slots)
        }
        RtOp::BytesRead => {
            let read = match shape(result) {
                Shape::Optional(item) => with_bytes(a, |d| read_number(d, b, c != 0, *item)),
                _ => None,
            };
            crate::rt_data::optional(read, code)
        }
        RtOp::BytesAsList => match moved_as_list(a, result) {
            Some(list) => list,
            None => with_bytes(a, |d| as_list(d, result)),
        },
        _ => {
            // BytesConcat: `a + b`, `a` grown in place when it can be, so
            // `data += piece` in a loop copies each piece once, not all
            // the bytes each time (spec 6.1).
            if a == b {
                let data = with_bytes(a, |x| [x, x].concat());
                release(b);
                release(a);
                return new_bytes(data, result);
            }
            let out = with_bytes(b, |y| grow(a, y, result));
            release(b);
            return out;
        }
    };
    release(a);
    out
}

/// The bytes `p` (owned) with `piece` after them: `p` grown in place
/// when nothing else holds it and its bytes are its own, a new `Bytes`
/// otherwise.
fn grow(p: i64, piece: &[u8], result: Type) -> i64 {
    if crate::heap::obj(p).rc == 1
        && crate::heap::obj(p).ty() == result
        && let Data::Bytes(x) = &mut *crate::heap::data(p).borrow_mut()
    {
        x.extend_from_slice(piece);
        return p;
    }
    let data = with_bytes(p, |x| [x, piece].concat());
    release(p);
    new_bytes(data, result)
}

/// `b.write<T>(at, n)` (spec 2.13): the bytes `piece` (owned) written
/// over those of `p` (owned) from `at` on. In place when nothing else
/// holds `p` and its bytes are its own; a changed copy otherwise (a mapped
/// file is read-only). A panic when they don't all fit.
fn write_over(p: i64, at: i64, piece: i64, result: Type, line: i32) -> i64 {
    let part = with_bytes(piece, <[u8]>::to_vec);
    release(piece);
    let n = with_bytes(p, <[u8]>::len);
    let fits = |a: &usize| a.checked_add(part.len()).is_some_and(|end| end <= n);
    let Some(start) = usize::try_from(at).ok().filter(fits) else {
        release(p);
        let message = kavach_runtime_core::bytes_write_panic(i128::from(at), part.len(), n);
        panic_with(&message, line)
    };
    let span = start..start + part.len();
    if crate::heap::obj(p).rc == 1
        && crate::heap::obj(p).ty() == result
        && let Data::Bytes(x) = &mut *crate::heap::data(p).borrow_mut()
    {
        x[span].copy_from_slice(&part);
        return p;
    }
    let mut out = with_bytes(p, <[u8]>::to_vec);
    out[span].copy_from_slice(&part);
    release(p);
    new_bytes(out, result)
}

/// `b.as_list<T>()` when nothing else holds `b` and it keeps its bytes in
/// words (a big piece of a file): the list takes the buffer, with nothing
/// copied. Packed items are in the order their bytes are (decision 0045).
/// `None` for any other case, also when the length is no whole number of
/// items, which `as_list` answers.
fn moved_as_list(p: i64, result: Type) -> Option<i64> {
    let Shape::Optional(list) = shape(result) else {
        return None;
    };
    let Shape::List(item) = shape(*list) else {
        return None;
    };
    let packed = kavach_kir::packed_size(*item);
    let size = if packed == 0 { 8 } else { packed };
    if crate::heap::obj(p).rc != 1 {
        return None;
    }
    let mut data = crate::heap::data(p).borrow_mut();
    let Data::Words(w) = &mut *data else {
        return None;
    };
    if !w.1.is_multiple_of(size) {
        return None;
    }
    let (words, len) = (std::mem::take(&mut w.0), w.1);
    w.1 = 0;
    Some(match packed {
        0 => crate::heap::alloc_words(*list, words),
        _ => crate::heap::new_list_raw(*list, 0, words, len / size),
    })
}

/// `b.as_list<T>()` (spec 2.13): `d` as the list inside optional type
/// `result`, or 0 (`none`) when it isn't a whole number of items. Lists of
/// small numbers are packed little-endian (decision 0045) and slots hold
/// the bits, so whole words copy straight across.
fn as_list(d: &[u8], result: Type) -> i64 {
    let Shape::Optional(list) = shape(result) else {
        return 0;
    };
    let Shape::List(item) = shape(*list) else {
        return 0;
    };
    let packed = kavach_kir::packed_size(*item);
    let size = if packed == 0 { 8 } else { packed };
    if !d.len().is_multiple_of(size) {
        return 0;
    }
    if d.is_empty() {
        return alloc_slots(*list, 0, Vec::new());
    }
    // Whole words first: a loop the compiler turns into one bulk copy.
    let (whole, rest) = d.as_chunks::<8>();
    let mut words = Vec::with_capacity(d.len().div_ceil(8));
    words.extend(whole.iter().map(|c| u64::from_le_bytes(*c)));
    if !rest.is_empty() {
        let mut word = [0; 8];
        word[..rest.len()].copy_from_slice(rest);
        words.push(u64::from_le_bytes(word));
    }
    if packed == 0 {
        return alloc_slots(*list, 0, words);
    }
    crate::heap::new_list_raw(*list, 0, words, d.len() / size)
}

/// CRC32C by the processor where it can be (SSE 4.2), the shared
/// software tables otherwise.
fn crc32c_fast(data: &[u8]) -> u32 {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("sse4.2") {
        // SAFETY: the check above proves the processor has these
        // instructions.
        return unsafe { crc32c_sse(data) };
    }
    kavach_runtime_core::files::crc32c(data)
}

/// CRC32C with the processor's own instruction.
///
/// # Safety
/// The processor has SSE 4.2: the caller checked it
/// (`is_x86_feature_detected!("sse4.2")`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
#[allow(unsafe_code)]
unsafe fn crc32c_sse(data: &[u8]) -> u32 {
    use std::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};
    let mut crc = !0u32 as u64;
    let (chunks, rest) = data.as_chunks::<8>();
    for c in chunks {
        crc = _mm_crc32_u64(crc, u64::from_le_bytes(*c));
    }
    let mut crc = crc as u32;
    for &b in rest {
        crc = _mm_crc32_u8(crc, b);
    }
    !crc
}

/// `b.read<T>(at, big_endian)` (spec 2.13): the slot of the number of
/// type `item` whose bytes start at `at`, or `None` when they don't all
/// fit. Signed numbers are sign-extended, as their slots hold them.
fn read_number(d: &[u8], at: i64, big_endian: bool, item: Type) -> Option<i64> {
    let size = match kavach_kir::packed_size(item) {
        0 => 8,
        n => n,
    };
    let at = usize::try_from(at).ok()?;
    let c = d.get(at..at.checked_add(size)?)?;
    let mut w = [0; 8];
    w[..size].copy_from_slice(c);
    if big_endian {
        w[..size].reverse();
    }
    let bits = u64::from_le_bytes(w);
    Some(match item {
        Type::I8 => i64::from(bits as u8 as i8),
        Type::I16 => i64::from(bits as u16 as i16),
        Type::I32 => i64::from(bits as u32 as i32),
        _ => bits as i64,
    })
}

/// Where `b`'s bytes are and how many: read straight, with no borrow
/// taken, so the two functions below change no memory, and generated
/// code may read them once before a loop that neither frees nor changes
/// a `Bytes` (`compiler/backend/llvm/src/module.rs`).
/// For 0, no object, they give 0. They were once `speculatable`, and
/// LLVM copied a call onto the branch where a null check before it
/// failed, then lifted that call, now of 0, out of the loop; they are
/// no longer, but still take 0.
fn bytes_view(p: i64) -> (i64, i64) {
    if p == 0 {
        return (0, 0);
    }
    // SAFETY: generated code reads a `Bytes` it holds; nothing changes a
    // `Bytes` while it is held (a change copies it, spec 2.13), and the
    // runtime keeps no borrow of its data across a call into it.
    #[allow(unsafe_code)]
    let data = unsafe { &*crate::heap::data(p).as_ptr() };
    match data {
        Data::Bytes(b) => (b.as_ptr() as i64, b.len() as i64),
        Data::Words(w) => (w.0.as_ptr() as i64, w.1 as i64),
        Data::Mapped(m) => (m.bytes().as_ptr() as i64, m.bytes().len() as i64),
        _ => (0, 0),
    }
}

/// The address of `b`'s first byte, for `b[i]` in generated code.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_bytes_data(p: i64) -> i64 {
    bytes_view(p).0
}

/// How many bytes `b` holds, for `b[i]` in generated code.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_bytes_count(p: i64) -> i64 {
    bytes_view(p).1
}

/// `b[i]` out of range, as `BytesAt` says it (spec 2.13).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_bytes_bad_index(i: i64, len: i64, line: i32) {
    let n = usize::try_from(len).unwrap_or(0);
    panic_with(
        &kavach_runtime_core::bytes_index_panic(i128::from(i), n),
        line,
    )
}

/// The bytes of a `[UInt8]`, straight off the list's own buffer: packed
/// lists (decision 0030) already hold one byte per byte.
/// The numbers of list `a`, each `size` bytes, little-endian unless
/// `big`: a packed list's words copied as they are, as its order is the
/// byte order.
fn numbers_as_bytes(a: i64, big: bool, size: usize) -> Vec<u8> {
    let n = crate::heap::list_len_items_pub(a);
    let words = crate::heap::slots(a);
    let mut data = if crate::flat::packed(crate::heap::obj(a).ty()) {
        words_as_bytes(words)[..n * size].to_vec()
    } else {
        let mut data = Vec::with_capacity(n * size);
        for w in &words[..n] {
            data.extend_from_slice(&w.to_le_bytes()[..size]);
        }
        data
    };
    if big && size > 1 {
        for item in data.chunks_exact_mut(size) {
            item.reverse();
        }
    }
    data
}

pub fn list_bytes(a: i64) -> Vec<u8> {
    if crate::flat::packed(crate::heap::obj(a).ty()) {
        // Whole words at a time: the packed order is the byte order
        // (little-endian), so this is a straight copy.
        let words = crate::heap::slots(a);
        let n = crate::heap::list_len_items_pub(a);
        let mut data = Vec::with_capacity(n.next_multiple_of(8));
        for w in &words[..n.div_ceil(8)] {
            data.extend_from_slice(&w.to_le_bytes());
        }
        data.truncate(n);
        data
    } else {
        crate::heap::slots(a).iter().map(|s| *s as u8).collect()
    }
}
