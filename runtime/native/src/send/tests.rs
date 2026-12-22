// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A copy for a task on another core (`copy`) shares no object with what
//! it was made from, and holds the same value: records, unions, lists of
//! objects, lists of numbers, flat lists and short and long text.

use super::copy;
use crate::heap::{
    Data, alloc_fixed, has_data, new_obj, new_text, obj, release, slot_type, slots, slots_mut,
    str_of,
};
use kavach_kir::{FieldShape, Shape, Type, VariantShape};

pub(crate) const STR: Type = Type::Ref(0);
const WORD: Type = Type::Ref(1);
const WORDS: Type = Type::Ref(2);
const CMD: Type = Type::Ref(3);
const CMDS: Type = Type::Ref(4);
pub(crate) const INTS: Type = Type::Ref(5);
pub(crate) const PAIR: Type = Type::Ref(6);
pub(crate) const PAIRS: Type = Type::Ref(7);
/// `[UInt8]`, a packed list (`lists.rs`'s tests).
pub(crate) const BYTES: Type = Type::Ref(8);
pub(crate) const SHARED_CMD: Type = Type::Ref(9);
/// `std.json`'s `Json`, its arrays' lists and its objects' maps
/// (`rt_json_of.rs`'s tests).
pub(crate) const JSON: Type = Type::Ref(10);
pub(crate) const JSON_LIST: Type = Type::Ref(11);
pub(crate) const JSON_MAP: Type = Type::Ref(12);
/// `(Shared<Cmd>,)`, how `json.of` gets a `Shared` (`lock_tests.rs`).
pub(crate) const SHARED_IN_TUPLE: Type = Type::Ref(13);

fn field(name: &str, ty: Type) -> FieldShape {
    FieldShape {
        name: name.into(),
        ty,
        secret: false,
        json: Vec::new(),
    }
}

/// The types of S16's probe: `Word = Text(text: String) | Items(items:
/// [Word])`, `Cmd {name: String, words: [Word], line: Int}`, lists, and
/// `Shared<Cmd>`; `Json`; and `Shared<Cmd>` in a tuple of one.
/// The shape table is set once per process, so the crate's other tests
/// that need shapes use this one too.
pub(crate) fn set_shapes() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let variant = |name: &str, f: FieldShape| VariantShape {
            name: name.into(),
            fields: vec![f],
            value: None,
        };
        let record = |name: &str, fields| Shape::Record {
            name: name.into(),
            fields,
            drop: false,
            columns: false,
        };
        crate::shapes::set_shapes(&[
            Shape::Str,
            Shape::Union {
                name: "Word".into(),
                variants: vec![
                    variant("Text", field("text", STR)),
                    variant("Items", field("items", WORDS)),
                ],
            },
            Shape::List(WORD),
            record(
                "Cmd",
                vec![
                    field("name", STR),
                    field("words", WORDS),
                    field("line", Type::I64),
                ],
            ),
            Shape::List(CMD),
            Shape::List(Type::I64),
            record("Pair", vec![field("a", Type::I64), field("b", Type::I64)]),
            Shape::List(PAIR),
            Shape::List(Type::U8),
            Shape::Shared(CMD),
            Shape::Union {
                name: "Json".into(),
                variants: vec![
                    VariantShape {
                        name: "Null".into(),
                        fields: Vec::new(),
                        value: None,
                    },
                    variant("Boolean", field("value", Type::Bool)),
                    variant("Number", field("digits", STR)),
                    variant("Text", field("text", STR)),
                    variant("Array", field("items", JSON_LIST)),
                    variant("Object", field("fields", JSON_MAP)),
                ],
            },
            Shape::List(JSON),
            Shape::Map(STR, JSON),
            Shape::Tuple(vec![SHARED_CMD]),
        ]);
    });
}

fn text(s: &str) -> u64 {
    new_text(s, STR) as u64
}

fn fixed(ty: Type, tag: u32, words: &[u64]) -> u64 {
    let p = alloc_fixed(ty, tag, words.len());
    slots_mut(p).copy_from_slice(words);
    p as u64
}

fn list(ty: Type, items: Vec<u64>) -> u64 {
    new_obj(ty, 0, items, Data::Slots) as u64
}

fn cmd(i: u64, last: &str) -> u64 {
    let inner = list(WORDS, vec![fixed(WORD, 0, &[text(last)])]);
    let words = list(
        WORDS,
        vec![fixed(WORD, 0, &[text("0.1")]), fixed(WORD, 1, &[inner])],
    );
    fixed(CMD, 0, &[text("set_load"), words, i])
}

/// Checks that `b` is a copy of `a`, of type `ty`, with no object of its
/// own shared, and gathers the objects of both.
fn same(a: u64, b: u64, ty: Type, objects: &mut (Vec<u64>, Vec<u64>)) {
    if !ty.is_ref() || a == 0 {
        assert_eq!(a, b);
        return;
    }
    let (pa, pb) = (a as i64, b as i64);
    assert_ne!(a, b, "a copy is an object of its own");
    assert_eq!(obj(pb).rc, 1, "the caller owns the copy");
    assert_eq!(obj(pa).ty(), obj(pb).ty());
    assert_eq!(obj(pa).tag, obj(pb).tag);
    objects.0.push(a);
    objects.1.push(b);
    if has_data(pa) {
        assert_eq!(str_of(pa), str_of(pb));
        return;
    }
    assert_eq!(slots(pa).len(), slots(pb).len());
    for (i, (x, y)) in slots(pa).iter().zip(slots(pb)).enumerate() {
        same(*x, *y, slot_type(pa, i), objects);
    }
}

#[test]
fn a_copy_shares_no_object_and_keeps_every_value() {
    set_shapes();
    let long = "a text longer than thirty bytes, kept outside the object";
    let values = [
        (
            list(
                CMDS,
                (0..50)
                    .map(|i| cmd(i, if i % 2 == 0 { long } else { "p" }))
                    .collect(),
            ),
            CMDS,
        ),
        (cmd(7, long), CMD),
        (fixed(WORD, 0, &[text(long)]), WORD),
        (list(INTS, (0..1000).collect()), INTS),
        (list(PAIRS, vec![1, 2, 3, 4, 5, 6]), PAIRS),
    ];
    for (value, ty) in values {
        let copied = copy(value, ty);
        let mut objects = (Vec::new(), Vec::new());
        same(value, copied, ty, &mut objects);
        let mut all: Vec<u64> = objects.0.iter().chain(&objects.1).copied().collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), objects.0.len() * 2, "no object is in both");
        release(value as i64);
        release(copied as i64);
    }
}

/// With tasks on several cores, `Shared(v)` holds a copy: other cores
/// reach the cell's value under its lock while the task that made it may
/// still hold `v` in a variable, outside the lock.
#[test]
fn a_shared_made_on_many_cores_holds_a_copy_of_its_value() {
    set_shapes();
    let value = cmd(
        1,
        "a text longer than thirty bytes, kept outside the object",
    );
    // The maker keeps its own hold, as a variable would.
    crate::heap::retain(value as i64);
    let shared = super::shared::new_shared_on(true, value, SHARED_CMD, 0);
    let held = super::with_shared_value(shared, |v| v).expect("a Shared");
    let mut objects = (Vec::new(), Vec::new());
    same(value, held, CMD, &mut objects);
    let mut all: Vec<u64> = objects.0.iter().chain(&objects.1).copied().collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), objects.0.len() * 2, "no object is in both");
    assert_eq!(obj(value as i64).rc, 1, "only the maker holds its value");
    release(shared);
    release(value as i64);
}

/// A copy for another task keeps a limit (spec 2.2): a ring stays a ring
/// of its size, packed or not, and a list keeps its limit.
#[test]
fn a_copy_keeps_its_limit_and_stays_a_ring() {
    set_shapes();
    for (ty, op) in [
        (INTS, kavach_kir::RtOp::RingCapacity),
        (BYTES, kavach_kir::RtOp::RingCapacity),
        (INTS, kavach_kir::RtOp::ListCapacity),
    ] {
        let Type::Ref(id) = ty else { unreachable!() };
        let made = crate::capacity::capacity_op(op, 2, 0, 100 + i64::from(id), 0);
        let copied = copy(made as u64, ty) as i64;
        assert_eq!(crate::heap::limit_of(copied), Some(2));
        let ring = op == kavach_kir::RtOp::RingCapacity;
        assert_eq!(crate::heap::is_ring(copied), ring);
        release(made);
        release(copied);
    }
}

/// `s.get().line` and `s.get().name` (`RtOp::SharedField`): the field the
/// path names, read under the lock, with nothing else of the value
/// touched. On one core, as here, a text field is shared, as `get` shares
/// the whole value.
#[test]
fn a_field_of_a_shared_value_is_read_by_its_path() {
    set_shapes();
    let shared = super::shared::new_shared_on(false, cmd(7, "Lisbon"), SHARED_CMD, 0);
    assert_eq!(super::shared_field(shared, 3, 0), 7, "field 2, `line`");
    let name = super::shared_field(shared, 1, 0) as i64;
    assert_eq!(str_of(name), "set_load");
    let held = super::with_shared_value(shared, |v| crate::heap::slots(v as i64)[0]);
    assert_eq!(held, Some(name as u64), "the text in the cell");
    assert_eq!(obj(name).rc, 2, "held by the cell and by the reader");
    release(name);
    release(shared);
}
