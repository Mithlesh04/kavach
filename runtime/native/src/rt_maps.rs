// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Maps, `Shared` values and `list[i] = v` (spec 2.2, 6.2).
//!
//! A map keeps its entries in a hash table that remembers insertion order
//! (`table.rs`).

use crate::equality::hash_slot;
use crate::heap::{
    Data, alloc, alloc_slots, items_of, len_of, obj, release, release_slot, retain, shape, slot_at,
    unique,
};
use crate::rc::panic_holding;
use crate::rt::type_of;
use crate::rt_data::optional_item;
use kavach_kir::{RtOp, Shape, Type};

mod item_keys;
pub(crate) mod known_keys;

/// What setting an item of a list held twice does first, and then, when
/// the list is kept in GPU memory (spec 15.7, `rt_gpu/written.rs`): set
/// once a GPU call keeps a list. A hook, so a program with no GPU calls
/// doesn't link the GPU's runtime (decision 0024).
pub(crate) type KeptSet = (fn(i64, i64) -> Option<i64>, fn(i64, usize));
pub static KEPT_SET: std::sync::OnceLock<KeptSet> = std::sync::OnceLock::new();

/// `list[i] = v`: a copy of the list (unless unshared) with item `i` set.
/// A list kept in GPU memory that only the program and the runtime hold
/// changes in place, and the GPU's copy gets the item too (spec 15.7).
pub fn list_set(list: i64, i: i64, value: i64, line: i32) -> i64 {
    // Before a shared list is copied: a panic would lose the copy.
    let n = crate::heap::len_of(list) as i64;
    if i < 0 || i >= n {
        let why = kavach_runtime_core::list_index_panic(i128::from(i), n as usize);
        let ty = obj(list).ty();
        panic_holding(&why, line, &[(value, item_of(ty)), (list, ty)])
    }
    let kept = match KEPT_SET.get() {
        Some((before, _)) if obj(list).rc > 1 && !crate::mapped_lists::is_view(list) => {
            before(list, i)
        }
        _ => None,
    };
    let q = kept.unwrap_or_else(|| unique(list));
    let o = obj(q);
    let item = item_of(o.ty());
    if crate::flat::columns(o.ty()) {
        crate::columns::store(q, i as usize, value);
    } else if let w @ 1.. = crate::flat::width(o.ty()) {
        // A flat list: the item's fields are copied in.
        let at = i as usize * w;
        crate::flat::store(&mut crate::heap::slots_mut(q)[at..at + w], value);
    } else if let size @ 1.. = crate::flat::item_size(o.ty()) {
        // A packed list (decision 0045): the item's bytes, in place, so a
        // loop reading the buffer keeps reading it.
        crate::flat::set_item(crate::heap::slots_mut(q), i as usize, size, value as u64);
    } else {
        let old =
            crate::heap::with_slots(q, |s| std::mem::replace(&mut s[i as usize], value as u64));
        release_slot(old as i64, item);
    }
    if let (Some(_), Some((_, after))) = (kept, KEPT_SET.get()) {
        after(q, i as usize);
    }
    q
}

/// The type of the items of a list of type `ty`.
pub(crate) fn item_of(ty: Type) -> Type {
    match shape(ty) {
        Shape::List(t) => *t,
        _ => Type::I64,
    }
}

pub(crate) fn key_value_types(map: i64) -> (Type, Type) {
    match shape(obj(map).ty()) {
        Shape::Map(k, v) => (*k, *v),
        Shape::Set(t) => (*t, Type::Unit),
        _ => (Type::I64, Type::I64),
    }
}

/// Whether keys of type `kt` use the table's integer hashing: integers,
/// booleans and characters (equal exactly when their slots are).
fn int_key(kt: Type) -> bool {
    !kt.is_ref() && !kt.is_float()
}

/// The entry number of `key` in `map` (both borrowed). A lookup that saw a
/// long probe switches the map to the strong hash (`table.rs`).
pub(crate) fn find(map: i64, key: i64, kt: Type) -> Option<usize> {
    let cell = crate::heap::data(map);
    let (found, switch) = match &*cell.borrow() {
        // Floats are compared by value: 0.0 and -0.0 are the same key.
        Data::Map(t) if !int_key(kt) => {
            let hash = hash_slot(key, kt);
            (
                t.find(hash, |k| crate::equality::same_key(k as i64, key, kt)),
                false,
            )
        }
        Data::Map(t) => (t.find_int(key as u64), t.wants_strong()),
        _ => (None, false),
    };
    if switch && let Data::Map(t) = &mut *cell.borrow_mut() {
        t.make_strong();
    }
    found
}

/// A new, empty map of type `code`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_new(code: i64) -> i64 {
    alloc(type_of(code), Data::Map(Box::default()))
}

/// `map[key] ?? fallback` for an integer key and a scalar value, with
/// `map` borrowed: what generated code calls, without `kv_rt`'s dispatch
/// or reference counting.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_get_int(map: i64, key: i64, fallback: i64) -> i64 {
    let cell = crate::heap::data(map);
    let (value, switch) = match &*cell.borrow() {
        Data::Map(t) => (t.get_int(key as u64).map(|v| v as i64), t.wants_strong()),
        _ => (None, false),
    };
    if switch && let Data::Map(t) = &mut *cell.borrow_mut() {
        t.make_strong();
    }
    value.unwrap_or(fallback)
}

/// The hash `hash_slot` gives a text key.
fn text_hash(key: &str) -> u64 {
    let mut h = crate::hashing::FastHasher::new();
    std::hash::Hash::hash(key, &mut h);
    std::hash::Hasher::finish(&h)
}

/// `map[key]` like `kv_map_get_text`, with the key a borrowed text object.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_get_str(map: i64, key: i64) -> i64 {
    crate::heap::with_str(key, |k| get_text(map, k))
}

pub(crate) fn get_text(map: i64, key: &str) -> i64 {
    let hash = text_hash(key);
    let same = |k: u64| crate::heap::with_str(k as i64, |s| s == key);
    match &*crate::heap::data(map).borrow() {
        Data::Map(t) => t.find(hash, same).map_or(0, |e| {
            let value = t.slots[e * 2 + 1] as i64;
            retain(value);
            value
        }),
        _ => 0,
    }
}

/// `map[key] ?? fallback` for a text key (a borrowed text object) and a
/// plain value, with `map` borrowed: no dispatch, no reference counting.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_get_str_or(map: i64, key: i64, fallback: i64) -> i64 {
    crate::heap::with_str(key, |k| get_text_or(map, k, fallback))
}

/// `map[key] ?? fallback` with the key an item of a list of text at
/// `addr`, read where it is: a short key never becomes an object. `owned`
/// says the item is a copy whose long text is let go after.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_get_item_or(map: i64, addr: i64, owned: i64, fallback: i64) -> i64 {
    let item = crate::text_items::item_at(addr);
    let value = crate::text_items::with_item(item, |k| get_text_or(map, k, fallback));
    if owned != 0 {
        crate::text_items::release_all(item);
    }
    value
}

/// `map[key]` like `kv_map_get_str`, with the key an item as in
/// `kv_map_get_item_or`.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_get_item(map: i64, addr: i64, owned: i64) -> i64 {
    let item = crate::text_items::item_at(addr);
    let value = crate::text_items::with_item(item, |k| get_text(map, k));
    if owned != 0 {
        crate::text_items::release_all(item);
    }
    value
}

fn get_text_or(map: i64, key: &str, fallback: i64) -> i64 {
    let hash = text_hash(key);
    let same = |s: u64| crate::heap::with_str(s as i64, |s| s == key);
    match &*crate::heap::data(map).borrow() {
        Data::Map(t) => t
            .find(hash, same)
            .map_or(fallback, |e| t.slots[e * 2 + 1] as i64),
        _ => fallback,
    }
}

/// `map[key] = value` (all three owned): what generated code calls.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_insert(map: i64, key: i64, value: i64, line: i32) -> i64 {
    insert(map, key, value, line)
}

/// `map[key] = value` for an integer key and a value that holds no
/// reference (all three owned), what generated code calls for such maps
/// (`compiler/backend/llvm/src/maps.rs`): a map no one else holds, with
/// room under its limit, is changed with no look at its type, and with
/// nothing to let go of. Others go the general way.
#[unsafe(no_mangle)]
pub extern "C-unwind" fn kv_map_set_int(map: i64, key: i64, value: i64, line: i32) -> i64 {
    let o = obj(map);
    if o.rc == 1
        && let Data::Map(t) = &mut *crate::heap::data(map).borrow_mut()
        && crate::heap::limit_of(map).is_none_or(|n| t.len() < n)
    {
        t.insert_int(key as u64, value as u64);
        return map;
    }
    insert(map, key, value, line)
}

/// Sets `key` to `value` in `map` (all three owned); returns the map.
pub(crate) fn insert(map: i64, key: i64, value: i64, line: i32) -> i64 {
    let (kt, vt) = key_value_types(map);
    let given = [(key, kt), (value, vt), (map, obj(map).ty())];
    crate::capacity::check_insert(map, || find(map, key, kt).is_some(), line, &given);
    let q = unique(map);
    if int_key(kt) {
        // One probe finds the key or the place for it.
        let old = match &mut *crate::heap::data(q).borrow_mut() {
            Data::Map(table) => table.insert_int(key as u64, value as u64),
            _ => None,
        };
        if let Some(old) = old {
            release_slot(old as i64, vt);
        }
        return q;
    }
    // A text key is hashed once, for the search and the new entry.
    // Only a heap type has a shape: a float key isn't one (spec 2.2).
    let text = kt.is_ref() && matches!(shape(kt), Shape::Str);
    let hash = if text {
        crate::heap::with_str(key, text_hash)
    } else {
        let hash = hash_slot(key, kt);
        // A key nested too deeply has no hash (`walks.rs`).
        crate::walks::check(line);
        hash
    };
    let found = if text {
        crate::heap::with_str(key, |k| {
            let same = |s: u64| crate::heap::with_str(s as i64, |s| s == k);
            match &*crate::heap::data(q).borrow() {
                Data::Map(t) => t.find(hash, same),
                _ => None,
            }
        })
    } else {
        find(q, key, kt)
    };
    if let Data::Map(table) = &mut *crate::heap::data(q).borrow_mut() {
        match found {
            Some(e) => {
                let old = std::mem::replace(&mut table.slots[e * 2 + 1], value as u64);
                release_slot(old as i64, vt);
                release_slot(key, kt);
            }
            None => {
                table.push(hash, key as u64, value as u64);
            }
        }
    }
    q
}

/// Removes `key` from `map` (both owned); returns the map.
fn remove(map: i64, key: i64) -> i64 {
    let q = unique(map);
    let (kt, vt) = key_value_types(q);
    if let Some(e) = find(q, key, kt) {
        let removed = match &mut *crate::heap::data(q).borrow_mut() {
            Data::Map(table) => Some(table.remove(e)),
            _ => None,
        };
        if let Some((k, v)) = removed {
            release_slot(k as i64, kt);
            release_slot(v as i64, vt);
        }
    }
    release_slot(key, kt);
    q
}

/// A new list of type `code` holding `items` (already owned).
fn new_list(items: Vec<u64>, code: i64) -> i64 {
    alloc_slots(type_of(code), 0, items)
}

/// Map and `Shared` operations: `a` is the map or shared value.
pub fn map_or_shared(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    if op == RtOp::SharedNew {
        return crate::send::new_shared(a as u64, type_of(code), line);
    }
    if op == RtOp::MapInsert {
        return insert(a, b, c, line);
    }
    // Only a hint, for integer keys (`passes/src/prefetch.rs`).
    if op == RtOp::MapPrefetch {
        if let Data::Map(t) = &*crate::heap::data(a).borrow() {
            t.prefetch_int(b as u64);
        }
        release(a);
        return 0;
    }
    if op == RtOp::MapRemove {
        return remove(a, b);
    }
    // `a` is let go of at the end, or when taking a `Shared` value's lock
    // panics (spec 6.2).
    let held = crate::rc::Owned(a, obj(a).ty());
    // A `Shared` value is seen by other tasks: its turn first.
    if matches!(
        op,
        RtOp::SharedGet | RtOp::SharedField | RtOp::SharedSet | RtOp::SharedLock
    ) {
        crate::rt_tasks::turn();
    }
    let (kt, vt) = key_value_types(a);
    let owned = |slot: u64, t: Type| {
        if t.is_ref() {
            retain(slot as i64);
        }
        slot
    };
    let result = match op {
        RtOp::MapGet | RtOp::MapContains => {
            let found = find(a, b, kt);
            release_slot(b, kt);
            if op == RtOp::MapContains {
                found.is_some() as i64
            } else {
                let value = found.map(|e| owned(slot_at(a, e * 2 + 1).0 as u64, vt) as i64);
                optional_item(value, vt, code)
            }
        }
        RtOp::MapGetOr => {
            let found = find(a, b, kt);
            release_slot(b, kt);
            match found {
                Some(e) => {
                    release_slot(c, vt);
                    owned(slot_at(a, e * 2 + 1).0 as u64, vt) as i64
                }
                None => c,
            }
        }
        RtOp::MapLen => (len_of(a) / 2) as i64,
        RtOp::MapIsEmpty => (len_of(a) == 0) as i64,
        RtOp::MapKeys | RtOp::MapValues => {
            let slots = items_of(a);
            let (start, t) = if op == RtOp::MapKeys {
                (0, kt)
            } else {
                (1, vt)
            };
            let items = slots
                .iter()
                .skip(start)
                .step_by(2)
                .map(|s| owned(*s, t))
                .collect();
            new_list(items, code)
        }
        RtOp::MapEntries => {
            let pair = match shape(type_of(code)) {
                Shape::List(t) => *t,
                _ => Type::Unit,
            };
            let items = items_of(a)
                .chunks(2)
                .map(|e| alloc_slots(pair, 0, vec![owned(e[0], kt), owned(e[1], vt)]) as u64)
                .collect();
            new_list(items, code)
        }
        RtOp::SharedGet => {
            let inner = match shape(obj(a).ty()) {
                Shape::Shared(t) => *t,
                _ => Type::I64,
            };
            // Lent to an `update` whose function ends with one change.
            if b == 1 {
                return crate::send::lend_shared(a, inner, line) as i64;
            }
            crate::send::shared_value(a, inner, line) as i64
        }
        RtOp::SharedField => crate::send::shared_field(a, b as u64, line) as i64,
        RtOp::SharedLock | RtOp::SharedUnlock => {
            crate::send::shared_lock(a, op == RtOp::SharedLock, line);
            0
        }
        _ => {
            // SharedSet: every copy sees the change, so no copy-on-write.
            let inner = match shape(obj(a).ty()) {
                Shape::Shared(t) => *t,
                _ => Type::I64,
            };
            let old = crate::send::set_shared(a, b as u64, inner, line);
            release_slot(old as i64, inner);
            0
        }
    };
    drop(held);
    result
}
