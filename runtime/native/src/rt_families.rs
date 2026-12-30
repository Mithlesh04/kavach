// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The built-in methods of lists, maps, text and numbers (spec 2.2), one
//! entry per family (`RtOp::entry`). Each is apart from the core's
//! `kv_rt`, so a program whose `push` may grow its list links the list's
//! own ops only, not every op of the core (decision 0024).

use crate::equality::equal;
use crate::heap::{
    items_of, len_of, new_str, new_text, obj, release, release_slot, shape, unique, with_str,
};
use crate::rt::{panic_with, type_of};
use crate::rt_data::{kv_item_raw, optional_item};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::number_text;

/// Reads the text in `p` without copying it, then releases `p`.
fn read<R>(p: i64, f: impl FnOnce(&str) -> R) -> R {
    let r = with_str(p, f);
    release(p);
    r
}

/// An op that came to the wrong entry: a compiler and runtime that don't
/// agree, which the version check at the start already stops.
fn elsewhere(op: RtOp, line: i32) -> ! {
    panic_with(&format!("`{op:?}` goes through `{}`", op.entry()), line)
}

crate::rt_data::entry!(kv_rt_lists, |op, a, b, c, code, line| {
    match op {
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
                i64::from(n == 0)
            }
        }
        RtOp::ListCapacity | RtOp::ListIsFull | RtOp::ListNoLimit | RtOp::RingCapacity => {
            crate::capacity::capacity_op(op, a, b, code, line)
        }
        RtOp::ListPush => crate::capacity::push(a, b, line),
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
            let ty = crate::rt_text::item_type(a);
            release(a);
            optional_item(item, ty, code)
        }
        RtOp::ListSet => crate::rt_maps::list_set(a, b, c, line),
        RtOp::ListSwap => crate::lists::swap_checked(a, b, c, line),
        RtOp::ListInsert => crate::list_edits::insert_checked(a, b, c, line),
        RtOp::ListRemove => crate::list_edits::remove_checked(a, b, line),
        RtOp::ListItemsAt => crate::list_edits::items_at(a, b, line),
        RtOp::ListRemoveMany => crate::list_edits::remove_many(a, b, line),
        // Slices (spec 2.19).
        RtOp::ListSlicePart | RtOp::ListSetPart => {
            crate::rt_slices::list_part(op, a, b, c, code, line)
        }
        RtOp::ListContains => {
            let item_ty = match shape(obj(a).ty()) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            let found = items_of(a).iter().any(|s| equal(*s as i64, b, item_ty));
            release(a);
            release_slot(b, item_ty);
            i64::from(found)
        }
        _ => elsewhere(op, line),
    }
});

// Sorting, joining and searching a list: apart from the list's own ops,
// which a `push` that may grow its list links.
crate::rt_data::entry!(kv_rt_list_methods, |op, a, b, _c, code, _line| {
    crate::rt_text::list_op(op, a, b, code)
});

crate::rt_data::entry!(kv_rt_maps, |op, a, b, c, code, line| {
    match op {
        RtOp::MapCapacity | RtOp::SetCapacity | RtOp::MapIsFull => {
            crate::capacity::capacity_op(op, a, b, code, line)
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
        | RtOp::SharedField
        | RtOp::SharedSet
        | RtOp::SharedLock
        | RtOp::SharedUnlock => crate::rt_maps::map_or_shared(op, a, b, c, code, line),
        _ => elsewhere(op, line),
    }
});

crate::rt_data::entry!(kv_rt_text, |op, a, b, c, code, line| {
    let result = type_of(code);
    match op {
        RtOp::StrLen => read(a, |s| s.chars().count()) as i64,
        RtOp::StrIsEmpty => i64::from(read(a, str::is_empty)),
        // Text given to a `String<max: b>` (spec 2.1): passed on.
        RtOp::StrFit => match with_str(a, str::len) {
            len if len as i64 > b => {
                release(a);
                panic_with(&kavach_runtime_core::text_too_long(len, b), line)
            }
            _ => a,
        },
        RtOp::StrIsFull => i64::from(read(a, str::len) as i64 >= b),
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
            i64::from(yes)
        }
        RtOp::StrRepeat => {
            let n = usize::try_from(b).unwrap_or(0);
            match read(a, |s| kavach_runtime_core::repeat(s, n)) {
                Ok(text) => new_str(text, result),
                // A `MemoryError` (spec 5.10).
                Err(why) => {
                    let text = new_str(why, crate::heap::first_of(&Shape::Str));
                    crate::rt_errors::set_error(text);
                    0
                }
            }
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
        // A text's characters (spec 2.19).
        RtOp::StrSlicePart | RtOp::StrAt => crate::rt_slices::text_part(op, a, b, code, line),
        RtOp::StrSplit => crate::rt_text::split_checked(a, b, code, line),
        RtOp::StrReplace if with_str(b, str::is_empty) => {
            [a, b, c].into_iter().for_each(release);
            panic_with(kavach_runtime_core::text_methods::REPLACE_NOTHING, line)
        }
        RtOp::StrReplace | RtOp::StrLines | RtOp::StrChars | RtOp::StrIndexOf | RtOp::StrSlice => {
            crate::rt_text::text_op(op, a, b, c, code)
        }
        _ => elsewhere(op, line),
    }
});

crate::rt_data::entry!(kv_rt_numbers, |op, a, b, c, code, line| {
    let result = type_of(code);
    match op {
        RtOp::IntPow if result.is_ref() => crate::rt_bigint::pow(a, b, code, line),
        RtOp::IntPow => crate::rt::int_pow(a, b, result, line),
        RtOp::FloatNear => {
            let (x, y) = (f64::from_bits(a as u64), f64::from_bits(b as u64));
            match c {
                0 => i64::from(kavach_runtime_core::float_near(x, y)),
                _ => i64::from(kavach_runtime_core::float32_near(x as f32, y as f32)),
            }
        }
        op if crate::rt_math::takes(op) => crate::rt_math::float_op(op, a, b),
        RtOp::MathFma | RtOp::FloatRoundTo | RtOp::IntBitCount => {
            crate::rt_math::more(op, a, b, c, code, line)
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
        RtOp::FloatBits | RtOp::FloatFromBits => a,
        RtOp::DecRound => {
            let _d = crate::rc::Owned(a, crate::heap::obj(a).ty());
            crate::rt_big_decimal::round(a, b, c != 0, code, line)
        }
        // `x.text(places:, thousands:)` (spec 14.2).
        RtOp::DecPlaces => match read(a, |s| number_text::decimal_places(s, b)) {
            Ok(text) => new_str(text, result),
            Err(message) => panic_with(&message, line),
        },
        RtOp::FloatPlaces => match number_text::float_places(f64::from_bits(a as u64), b) {
            Ok(text) => new_str(text, result),
            Err(message) => panic_with(&message, line),
        },
        RtOp::DecThousands => {
            let text = read(a, |s| read(b, |mark| number_text::thousands(s, mark)));
            new_str(text, result)
        }
        _ => elsewhere(op, line),
    }
});
