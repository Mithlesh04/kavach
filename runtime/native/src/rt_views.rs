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
//! it copies the text first, once (spec 6.1). `TextBuilder.capacity(n)`
//! makes its room at once (`BuilderRoom`).

use crate::heap::{Data, alloc, data, new_str, new_text, obj, release, retain, with_str};
use crate::rt::{panic_with, type_of};
use crate::text::{INLINE, Text};
use kavach_kir::{RtOp, Type};
use kavach_runtime_core::slices::{self, Part, text_range};

/// The most room `TextBuilder.capacity(n)` makes, as in the interpreter.
const MOST_ROOM: i64 = 1 << 30;

crate::rt_data::entry!(kv_rt_views, |op, a, b, c, code, line| {
    // `replace`'s text is its fourth operand, where the type's code goes
    // (`BuilderReplace`): the type is the builder's own.
    if op == RtOp::BuilderReplace {
        let made = with_str(code, |part| splice(a, b, c, part, obj(a).ty()));
        release(code);
        return made;
    }
    let ty = type_of(code);
    match op {
        RtOp::ViewPart => read(a, |s| piece(a, s, text_range(s, b, c), ty)),
        RtOp::ViewSlicePart => slice(a, &crate::rt_slices::part_of(b), ty, line),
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
        RtOp::BuilderRoom => {
            let room = a.clamp(0, MOST_ROOM) as usize;
            alloc(ty, Data::Str(Text::with_capacity(room)))
        }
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

/// `v[part]` of the view in `p` (owned): a view of the same string, or,
/// with a step other than 1, a new string of those characters (spec 2.18).
fn slice(p: i64, part: &Part, ty: Type, line: i32) -> i64 {
    if part.step.unwrap_or(1) != 1 {
        let made = with_str(p, |s| slices::text(s, part));
        release(p);
        return new_str(made.unwrap_or_else(|m| panic_with(m, line)), ty);
    }
    read(p, |s| {
        // A step of 1 always has bounds.
        let (start, end, _) = part.bounds(s.chars().count()).unwrap_or_default();
        piece(p, s, text_range(s, start, end), ty)
    })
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

    use crate::heap::{new_obj, str_of};

    /// `String` and `[Int]` in `send`'s tests' shapes, and the first's code.
    const STR: Type = Type::Ref(0);
    const INTS: Type = Type::Ref(5);
    const STR_CODE: i64 = 100;

    fn call(op: RtOp, a: i64, b: i64, c: i64, code: i64) -> i64 {
        kv_rt_views(op.code(), a, b, c, code, 1)
    }

    fn is_view(p: i64) -> bool {
        matches!(&*data(p).borrow(), Data::View(..))
    }

    /// 50 characters in 51 bytes.
    const LONG: &str = "the quick brown fox jumps over the lazy dog, héllo";

    #[test]
    fn a_slice_counted_from_the_end_is_a_view_and_one_with_a_step_a_copy() {
        crate::send::tests::set_shapes();
        let from_end = |start: Option<i64>, end: Option<i64>| Part {
            start,
            start_from_end: start.is_some(),
            end,
            end_from_end: end.is_some(),
            step: None,
        };
        let step = |n| Part {
            step: Some(n),
            ..Part::default()
        };
        let cases = [
            (from_end(Some(3), None), false),
            (from_end(Some(40), None), true),
            (from_end(None, Some(2)), true),
            (from_end(Some(45), Some(1)), true),
            (from_end(Some(0), None), false),
            (step(1), false),
            (step(2), false),
            (step(-1), false),
        ];
        for (part, view) in cases {
            let words = part.words().map(|w| w as u64).to_vec();
            let words = new_obj(INTS, 0, words, Data::Slots);
            let v = call(RtOp::ViewSlicePart, new_text(LONG, STR), words, 0, STR_CODE);
            assert_eq!(str_of(v), slices::text(LONG, &part).unwrap(), "{part:?}");
            assert_eq!(is_view(v), view, "{part:?}");
            release(v);
        }
    }

    #[test]
    fn a_replace_changes_a_builder_held_once_in_place() {
        crate::send::tests::set_shapes();
        let chars: Vec<char> = LONG.chars().collect();
        let at = |i: i64| (i.max(0) as usize).min(chars.len());
        for (start, end, part) in [
            (0, 3, "A"),
            (4, 9, "very, very slow and über-careful"),
            (46, 47, "E"),
            (10, 10, "+"),
            (40, 99, ""),
            (-4, 2, "x"),
        ] {
            let want: String = (chars[..at(start)].iter().copied())
                .chain(part.chars())
                .chain(chars[at(end)..].iter().copied())
                .collect();
            let b = new_text(LONG, STR);
            let got = call(RtOp::BuilderReplace, b, start, end, new_text(part, STR));
            assert_eq!((got, str_of(got)), (b, want.clone()), "{start} {end}");
            release(got);
            // A builder something else holds is copied first.
            let b = new_text(LONG, STR);
            retain(b);
            let got = call(RtOp::BuilderReplace, b, start, end, new_text(part, STR));
            assert_ne!(got, b);
            assert_eq!((str_of(got), str_of(b)), (want, LONG.to_string()));
            release(got);
            release(b);
        }
    }

    #[test]
    fn a_builders_room_is_made_at_once() {
        crate::send::tests::set_shapes();
        for (n, room) in [(-5, 0), (10, 0), (1000, 1000)] {
            let b = call(RtOp::BuilderRoom, n, 0, 0, STR_CODE);
            match &*data(b).borrow() {
                Data::Str(Text::Long(s)) => assert!(s.is_empty() && s.capacity() >= room),
                Data::Str(t) => assert!(t.as_str().is_empty() && room == 0, "{n}"),
                _ => panic!("`TextBuilder.capacity({n})` is not text"),
            }
            release(b);
        }
    }
}
