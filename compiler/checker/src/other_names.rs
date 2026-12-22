// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Other languages' names for a built-in method (spec 13.6, 14.2): where
//! Kavach has a method or form for the same job, the name is a
//! `not-kavach` error that names Kavach's way.

use crate::ty::{Prim, Ty};

/// Kavach's name for a method other languages name differently: `length`
/// is `len`, `append` is `push`. For "has no method" and "has no field".
pub(crate) fn kavach_name(recv: &Ty, name: &str) -> Option<&'static str> {
    let text = matches!(recv, Ty::Prim(Prim::String));
    let number = matches!(recv, Ty::Prim(p) if p.is_numeric());
    let list = matches!(recv, Ty::List(_));
    let builder = matches!(recv, Ty::Builtin("TextBuilder", _));
    let sized = text || list || builder || matches!(recv, Ty::Map(..) | Ty::Set(_));
    // A stream reads its items once, in order, with a list's reading
    // methods (2.22); a ring has `contains` (14.2).
    let stream = matches!(recv, Ty::Builtin("Stream", _));
    let ring = matches!(recv, Ty::Builtin("Ring", _));
    let walks = list || stream || matches!(recv, Ty::Set(_));
    Some(match name {
        "length" | "size" | "count" | "Count" | "len" if sized => "len()",
        "append" | "push_back" | "add" if list || builder => "push(x)",
        "splice" if list => {
            "remove_many(1..4)` for 3 items from 1, `remove(at)` for one, or `insert(at, item)"
        }
        "removeAt" | "remove_at" | "RemoveAt" | "delete_at" | "deleteAt" | "erase" if list => {
            "remove(at)"
        }
        "insertAt" | "insert_at" | "Insert" if list => "insert(at, item)",
        "to_lower" | "to_lowercase" | "lowercase" | "lowercased" | "toLowerCase" | "ToLower"
        | "downcase"
            if text =>
        {
            "lower()"
        }
        "to_upper" | "to_uppercase" | "uppercase" | "uppercased" | "toUpperCase" | "ToUpper"
        | "upcase"
            if text =>
        {
            "upper()"
        }
        "strip" if text => "trim()",
        "isEmpty" | "empty" if sized => "is_empty()",
        "equals" | "Equals" => "==",
        "toFixed" | "to_fixed" if number => "text(places: 2)",
        "toLocaleString" if number => "text(thousands: \",\")",
        "toString" | "ToString" | "to_s" | "to_str" => "String(x)",
        "padStart" | "rjust" | "zfill" if text => "pad_left(width, '0')",
        "padEnd" | "ljust" if text => "pad_right(width, ' ')",
        "trimStart" | "lstrip" if text => "trim_start()",
        "trimEnd" | "rstrip" if text => "trim_end()",
        "replaceAll" if text => "replace(old, new)",
        "charAt" if text => "s[i]",
        "startswith" | "startsWith" if text => "starts_with(part)",
        "endswith" | "endsWith" if text => "ends_with(part)",
        "some" if walks => "any(test)",
        "every" if walks => "all(test)",
        "includes" if text || walks || ring => "contains(x)",
        "reduce" | "inject" | "foldl" | "foldLeft" | "fold_left" | "Aggregate" if walks => {
            "fold(start, (so_far, x) => …)"
        }
        "intersect" if matches!(recv, Ty::Set(_)) => "intersection(other)",
        "contains" | "has" | "has_key" | "containsKey" | "includes"
            if matches!(recv, Ty::Map(..)) =>
        {
            "contains_key(key)"
        }
        "update" if matches!(recv, Ty::Map(..)) => "a = a.merge(b)",
        "each" | "forEach" | "foreach" if walks => "for_each(f)",
        "findIndex" | "findindex" | "find_first_index" if list || stream => "find_index(test)",
        "findLastIndex" if list => "find_last_index(test)",
        "find" | "indexOf" if text => "index_of(part)",
        "indexOf" if list || stream => "index_of(x)",
        "reversed" | "reverse" if list || text => "xs[::-1]",
        "slice" | "substring" | "substr" if list || text => "a slice, `xs[a:b]`",
        "flat" | "flatten" if list => "collections.flatten(lists)",
        "zip" if list => "collections.zip(xs, ys)",
        "take" if list || text => "a slice, `xs[:n]`",
        "skip" if list || text => "a slice, `xs[n:]`",
        "sorted" if list => "sort()",
        "join" | "await" | "get" | "result" if matches!(recv, Ty::Builtin("Task", _)) => "wait()",
        _ => return None,
    })
}

/// What [`kavach_name`] gives, in the message's quotes: the code, or the
/// words with the code they bring quoted already.
pub(crate) fn quoted(name: &str) -> String {
    match name.starts_with("a slice, ") {
        true => name.to_string(),
        false => format!("`{name}`"),
    }
}
