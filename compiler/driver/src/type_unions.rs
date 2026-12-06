// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `type Item = String | Int` (spec 2.6): a name for an inline union,
//! because every member is a type. The parser can't tell `String | Int`
//! from `Pending | Paid`, two variants, when each is a bare name; this
//! pass, before names are resolved, makes a line of bare names that are
//! all types an alias of the inline union. A type here is a built-in
//! type, a type or interface the same module declares or imports by
//! name, or a public type of the standard library, which every module
//! sees.

use kavach_ast::{File, Ident, ItemKind, Path, TypeBody, TypeExpr, TypeKind};
use kavach_resolver::Module;
use std::collections::HashSet;

/// Built-in types that need type arguments: alone, they are not a type.
const NEEDS_ARGS: &[&str] = &[
    "List", "Dict", "Set", "Ring", "Range", "Stream", "Shared", "Weak", "Frozen", "Task",
    "Channel", "Sender", "Receiver", "Ptr", "Self",
];

/// Makes each union declaration whose variants are all bare type names
/// an alias of the inline union of those types.
pub(crate) fn to_aliases(file: &mut File, modules: &[Module]) {
    let module_of = |at: u32| modules.iter().position(|m| m.start <= at && at < m.end);
    let mut own: Vec<HashSet<String>> = vec![HashSet::new(); modules.len() + 1];
    let mut std_types = HashSet::new();
    for item in &file.items {
        let m = module_of(item.span.start);
        let names: Vec<&str> = match &item.kind {
            ItemKind::Type(t) => vec![&t.name.name],
            ItemKind::Interface(i) => vec![&i.name.name],
            ItemKind::Use(u) => u.names.iter().map(|n| n.name.as_str()).collect(),
            _ => continue,
        };
        let in_std = m.is_some_and(|m| modules[m].name.starts_with("std."));
        if in_std && item.is_pub && !matches!(item.kind, ItemKind::Use(_)) {
            std_types.extend(names.iter().map(|n| n.to_string()));
        }
        own[m.unwrap_or(modules.len())].extend(names.iter().map(|n| n.to_string()));
    }
    let is_type = |name: &str, m: usize| {
        name.starts_with(char::is_uppercase)
            && ((kavach_resolver::PRELUDE_TYPES.contains(&name) && !NEEDS_ARGS.contains(&name))
                || own[m].contains(name)
                || std_types.contains(name))
    };
    for item in &mut file.items {
        let m = module_of(item.span.start).unwrap_or(modules.len());
        let ItemKind::Type(t) = &mut item.kind else {
            continue;
        };
        let TypeBody::Union(variants) = &t.body else {
            continue;
        };
        let all_types = variants.len() >= 2
            && variants.iter().all(|v| {
                v.fields.is_empty()
                    && v.value.is_none()
                    && v.name.name != t.name.name
                    && is_type(&v.name.name, m)
            });
        if !all_types {
            continue;
        }
        let members: Vec<TypeExpr> = variants.iter().map(|v| named(&v.name)).collect();
        let span = kavach_ast::Span {
            start: members[0].span.start,
            end: members[members.len() - 1].span.end,
        };
        t.body = TypeBody::Alias(TypeExpr {
            kind: TypeKind::Union(members),
            span,
        });
    }
}

fn named(name: &Ident) -> TypeExpr {
    TypeExpr {
        kind: TypeKind::Named {
            path: Path {
                segments: vec![name.clone()],
                span: name.span,
            },
            args: Vec::new(),
        },
        span: name.span,
    }
}
