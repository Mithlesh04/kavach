// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More methods of text and lists (spec 14.2). Results must match the
//! interpreter (`compiler/interp/src/std_lib.rs`).

use crate::equality::compare;
use crate::heap::{
    alloc_slots, items_of, new_str, new_text, obj, release, retain, shape, str_of, with_str,
};
use crate::rt::type_of;
use crate::rt_data::{optional, optional_item};
use kavach_kir::{RtOp, Shape, Type};
use std::cmp::Ordering;

/// The order of two slots of type `ty`: numbers, text, characters.
#[inline]
pub fn order(a: i64, b: i64, ty: Type) -> Ordering {
    match ty {
        // `NaN` sorts after every number, so a list holding one still sorts
        // (spec 14.2).
        Type::F64 | Type::F32 => {
            let wide = |s: i64| match ty {
                Type::F32 => f64::from(crate::display::f32_of(s)),
                _ => f64::from_bits(s as u64),
            };
            let (x, y) = (wide(a), wide(b));
            match (x.is_nan(), y.is_nan()) {
                (false, false) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                (nan_x, nan_y) => nan_x.cmp(&nan_y),
            }
        }
        Type::Ref(_) => compare(a, b),
        t if t.is_signed() => a.cmp(&b),
        _ => (a as u64).cmp(&(b as u64)),
    }
}

/// The first of the smallest (`min`) or largest of `slots`.
#[inline(always)]
fn best(slots: &[u64], item: Type, min: bool) -> Option<u64> {
    let way = if min {
        Ordering::Less
    } else {
        Ordering::Greater
    };
    (slots.iter().copied()).reduce(|best, s| {
        if order(s as i64, best as i64, item) == way {
            s
        } else {
            best
        }
    })
}

pub(crate) fn item_type(list: i64) -> Type {
    match shape(obj(list).ty()) {
        Shape::List(t) => *t,
        _ => Type::I64,
    }
}

/// `list.sort()` (`list` owned): sorted in place when nothing else holds
/// the list, otherwise in a copy. Equal integers can't be told apart, so
/// integer lists use a radix sort (`radix.rs`); other items keep their
/// order when equal (`0.0` and `-0.0`, text that compares equal).
fn sort(list: i64, item: Type) -> i64 {
    let q = crate::heap::unique(list);
    crate::heap::with_slots(q, |v| match item {
        t if t.is_signed() => crate::radix::sort(v, true),
        t if t.is_int() || t == Type::Bool || t == Type::Char => crate::radix::sort(v, false),
        _ => v.sort_by(|x, y| order(*x as i64, *y as i64, item)),
    });
    q
}

/// A new list of type `code` holding these slots, each retained.
pub fn list_of(slots: &[u64], item: Type, code: i64) -> i64 {
    if item.is_ref() {
        slots.iter().for_each(|s| retain(*s as i64));
    }
    alloc_slots(type_of(code), 0, slots.to_vec())
}

/// The text type that a list of text (`code`) holds.
pub(crate) fn text_item(code: i64) -> Type {
    match shape(type_of(code)) {
        Shape::List(t) | Shape::Optional(t) => *t,
        _ => type_of(code),
    }
}

/// `text.split(sep)`, which panics on an empty `sep` (spec 14.2).
pub fn split_checked(a: i64, b: i64, code: i64, line: i32) -> i64 {
    split_with(a, b, code, line, |_, part, item| new_text(part, item))
}

/// `text.split(sep)` (both owned): `split_by`, with the separator read
/// where it is.
pub(crate) fn split_with(
    a: i64,
    b: i64,
    code: i64,
    line: i32,
    long: impl Fn(&str, &str, Type) -> i64,
) -> i64 {
    let _sep = crate::rc::Owned(b, crate::heap::obj(b).ty());
    with_str(b, |sep| split_by(a, sep, code, line, long))
}

/// `text.split(sep)` with `sep` written in the program, as generated code
/// calls it (`a` owned): no object is made for the separator.
///
/// # Safety
/// `sep` points to `len` bytes of UTF-8 that live as long as the program.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_str_split_text(
    a: i64,
    sep: *const u8,
    len: usize,
    code: i64,
    line: i32,
) -> i64 {
    // SAFETY: the caller's promise above.
    let sep = unsafe { crate::rt::text(sep, len) };
    split_by(a, sep, code, line, |_, part, item| new_text(part, item))
}

/// `text.split(sep)` (`a` owned): the text is read in place, and a
/// one-byte separator is found with a byte search. Short parts go
/// straight into the list's items (`text_items.rs`), with no objects;
/// each long one is the object `long` makes of the text and the part.
fn split_by(
    a: i64,
    sep: &str,
    code: i64,
    line: i32,
    long: impl Fn(&str, &str, Type) -> i64,
) -> i64 {
    if sep.is_empty() {
        release(a);
        crate::rt::panic_with(
            "`split(\"\")` has no separator to split at: use `chars()` for the characters (spec 14.2)",
            line,
        );
    }
    let item = text_item(code);
    let words: Vec<u64> = with_str(a, |s| {
        let mut long = |part: &str| long(s, part, item);
        match sep.as_bytes() {
            // An ASCII byte never appears inside another character, so
            // it is counted first and the list is made the right size.
            &[byte] if byte.is_ascii() => {
                let n = s.bytes().filter(|b| *b == byte).count() + 1;
                crate::text_items::split_at_byte_with(s, byte, n, &mut long)
            }
            _ => text_words_with(s.split(sep), 0, long),
        }
    });
    release(a);
    crate::heap::alloc_words(type_of(code), words)
}

/// The words of a list of text holding `parts` (about `n` of them).
pub(crate) fn text_words<'s>(
    parts: impl Iterator<Item = &'s str>,
    n: usize,
    item: Type,
) -> Vec<u64> {
    text_words_with(parts, n, |part| new_text(part, item))
}

/// `text_words`, with each long part the object `long` makes of it.
pub(crate) fn text_words_with<'s>(
    parts: impl Iterator<Item = &'s str>,
    n: usize,
    mut long: impl FnMut(&str) -> i64,
) -> Vec<u64> {
    let mut words = Vec::with_capacity(n * crate::text_items::WIDTH);
    for part in parts {
        words.extend_from_slice(&crate::text_items::encode_with(part, &mut long));
    }
    words
}

/// `s.slice(b, c)` (`s` owned): characters `b..c`, clamped, read in
/// place, by bytes when the text is ASCII (Sakshi's S8: `slice(0, 1)` of
/// short text cost a copy of the whole text and a walk of its characters).
fn slice(a: i64, b: i64, c: i64, code: i64) -> i64 {
    let (start, end) = (b.max(0) as usize, c.max(0) as usize);
    let part = with_str(a, |s| {
        if s.is_ascii() {
            let (from, to) = (start.min(s.len()), end.min(s.len()));
            s.get(from..to.max(from)).unwrap_or("").to_string()
        } else {
            s.chars()
                .skip(start)
                .take(end.saturating_sub(start))
                .collect()
        }
    });
    release(a);
    new_str(part, type_of(code))
}

/// Text methods. `a` is the text (owned), `b` and `c` the arguments.
pub fn text_op(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> i64 {
    if op == RtOp::StrSlice {
        return slice(a, b, c, code);
    }
    let s = str_of(a);
    release(a);
    let take = |p: i64| {
        let t = str_of(p);
        release(p);
        t
    };
    match op {
        RtOp::StrReplace => {
            let (old, new) = (take(b), take(c));
            new_str(s.replace(&old, &new), type_of(code))
        }
        RtOp::StrLines => {
            let words = text_words(s.lines(), 0, text_item(code));
            crate::heap::alloc_words(type_of(code), words)
        }
        RtOp::StrChars => {
            let slots: Vec<u64> = s.chars().map(|ch| ch as u64).collect();
            alloc_slots(type_of(code), 0, slots)
        }
        RtOp::StrIndexOf => {
            let part = take(b);
            let at = s.find(&part).map(|byte| s[..byte].chars().count() as i64);
            optional(at, code)
        }
        // `StrSlice` went to `slice` above (`StrSplit` to `split_checked`);
        // no other op comes here.
        _ => unreachable!("text_op is only given the ops above"),
    }
}

/// List methods. `a` is the list (owned), `b` an argument.
pub fn list_op(op: RtOp, a: i64, b: i64, code: i64) -> i64 {
    let item = item_type(a);
    if op == RtOp::ListSort {
        // A sorted copy: a new list, which has no limit (spec 2.2).
        let sorted = sort(a, item);
        crate::heap::obj_mut(sorted).limit = 0;
        return sorted;
    }
    if op == RtOp::ListJoin && crate::flat::is_text(obj(a).ty()) {
        // Read in place, without making an object per item.
        let sep = str_of(b);
        release(b);
        let joined = crate::text_items::join(crate::heap::slots(a), &sep);
        release(a);
        return crate::heap::alloc(type_of(code), crate::heap::Data::Str(joined));
    }
    // A list whose slots are its items is read where it is.
    let held;
    let slots: &[u64] = if crate::shapes::slots_are_items(obj(a).ty()) {
        crate::heap::slots(a)
    } else {
        held = items_of(a);
        &held
    };
    let result = match op {
        RtOp::ListJoin => {
            let sep = str_of(b);
            release(b);
            // Each item is written straight into the result.
            let mut out = crate::text::Text::with_capacity(slots.len() * (sep.len() + 8));
            for (i, s) in slots.iter().enumerate() {
                if i > 0 {
                    out.push_str(&sep);
                }
                crate::display::append_display(&mut out, *s as i64, item);
            }
            crate::heap::alloc(type_of(code), crate::heap::Data::Str(out))
        }
        RtOp::ListSortBy => {
            // `b` holds the keys, in the same order as the items.
            let keys = items_of(b);
            let key_ty = item_type(b);
            let mut index: Vec<usize> = (0..slots.len()).collect();
            index.sort_by(|x, y| order(keys[*x] as i64, keys[*y] as i64, key_ty));
            release(b);
            let sorted: Vec<u64> = index.iter().map(|i| slots[*i]).collect();
            list_of(&sorted, item, code)
        }
        RtOp::ListMinBy | RtOp::ListMaxBy => {
            // `b` holds the keys: the first item of the smallest or
            // largest key, in the order `sort_by` uses.
            let keys = items_of(b);
            let key_ty = item_type(b);
            let pick = (0..slots.len().min(keys.len())).reduce(|best, i| {
                let o = order(keys[i] as i64, keys[best] as i64, key_ty);
                let better = if op == RtOp::ListMinBy {
                    o.is_lt()
                } else {
                    o.is_gt()
                };
                if better { i } else { best }
            });
            release(b);
            let pick = pick.map(|i| {
                if item.is_ref() {
                    retain(slots[i] as i64);
                }
                slots[i] as i64
            });
            optional_item(pick, item, code)
        }
        RtOp::ListSkip => {
            let n = (b.max(0) as usize).min(slots.len());
            list_of(&slots[n..], item, code)
        }
        RtOp::ListIndexOf => {
            let at = slots
                .iter()
                .position(|s| crate::equality::equal(*s as i64, b, item));
            crate::heap::release_slot(b, item);
            optional(at.map(|i| i as i64), code)
        }
        _ => {
            // ListMin and ListMax. A number's type is settled before the
            // loop, so each round is one compare.
            let min = op == RtOp::ListMin;
            let pick = match item {
                Type::F64 => best(slots, Type::F64, min),
                Type::F32 => best(slots, Type::F32, min),
                Type::I64 => best(slots, Type::I64, min),
                _ => best(slots, item, min),
            };
            let pick = pick.map(|s| {
                if item.is_ref() {
                    retain(s as i64);
                }
                s as i64
            });
            optional_item(pick, item, code)
        }
    };
    release(a);
    result
}
