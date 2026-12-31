// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A built-in type written with too few or too many types in `<…>` (spec
//! 2.9): `List` alone would hold anything, and its items would have no
//! type to check or to compile.

use crate::ty::Prim;
use kavach_ast::Code;

/// Why the built-in `name` can't be written as a type with `given` types
/// in its `<…>`, and the error's code; `None` when it can.
pub(crate) fn wrong_built_in(name: &str, given: usize) -> Option<(Code, String)> {
    if name.starts_with(|c: char| c.is_ascii_lowercase()) {
        let why = format!("`{name}` is a function, not a type (spec 3.4)");
        return Some((Code::WrongPlace, why));
    }
    if kavach_resolver::CAPABILITIES.contains(&name) {
        let why = format!(
            "`{name}` is a capability, not a type: a function names it after `uses`, and an agent after `can` (spec 8.1)"
        );
        return Some((Code::WrongPlace, why));
    }
    let (least, most, shown) = match name {
        "List" => (1, 1, "[Int]"),
        "Set" => (1, 1, "Set<Int>"),
        "Dict" => (2, 2, "{String: Int}"),
        "Frozen" => (1, 2, "Frozen<[Int]>"),
        "Shared" | "Weak" | "Ring" | "Task" | "Channel" | "Sender" | "Receiver" | "Ptr"
        | "Stream" => (1, 1, ""),
        _ if Prim::from_name(name).is_some() => (0, 0, ""),
        _ => return None,
    };
    if given < least {
        let write = match shown {
            "" => format!("{name}<Int>"),
            shown => shown.to_string(),
        };
        let what = if least == 1 { "type" } else { "types" };
        let why = format!("`{name}` needs the {what} it holds: write `{write}` (spec 2.9)");
        return Some((Code::Arguments, why));
    }
    let takes = match most {
        _ if given <= most => return None,
        0 => "no type arguments".to_string(),
        1 => "1 type argument, not more".to_string(),
        n => format!("{n} type arguments, not more"),
    };
    Some((
        Code::Arguments,
        format!("`{name}` takes {takes} (spec 2.9)"),
    ))
}
