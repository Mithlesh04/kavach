// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Run-time functions for heap values. Every function that takes an
//! object pointer consumes the caller's reference unless its name ends in
//! `_raw` (borrowed). Results are owned by the caller.

use crate::display::boxed;
use crate::equality::equal;
use crate::heap::{
    Data, alloc, innermost, items_of, len_of, new_str, new_text, obj, release, release_slot,
    retain, shape, slot_at, unique, with_str,
};
use crate::rt::{panic_with, type_of};
use kavach_kir::{RtOp, Shape, Type};

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_retain(p: i64) {
    retain(p);
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_release(p: i64) {
    release(p);
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_eq(a: i64, b: i64, code: i64) -> i8 {
    let ty = type_of(code);
    let same = equal(a, b, ty);
    release_slot(a, ty);
    release_slot(b, ty);
    same as i8
}

pub(crate) use crate::rt_strings::format_into;
pub use crate::rt_strings::{
    kv_cmp, kv_concat, kv_format, kv_format_text, kv_print_value, kv_str_len, kv_str_new,
};

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_record(code: i64, variant: i64, n: i64) -> i64 {
    crate::heap::alloc_zeroed(type_of(code), variant as u32, n as usize)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_list(code: i64, n: i64) -> i64 {
    crate::heap::alloc_zeroed(type_of(code), 0, n as usize)
}

/// Fills slot `i` of a new object (the slot's reference moves in). In a
/// flat list, item `i` takes the fields (or text) of the object `slot`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_init(p: i64, i: i64, slot: i64) {
    if let size @ 1.. = crate::flat::item_size(obj(p).ty()) {
        return crate::flat::set_item(crate::heap::slots_mut(p), i as usize, size, slot as u64);
    }
    match crate::flat::width(obj(p).ty()) {
        0 => crate::heap::slots_mut(p)[i as usize] = slot as u64,
        w => {
            let at = i as usize * w;
            crate::flat::store(&mut crate::heap::slots_mut(p)[at..at + w], slot);
        }
    }
}

/// Field or element `i`, as an owned value. An error wrapped by `context`
/// is read through the wrapper.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_get(p: i64, i: i64) -> i64 {
    let slot = crate::shapes::item_owned(innermost(p), i as usize);
    release(p);
    slot
}

/// The variant number of union value `p` (borrowed), looking inside
/// `context` wrappers: what generated code calls when `p` is not a fixed
/// object.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_variant_of(p: i64) -> i64 {
    crate::heap::tag_of(innermost(p)) as i64
}

/// Field `i` of union value `p` (borrowed) as an owned slot, like
/// `kv_variant_of`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_field_of(p: i64, i: i64) -> i64 {
    crate::shapes::item_owned(innermost(p), i as usize)
}

/// A copy of `p` with slot `i` replaced (copy-on-write).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_set(p: i64, i: i64, slot: i64) -> i64 {
    let q = unique(p);
    let ty = slot_at(q, i as usize).1;
    let old = std::mem::replace(&mut crate::heap::slots_mut(q)[i as usize], slot as u64);
    release_slot(old as i64, ty);
    q
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_has_variant(p: i64, i: i64) -> i8 {
    let yes = crate::heap::tag_of(innermost(p)) as i64 == i;
    release(p);
    yes as i8
}

/// `list[i]` or element `i` of a tuple; out of range is a panic (spec 5.6).
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_index(p: i64, i: i64, line: i32) -> i64 {
    let n = len_of(p) as i64;
    if i < 0 || i >= n {
        kv_bad_index(i, n, line)
    }
    kv_get(p, i)
}

/// Index `i` is out of range of a list with `n` items: a panic. Generated
/// code calls it on its rare path, holding no reference for it to drop.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_bad_index(i: i64, n: i64, line: i32) -> ! {
    panic_with(
        &kavach_runtime_core::list_index_panic(i128::from(i), n as usize),
        line,
    )
}

/// Wraps a scalar as a present optional of type `code`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_some(slot: i64, code: i64) -> i64 {
    alloc(type_of(code), Data::Boxed(slot as u64))
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_is_some(p: i64) -> i8 {
    release(p);
    (p != 0) as i8
}

/// The value inside an optional of type `code`; `none` is a panic.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_unwrap(p: i64, code: i64, line: i32) -> i64 {
    if p == 0 {
        panic_with("`.unwrap()` on `none`", line)
    }
    match shape(type_of(code)) {
        Shape::Optional(inner) if !inner.is_ref() => {
            let v = boxed(p);
            release(p);
            v
        }
        _ => p,
    }
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_len_raw(p: i64) -> i64 {
    len_of(p) as i64
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_item_raw(p: i64, i: i64) -> i64 {
    crate::shapes::item_owned(p, i as usize)
}

/// An optional of type `code` holding `slot` (already owned), or `none`.
pub fn optional(slot: Option<i64>, code: i64) -> i64 {
    match (slot, shape(type_of(code))) {
        (None, _) => 0,
        (Some(s), Shape::Optional(inner)) if !inner.is_ref() => kv_some(s, code),
        (Some(s), _) => s,
    }
}

/// Built-in methods of text, lists, maps, `Shared` and integers (spec
/// 2.2), on up to three operands. `code` is the result type.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_rt(op: i64, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    let op = RtOp::ALL[op as usize];
    let result = type_of(code);
    let flag = |x: bool| x as i64;
    // Reads the text in `p` without copying it, then releases `p`.
    fn read<R>(p: i64, f: impl FnOnce(&str) -> R) -> R {
        let r = with_str(p, f);
        release(p);
        r
    }
    match op {
        RtOp::IntPow if result.is_ref() => crate::rt_bigint::pow(a, b, code, line),
        RtOp::FloatNear => {
            let (x, y) = (f64::from_bits(a as u64), f64::from_bits(b as u64));
            match c {
                0 => i64::from(kavach_runtime_core::float_near(x, y)),
                _ => i64::from(kavach_runtime_core::float32_near(x as f32, y as f32)),
            }
        }
        RtOp::IntPow => crate::rt::int_pow(a, b, result, line),
        op if crate::rt_math::takes(op) => crate::rt_math::float_op(op, a, b),
        RtOp::MathFma | RtOp::FloatRoundTo | RtOp::IntBitCount => {
            crate::rt_math::more(op, a, b, c, line)
        }
        RtOp::DisplayRegister => crate::rt_display::register(a, b),
        // `inout` values handed back past a call (`passes/src/inout_stash.rs`).
        RtOp::InoutStash => {
            INOUT.with(|s| s[a as usize % INOUT_SLOTS].set(b));
            0
        }
        RtOp::InoutTake => INOUT.with(|s| s[a as usize % INOUT_SLOTS].replace(0)),
        // The program's call into the standard library (spec 5.6).
        RtOp::CallLineSwap => i64::from(crate::rt::call_line(a as i32)),
        RtOp::CallLineSet => {
            crate::rt::call_line(a as i32);
            0
        }
        RtOp::PanicText => {
            // Let go of before the panic, which may unwind (decision 0160).
            let message = with_str(a, str::to_string);
            release(a);
            panic_with(&message, line)
        }
        RtOp::StrLen => read(a, |s| s.chars().count()) as i64,
        RtOp::StrIsEmpty => flag(read(a, str::is_empty)),
        RtOp::StrUpper => new_str(read(a, str::to_uppercase), result),
        RtOp::StrLower => new_str(read(a, str::to_lowercase), result),
        // Text with nothing to trim is given back as it is (Sakshi's S8).
        RtOp::StrTrim if with_str(a, |s| s.trim().len() == s.len()) => a,
        // Copied once, from the text in place (S8): short text needs no
        // buffer of its own.
        RtOp::StrTrim => {
            let t = with_str(a, |s| new_text(s.trim(), result));
            release(a);
            t
        }
        RtOp::StrContains | RtOp::StrStartsWith | RtOp::StrEndsWith => {
            let yes = read(a, |s| {
                read(b, |t| match op {
                    RtOp::StrContains => {
                        kavach_runtime_core::files::find_bytes(s.as_bytes(), t.as_bytes()).is_some()
                    }
                    RtOp::StrStartsWith => s.starts_with(t),
                    _ => s.ends_with(t),
                })
            });
            flag(yes)
        }
        RtOp::StrRepeat => {
            let n = usize::try_from(b).unwrap_or(0);
            match read(a, |s| kavach_runtime_core::repeat(s, n)) {
                Ok(text) => new_str(text, result),
                Err(message) => panic_with(&message, line),
            }
        }
        // Only a hint; native code built with Cranelift calls here.
        RtOp::ListPrefetch => {
            release(a);
            0
        }
        RtOp::ListLen | RtOp::ListIsEmpty => {
            let n = len_of(a);
            release(a);
            if op == RtOp::ListLen {
                n as i64
            } else {
                flag(n == 0)
            }
        }
        RtOp::ListCapacity
        | RtOp::MapCapacity
        | RtOp::SetCapacity
        | RtOp::ListIsFull
        | RtOp::MapIsFull
        | RtOp::ListNoLimit
        | RtOp::RingCapacity => crate::capacity::capacity_op(op, a, b, code, line),
        RtOp::ListPush => crate::capacity::push(a, b, line),
        RtOp::ParCores => crate::rt_par::check_count(a, b != 0, line),
        RtOp::ListTruncate => {
            let q = unique(a);
            crate::lists::truncate_list(q, b.max(0) as usize);
            q
        }
        RtOp::ListGet | RtOp::ListFirst | RtOp::ListLast => {
            let n = len_of(a) as i64;
            let index = match op {
                RtOp::ListGet => b,
                RtOp::ListFirst => 0,
                _ => n - 1,
            };
            let item = (0..n).contains(&index).then(|| kv_item_raw(a, index));
            release(a);
            optional(item, code)
        }
        RtOp::WrappingAdd
        | RtOp::WrappingSub
        | RtOp::WrappingMul
        | RtOp::CheckedAdd
        | RtOp::CheckedSub
        | RtOp::CheckedMul
        | RtOp::CheckedDiv
        | RtOp::CheckedPow => crate::rt_numbers::int_method(op, a, b, code),
        RtOp::CheckedFits => i64::from(crate::rt_numbers::fits(a, b, c)),
        RtOp::ListSet => crate::rt_maps::list_set(a, b, c, line),
        RtOp::ListSwap => crate::lists::swap_checked(a, b, c, line),
        // Slices and a text's characters (spec 2.19).
        RtOp::ListSlicePart | RtOp::ListSetPart => {
            crate::rt_slices::list_part(op, a, b, c, code, line)
        }
        // `s[a:b]` with no step and no `#` (Sakshi's S8): no list of
        // words, and the part is copied once, from the text in place.
        RtOp::StrSliceRange => {
            let t = with_str(a, |s| {
                new_text(kavach_runtime_core::slices::text_range(s, b, c), result)
            });
            release(a);
            t
        }
        RtOp::StrSlicePart | RtOp::StrAt => crate::rt_slices::text_part(op, a, b, code, line),
        RtOp::BytesSlicePart => crate::rt_slices::bytes_part(a, b, code, line),
        RtOp::StrSplit => crate::rt_text::split_checked(a, b, code, line),
        RtOp::StrReplace | RtOp::StrLines | RtOp::StrChars | RtOp::StrIndexOf | RtOp::StrSlice => {
            crate::rt_text::text_op(op, a, b, c, code)
        }
        RtOp::ListJoin
        | RtOp::ListSort
        | RtOp::ListSortBy
        | RtOp::ListSkip
        | RtOp::ListIndexOf
        | RtOp::ListMin
        | RtOp::ListMax
        | RtOp::ListMinBy
        | RtOp::ListMaxBy => crate::rt_text::list_op(op, a, b, code),
        RtOp::BytesNew
        | RtOp::StrBytes
        | RtOp::BytesAt
        | RtOp::BytesLen
        | RtOp::BytesGet
        | RtOp::BytesText
        | RtOp::BytesTextRange
        | RtOp::BytesToList
        | RtOp::BytesAsList
        | RtOp::BytesCrc32c
        | RtOp::BytesXxhash64
        | RtOp::BytesIndexOf
        | RtOp::BytesRead
        | RtOp::BytesOfNumber
        | RtOp::BytesOfList
        | RtOp::BytesConcat => crate::rt_bytes::bytes_op(op, a, b, c, code, line),
        RtOp::FsLines | RtOp::FsChunks | RtOp::ReaderNext | RtOp::ReaderTryNext => {
            crate::rt_files::reader_op(op, a, b, code, line)
        }
        RtOp::FsScopeEnter | RtOp::ScopeProgram | RtOp::FsScopeLeave => {
            crate::rt_scopes::scope_op(op, a, b)
        }
        RtOp::FsReadText
        | RtOp::FsReadBytes
        | RtOp::FsMap
        | RtOp::FsWriteBytes
        | RtOp::FsWriteDurable
        | RtOp::FsWriteText
        | RtOp::FsAppendText
        | RtOp::FsExists
        | RtOp::FsList
        | RtOp::FsRemove
        | RtOp::FsCreateDir
        | RtOp::TimeNowMs
        | RtOp::TimeMonotonicMs
        | RtOp::TimeMonotonicNs
        | RtOp::TimeSleepNs
        | RtOp::TimeSleepMs
        | RtOp::MathSqrt
        | RtOp::MathPow
        | RtOp::MathFloor
        | RtOp::MathCeil
        | RtOp::MathRound
        | RtOp::MathSin
        | RtOp::MathCos
        | RtOp::MathTan
        | RtOp::MathAsin
        | RtOp::MathAcos
        | RtOp::MathAtan
        | RtOp::MathAtan2
        | RtOp::MathExp
        | RtOp::MathLn
        | RtOp::MathLog10
        | RtOp::MathCbrt
        | RtOp::MathHypot
        | RtOp::MathRemainder
        | RtOp::MathErfc
        | RtOp::MathLgamma
        | RtOp::IoReadLine
        | RtOp::IoReadHidden
        | RtOp::IoIsTerminal
        | RtOp::IoColors
        | RtOp::IoWrite
        | RtOp::CliArgs
        | RtOp::EnvGet
        | RtOp::CliExit
        | RtOp::CliParse => crate::rt_std::std_op(op, a, b, code, line),
        RtOp::TimeWaitUntil => crate::rt_std::wait_until(a, line),
        // Holds on the program's stop (decision 0088).
        RtOp::CliStopHold => kavach_runtime_core::stop_holds::hold(a),
        RtOp::CliStopAsked => i64::from(kavach_runtime_core::stop_holds::asked()),
        RtOp::CliStopDone => {
            kavach_runtime_core::stop_holds::done(a);
            0
        }
        RtOp::MapGet
        | RtOp::MapGetOr
        | RtOp::MapInsert
        | RtOp::MapRemove
        | RtOp::MapContains
        | RtOp::MapPrefetch
        | RtOp::MapLen
        | RtOp::MapIsEmpty
        | RtOp::MapKeys
        | RtOp::MapValues
        | RtOp::MapEntries
        | RtOp::SharedNew
        | RtOp::SharedGet
        | RtOp::SharedSet
        | RtOp::SharedLock
        | RtOp::SharedUnlock => crate::rt_maps::map_or_shared(op, a, b, c, code, line),
        RtOp::ListContains => {
            let item_ty = match shape(obj(a).ty()) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            let found = items_of(a).iter().any(|s| equal(*s as i64, b, item_ty));
            release(a);
            release_slot(b, item_ty);
            flag(found)
        }
        RtOp::FloatBits | RtOp::FloatFromBits => a,
        RtOp::DecRound => {
            let rounded = crate::rt_big_decimal::round(a, b, c != 0, code, line);
            release(a);
            rounded
        }
        RtOp::ErrorAs => {
            let want = match shape(type_of(code)) {
                Shape::Optional(t) => *t,
                _ => Type::I64,
            };
            let found = crate::rt_errors::error_as(a, want);
            release(a);
            found
        }
        RtOp::PtrAlloc
        | RtOp::PtrFree
        | RtOp::PtrText
        | RtOp::PtrReadText
        | RtOp::PtrBytes
        | RtOp::PtrReadBytes
        | RtOp::PtrText16
        | RtOp::PtrReadText16 => crate::rt_ptr::ptr_op(op, a, b, code, line),
        // Ops of the other groups come through their own entries
        // (`RtOp::entry`).
        _ => panic_with(&format!("`{op:?}` goes through `{}`", op.entry()), line),
    }
}

/// Defines the entry of a feature group but the core (`RtOp::entry`). Each
/// entry is written in its group's own module, so it is compiled apart
/// from the core and only linked into a program that uses the group
/// (decision 0024).
macro_rules! entry {
    ($name:ident, |$op:ident, $a:ident, $b:ident, $c:ident, $code:ident, $line:ident| $body:expr) => {
        #[unsafe(no_mangle)]
        pub extern "C-unwind" fn $name(
            $op: i64,
            $a: i64,
            $b: i64,
            $c: i64,
            $code: i64,
            $line: i32,
        ) -> i64 {
            let $op = kavach_kir::RtOp::ALL[$op as usize];
            $body
        }
    };
}
pub(crate) use entry;

const INOUT_SLOTS: usize = 8;

thread_local! {
    /// The `inout` values a call leaves for its caller (S11).
    static INOUT: [std::cell::Cell<i64>; INOUT_SLOTS] = Default::default();
}
