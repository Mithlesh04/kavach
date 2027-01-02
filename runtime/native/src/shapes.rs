// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The program's heap types, and reading values out of objects: text,
//! lengths and slots. The objects themselves are in `heap.rs`.

use crate::heap::{Data, alloc, data, obj, release, retain, slot_area, slots};
use kavach_kir::{Shape, Type};
use std::sync::OnceLock;

static SHAPES: OnceLock<Vec<Shape>> = OnceLock::new();

/// For each heap type: whether its objects can hold references.
static HOLDS_REFS: OnceLock<Vec<bool>> = OnceLock::new();

/// Sets the program's heap types: a table given whole (a built program's,
/// read at its start) is kept as it is, not copied.
pub fn set_shapes(shapes: impl Into<Vec<Shape>>) {
    let shapes: Vec<Shape> = shapes.into();
    crate::flat::set_widths(&shapes);
    let refs = shapes
        .iter()
        .enumerate()
        .map(|(id, s)| match s {
            // A flat list holds only numbers (`flat.rs`).
            Shape::List(_) if kavach_kir::flat_width(&shapes, Type::Ref(id as u32)) > 0 => false,
            Shape::List(t) | Shape::Shared(t) | Shape::Set(t) | Shape::Optional(t) => t.is_ref(),
            Shape::Map(k, v) => k.is_ref() || v.is_ref(),
            Shape::Tuple(ts) | Shape::Closure(ts) => ts.iter().any(|t| t.is_ref()),
            Shape::Record { fields, .. } => fields.iter().any(|f| f.ty.is_ref()),
            Shape::Union { variants, .. } => variants
                .iter()
                .any(|v| v.fields.iter().any(|f| f.ty.is_ref())),
            Shape::Str | Shape::Bytes | Shape::Decimal | Shape::BigInt | Shape::Regex => false,
            _ => true,
        })
        .collect();
    let _ = HOLDS_REFS.set(refs);
    let _ = SHAPES.set(shapes);
}

/// The first heap type with this shape, such as the program's text type.
pub fn first_of(wanted: &Shape) -> Type {
    let shapes = SHAPES.get().expect("shapes are set before running");
    Type::Ref(shapes.iter().position(|s| s == wanted).unwrap_or(0) as u32)
}

/// The union named `name` whose first variant is `first`: a built-in
/// union such as `JsonError` (spec 2.12), when the program uses it.
pub fn find_union(name: &str, first: &str) -> Option<Type> {
    let shapes = SHAPES.get()?;
    let id = shapes.iter().position(|s| {
        matches!(s, Shape::Union { name: n, variants }
            if n == name && variants.first().is_some_and(|v| v.name == first))
    })?;
    Some(Type::Ref(id as u32))
}

pub fn shape(ty: Type) -> &'static Shape {
    let Type::Ref(id) = ty else {
        return &Shape::Str;
    };
    &SHAPES.get().expect("shapes are set before running")[id as usize]
}

pub(crate) fn holds_refs(ty: Type) -> bool {
    match ty {
        Type::Ref(id) => HOLDS_REFS.get().is_none_or(|r| r[id as usize]),
        _ => false,
    }
}

pub fn new_str(text: String, ty: Type) -> i64 {
    alloc(ty, Data::Str(text.into()))
}

/// New text from a borrowed `&str`: short text needs no heap buffer.
pub fn new_text(text: &str, ty: Type) -> i64 {
    alloc(ty, Data::Str(crate::text::Text::of(text)))
}

pub fn str_of(p: i64) -> String {
    with_str(p, str::to_string)
}

/// Calls `f` with the text in `p` (borrowed, not copied).
pub fn with_str<R>(p: i64, f: impl FnOnce(&str) -> R) -> R {
    match &*data(p).borrow() {
        Data::Str(s) => f(s.as_str()),
        // SAFETY: a view holds a reference to the string its bytes are
        // part of, so they are not freed; text changes in place only
        // while it has one holder (`kv_concat`, `unique`), so they don't
        // move or change; and they were a whole `&str` (`rt_views.rs`).
        Data::View(_, at, len) => f(unsafe {
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(*at as *const u8, *len))
        }),
        _ => f(""),
    }
}

/// The error inside any `context` wrappers (borrowed, like `p`).
pub fn innermost(p: i64) -> i64 {
    match &*data(p).borrow() {
        Data::Context(c) => innermost(c.1 as i64),
        _ => p,
    }
}

/// The number of slots of a tuple, record, map or set, or of items of a
/// list.
pub fn len_of(p: i64) -> usize {
    if crate::flat::packed(obj(p).ty()) {
        return crate::heap::list_len_items(p);
    }
    match &*data(p).borrow() {
        Data::Map(t) => t.len() * 2,
        _ => slot_area(p).1 / crate::flat::width(obj(p).ty()).max(1),
    }
}

/// Slot `i` of a list, tuple, record, map or set (borrowed), and its type.
/// A map's slots count its removed entries too: `i` is one `find` gave.
pub fn slot_at(p: i64, i: usize) -> (i64, Type) {
    let ty = slot_type(p, i);
    if crate::flat::packed(obj(p).ty()) {
        return (crate::flat::slot_of(slots(p), i, ty) as i64, ty);
    }
    match &*data(p).borrow() {
        Data::Map(t) => return (t.slots[i] as i64, ty),
        Data::Json(..) => {}
        _ => return (slots(p)[i] as i64, ty),
    }
    (json_field(p), ty)
}

/// Item `i` of a list, or slot `i` of a tuple, record, map or set, as
/// an owned value: retained, or boxed from a flat list.
pub fn item_owned(p: i64, i: usize) -> i64 {
    let ty = obj(p).ty();
    match crate::flat::width(ty) {
        0 => {
            let (slot, t) = slot_at(p, i);
            if t.is_ref() {
                retain(slot);
            }
            slot
        }
        _ if crate::flat::columns(ty) => {
            crate::flat::box_item(crate::flat::item_type(ty), &crate::columns::item(p, i))
        }
        w => crate::flat::box_item(crate::flat::item_type(ty), &slots(p)[i * w..(i + 1) * w]),
    }
}

/// The items of a list, or slots of a tuple, record, map or set: a copy,
/// borrowed from `p`. A flat list's items are boxed into objects, which
/// are released when this is dropped.
pub struct Items {
    slots: Vec<u64>,
    boxed: bool,
}

impl std::ops::Deref for Items {
    type Target = [u64];
    fn deref(&self) -> &[u64] {
        &self.slots
    }
}

impl<'a> IntoIterator for &'a Items {
    type Item = &'a u64;
    type IntoIter = std::slice::Iter<'a, u64>;
    fn into_iter(self) -> Self::IntoIter {
        self.slots.iter()
    }
}

impl Drop for Items {
    fn drop(&mut self) {
        if self.boxed {
            self.slots.iter().for_each(|s| release(*s as i64));
        }
    }
}

/// What makes the list or map of a `Json` on a tape
/// (`rt_json_tape::field`), set by the first document a program parses.
/// Reached through this, so a program that never parses JSON doesn't
/// link the JSON code (decision 0024).
pub(crate) static JSON_FIELD: std::sync::OnceLock<fn(i64) -> i64> = std::sync::OnceLock::new();

fn json_field(p: i64) -> i64 {
    JSON_FIELD.get().map_or(0, |f| f(p))
}

#[cfg(test)]
thread_local! {
    /// How many times `items_of` made the items of a whole object on
    /// this thread: tests check that a slice reads only its own items.
    pub(crate) static WHOLE_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether an object of type `ty` is a list whose slots are its items:
/// neither packed, nor flat, nor of text.
pub(crate) fn slots_are_items(ty: Type) -> bool {
    matches!(shape(ty), Shape::List(_))
        && !crate::flat::packed(ty)
        && !crate::flat::is_text(ty)
        && crate::flat::width(ty) == 0
}

pub fn items_of(p: i64) -> Items {
    #[cfg(test)]
    WHOLE_READS.with(|n| n.set(n.get() + 1));
    if let Data::Map(t) = &*data(p).borrow() {
        let slots = t.entries().flatten().copied().collect();
        return Items {
            slots,
            boxed: false,
        };
    }
    // A `Json` array or object on a tape: its list or map.
    if matches!(&*data(p).borrow(), Data::Json(..)) {
        return Items {
            slots: vec![json_field(p) as u64],
            boxed: false,
        };
    }
    let ty = obj(p).ty();
    if crate::flat::packed(ty) {
        return Items {
            slots: crate::flat::unpack(
                slots(p),
                crate::heap::list_len_items(p),
                crate::flat::item_of(ty),
            ),
            boxed: false,
        };
    }
    match crate::flat::width(ty) {
        0 => Items {
            slots: slots(p).to_vec(),
            boxed: false,
        },
        w => Items {
            slots: crate::flat::with_rows(p, |rows| {
                crate::flat::box_all(crate::flat::item_type(ty), rows, w)
            }),
            boxed: true,
        },
    }
}

/// The type of slot `i` of object `p`.
pub fn slot_type(p: i64, i: usize) -> Type {
    let o = obj(p);
    match shape(o.ty()) {
        // A list of text: its words are not slots (see `text_items.rs`).
        Shape::List(_) if crate::flat::is_text(o.ty()) => Type::I64,
        // A flat list's slots are the fields of its items.
        Shape::List(t) if crate::flat::width(o.ty()) > 0 => {
            crate::flat::field_type(*t, i % crate::flat::width(o.ty()))
        }
        Shape::List(t) => *t,
        Shape::Map(k, v) => [*k, *v][i % 2],
        Shape::Set(t) => [*t, Type::Unit][i % 2],
        // A closure: the function's address, then its captured values.
        Shape::Closure(ts) if i > 0 => ts[i - 1],
        Shape::Tuple(ts) => ts[i],
        // An interface value: the concrete value (its type in slot 1),
        // the type slot itself, then the method closures (spec 2.15).
        Shape::Iface { methods, .. } => match i {
            0 => crate::rt::type_of(crate::heap::slots(p)[1] as i64),
            1 => Type::I64,
            _ => methods[i - 2].1,
        },
        Shape::Record { fields, .. } => fields[i].ty,
        Shape::Union { variants, .. } => variants[o.tag as usize].fields[i].ty,
        _ => Type::I64,
    }
}

/// The function of closure object `closure`, as the function pointer
/// type `F` the caller names. Every call of a closure from the runtime
/// goes through here, so the one argument below covers them all.
///
/// # Safety
/// The code generator compiled `closure`'s function with exactly the
/// signature `F`, an `extern "C-unwind" fn` pointer type. Nothing at run
/// time can check that: a closure object doesn't record its signature.
#[allow(unsafe_code)]
pub unsafe fn closure_fn<F: Copy>(closure: i64) -> F {
    const { assert!(size_of::<F>() == size_of::<usize>()) };
    let f = slots(closure)[0] as usize;
    debug_assert_ne!(f, 0, "slot 0 of a closure holds its function");
    // SAFETY: slot 0 of a closure is its function's address
    // (`Shape::Closure`), whose code lives as long as the program; `F` is
    // that function's signature (the caller's promise), and a function
    // pointer the size of the address (checked above).
    unsafe { std::mem::transmute_copy(&f) }
}

/// The type of each slot inside object `p`, for releasing and printing.
pub fn slot_types(p: i64) -> Vec<Type> {
    (0..len_of(p)).map(|i| slot_type(p, i)).collect()
}
