// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text views and builders (spec 2.18), an entry of their own.
//!
//! A `StrView` is a text object like a `String`, so display, equality,
//! order, hashing, conversions and lists of text read it as they read any
//! text (`with_str`). A view longer than short text (`text::INLINE`
//! bytes) is a `Data::View`: its string's object, retained, and where
//! its bytes are in it, so nothing is copied and a read is one step. A shorter part is copied into its object
//! or list item, which costs no more than the range would. A view of a
//! view points at the string itself. Only `StrView` values hold views:
//! `to_string()` and `TextBuilder(view)` copy the text out (`ViewOwn`).
//!
//! A builder changes in place while only it holds its text; otherwise
//! it copies the text first, once (spec 6.1).

use crate::heap::{Data, alloc, data, new_text, obj, release, retain, with_str};
use crate::rt::{panic_with, type_of};
use crate::text::INLINE;
use kavach_kir::{RtOp, Type};
use kavach_runtime_core::slices::text_range;

crate::rt_data::entry!(kv_rt_views, |op, a, b, c, code, line| {
    let ty = type_of(code);
    match op {
        RtOp::ViewPart => read(a, |s| piece(a, s, text_range(s, b, c), ty)),
        RtOp::ViewTrim => read(a, |s| {
            let part = match b {
                0 => s.trim(),
                1 => s.trim_start(),
                _ => s.trim_end(),
            };
            piece(a, s, part, ty)
        }),
        RtOp::ViewSplit => {
            crate::rt_text::split_with(a, b, code, line, |s, part, item| piece(a, s, part, item))
        }
        RtOp::ViewLines => {
            let item = crate::rt_text::text_item(code);
            let words = with_str(a, |s| {
                crate::rt_text::text_words_with(s.lines(), 0, |part| piece(a, s, part, item))
            });
            release(a);
            crate::heap::alloc_words(ty, words)
        }
        RtOp::ViewOwn if matches!(&*data(a).borrow(), Data::View(..)) => {
            read(a, |s| new_text(s, ty))
        }
        RtOp::ViewOwn => a,
        RtOp::BuilderInsert => {
            let made = with_str(c, |part| splice(a, b, b, part, ty));
            release(c);
            made
        }
        RtOp::BuilderRemove => splice(a, b, c, "", ty),
        _ => panic_with(&format!("`{op:?}` goes through `{}`", op.entry()), line),
    }
});

/// `f` of the text in `p` (owned), which is then released.
fn read(p: i64, f: impl FnOnce(&str) -> i64) -> i64 {
    let made = with_str(p, f);
    release(p);
    made
}

/// `part` of the text `s` that object `p` (borrowed) holds, as a view of
/// type `ty`: `p` itself when it is all of `s`, a copy when it is short.
fn piece(p: i64, s: &str, part: &str, ty: Type) -> i64 {
    if part.len() <= INLINE {
        return new_text(part, ty);
    }
    if part.len() == s.len() {
        retain(p);
        return p;
    }
    let of = match &*data(p).borrow() {
        Data::View(of, ..) => *of as i64,
        _ => p,
    };
    retain(of);
    alloc(
        ty,
        Data::View(of as u64, part.as_ptr() as usize, part.len()),
    )
}

/// Builder `b` (owned) with `part` in place of characters `start..end`,
/// both clamped to its end (`start <= end` is checked before).
fn splice(b: i64, start: i64, end: i64, part: &str, ty: Type) -> i64 {
    let b = changeable(b, ty);
    if let Data::Str(t) = &mut *data(b).borrow_mut() {
        let s = t.as_str();
        let (from, to) = (byte_at(s, start), byte_at(s, end));
        t.splice(from, to.max(from), part);
    }
    b
}

/// Text `b` (owned) that only the caller holds and that is not a view:
/// `b` itself, or a copy of its text.
fn changeable(b: i64, ty: Type) -> i64 {
    if obj(b).rc == 1 && matches!(&*data(b).borrow(), Data::Str(_)) {
        return b;
    }
    read(b, |s| new_text(s, ty))
}

/// Where character `i` of `s` starts, in bytes: its end when `i` is past
/// it. ASCII text before `i` is not walked character by character.
fn byte_at(s: &str, i: i64) -> usize {
    let i = i.max(0) as usize;
    if s.as_bytes()[..i.min(s.len())].is_ascii() {
        return i.min(s.len());
    }
    s.char_indices().nth(i).map_or(s.len(), |(at, _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_places_are_bytes_after_wide_characters_and_clamp() {
        let cases = [
            ("hello", 2, 2),
            ("hello", 99, 5),
            ("hello", -3, 0),
            ("héllo", 2, 3),
            ("héllo", 99, 6),
            ("नमस्ते", 2, 6),
        ];
        for (s, i, want) in cases {
            assert_eq!(byte_at(s, i), want, "{s} {i}");
        }
    }
}
