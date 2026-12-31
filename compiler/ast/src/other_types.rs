// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types written as other languages write them (spec 13.6): `string`,
//! `Map<string, number>`, `list[str]`. [`other_type`] says what Kavach
//! writes instead, for the message. The parser and the resolver use it: the
//! parser for what isn't Kavach's grammar, the resolver for the rest.

use crate::{TypeExpr, TypeKind};

/// Kavach's type for another language's name of a simple type.
fn simple(name: &str) -> Option<&'static str> {
    Some(match name {
        "string" | "str" => "String",
        "int" | "integer" | "Integer" | "long" | "Long" | "i64" | "int64" | "bigint" => "Int",
        "number" | "Number" | "float" | "double" | "Double" | "f64" | "float64" => "Float",
        "bool" | "boolean" | "Boolean" => "Bool",
        "char" => "Char",
        "bytes" => "Bytes",
        "decimal" => "Decimal",
        "i8" | "int8" => "Int8",
        "i16" | "int16" | "short" => "Int16",
        "i32" | "int32" => "Int32",
        "u8" | "uint8" | "byte" => "UInt8",
        "u16" | "uint16" => "UInt16",
        "u32" | "uint32" => "UInt32",
        "u64" | "uint64" => "UInt64",
        "usize" | "uint" => "UInt",
        "f32" | "float32" => "Float32",
        "any" | "Any" | "unknown" | "object" | "Object" | "dynamic" => "Unknown",
        _ => return None,
    })
}

/// Whether `t` is another language's word for a missing value.
fn missing(t: &TypeExpr) -> bool {
    matches!(t.kind, TypeKind::None)
        || matches!(single(t), Some("null" | "undefined" | "None" | "nil"))
}

fn single(t: &TypeExpr) -> Option<&str> {
    match &t.kind {
        TypeKind::Named { path, args } if path.segments.len() == 1 && args.is_empty() => {
            Some(&path.segments[0].name)
        }
        _ => None,
    }
}

/// The help for a type named `name` with `args`, when it is another
/// language's way to write one: what to write instead, and a word more
/// where that isn't all. `own` says whether the program has a type of a
/// name, which then keeps its meaning (spec 1.15).
pub fn other_type(name: &str, args: &[TypeExpr], own: &dyn Fn(&str) -> bool) -> Option<String> {
    if own(name) {
        return None;
    }
    Some(match (name, args) {
        ("number" | "Number", []) => {
            "write `Float`, or `Int` for whole numbers (spec 2.1)".to_string()
        }
        ("any" | "Any" | "object" | "Object" | "dynamic", []) => {
            "name the types it can be, as in `String | Int` (spec 2.6), or write `Json` for data of any shape (2.12), or `Unknown` (2.23)".to_string()
        }
        ("Promise", [t]) if single(t) == Some("void") => {
            "a function that gives nothing back has no `->`, and any function can wait (spec 3.1, 9)".to_string()
        }
        ("void" | "Unit", []) => {
            "a function that gives nothing back has no `->` (spec 3.1)".to_string()
        }
        ("Map" | "Record" | "HashMap" | "Dictionary" | "dict", []) => {
            "write the key's type and the value's, as in `{String: Int}` (spec 2.2)".to_string()
        }
        ("Array" | "list" | "Vec", []) => {
            "write the items' type in brackets, as in `[Int]` (spec 2.2)".to_string()
        }
        _ => {
            let section = if simple(name).is_some() { "2.1" } else { "2" };
            format!("write `{}` (spec {section})", changed(name, args, own)?)
        }
    })
}

/// `name<args>` in Kavach's words; `None` when it is no other language's.
fn changed(name: &str, args: &[TypeExpr], own: &dyn Fn(&str) -> bool) -> Option<String> {
    if own(name) {
        return None;
    }
    let show = |t: &TypeExpr| kavach_type(t, own);
    Some(match (name, args) {
        (_, []) => simple(name)?.to_string(),
        ("Map" | "Record" | "HashMap" | "Dictionary" | "dict", [k, v]) => {
            format!("{{{}: {}}}", show(k), show(v))
        }
        (
            "Array" | "ReadonlyArray" | "ArrayList" | "Vec" | "list" | "Sequence" | "Iterable",
            [t],
        ) => {
            format!("[{}]", show(t))
        }
        ("Option" | "Optional" | "Maybe", [t]) => optional(show(t)),
        // What a function gives and what it can fail with (spec 5.1).
        ("Result", [t]) => format!("{} ! Error", show(t)),
        ("Result", [t, e]) => format!("{} ! {}", show(t), show(e)),
        // Any function can wait (spec 9): what it gives is enough.
        ("Promise" | "Awaitable", [t]) => show(t),
        ("HashSet" | "set", [t]) => format!("Set<{}>", show(t)),
        ("tuple" | "Tuple", _) => {
            format!("({})", args.iter().map(show).collect::<Vec<_>>().join(", "))
        }
        ("Union", _) => other_union(args, own)
            .unwrap_or_else(|| args.iter().map(show).collect::<Vec<_>>().join(" | ")),
        _ => return None,
    })
}

/// `T?`, with brackets around a union.
fn optional(shown: String) -> String {
    if shown.contains(" | ") {
        return format!("({shown})?");
    }
    format!("{shown}?")
}

/// `string | null`: what to write, when a member is another language's
/// word for a missing value.
pub fn other_union(members: &[TypeExpr], own: &dyn Fn(&str) -> bool) -> Option<String> {
    let habit = |t: &TypeExpr| missing(t) && !matches!(t.kind, TypeKind::None);
    if !members.iter().any(habit) {
        return None;
    }
    let rest: Vec<String> = (members.iter().filter(|t| !missing(t)))
        .map(|t| kavach_type(t, own))
        .collect();
    (!rest.is_empty()).then(|| optional(rest.join(" | ")))
}

/// A written type in Kavach's words, its parts too.
pub fn kavach_type(t: &TypeExpr, own: &dyn Fn(&str) -> bool) -> String {
    let show = |t: &TypeExpr| kavach_type(t, own);
    let list =
        |ts: &[TypeExpr], between: &str| ts.iter().map(show).collect::<Vec<_>>().join(between);
    match &t.kind {
        TypeKind::Named { path, args } => {
            let name: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
            let name = name.join(".");
            match changed(&name, args, own) {
                Some(kavach) => kavach,
                None if args.is_empty() => name,
                None => format!("{name}<{}>", list(args, ", ")),
            }
        }
        TypeKind::List(x) => format!("[{}]", show(x)),
        TypeKind::Map(k, v) => format!("{{{}: {}}}", show(k), show(v)),
        TypeKind::Optional(x) => optional(show(x)),
        TypeKind::Tuple(ts) => format!("({})", list(ts, ", ")),
        TypeKind::Union(ts) => other_union(ts, own).unwrap_or_else(|| list(ts, " | ")),
        TypeKind::None => "none".to_string(),
        _ => "…".to_string(),
    }
}
