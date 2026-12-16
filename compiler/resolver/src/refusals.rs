// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The refusal every capability call can fail with (spec 8.2, decision
//! 0310). A union a capability's method fails with has the variant
//! `Denied(reason: String)`; this pass adds it where the union doesn't
//! write it, so every later stage sees the union as if it were written.
//! A method with no error fails with `std.agents`' `CapabilityError`.
//!
//! Which union a method names is known once names are resolved, so a
//! program this pass changes is resolved again. The added names have no
//! text of their own: each stands at a place in the declaration where no
//! name can start, as a use of a name is known by where it starts.

use crate::{Module, Resolution, resolve_modules};
use kavach_ast::{Field, File, Ident, ItemKind, Path, Span, TypeBody, TypeExpr, TypeKind, Variant};
use std::collections::BTreeMap;

/// Resolves the files of a program, as [`resolve_modules`] does, and adds
/// the refusals its capabilities' methods need to `file`.
pub fn resolve_program(file: &mut File, modules: &[Module]) -> Resolution {
    let resolution = resolve_modules(file, modules);
    let unions = unions(file, modules, &resolution);
    let bare = fill_bare(file);
    for item in &mut file.items {
        let ItemKind::Type(t) = &mut item.kind else {
            continue;
        };
        let (Some(cap), TypeBody::Union(variants)) = (unions.get(&t.name.span.start), &mut t.body)
        else {
            continue;
        };
        // An enum whose variants have values can't have one with a field;
        // the checker asks for a union (spec 2.6).
        if variants
            .iter()
            .any(|v| v.name.name == "Denied" || v.value.is_some())
        {
            continue;
        }
        variants.push(denied(item.span.start, t.name.span.end));
        file.refusals.push((t.name.span.start, cap.clone()));
    }
    if bare.is_empty() && file.refusals.is_empty() {
        return resolution;
    }
    let mut resolution = resolve_modules(file, modules);
    // The standard library's own, also where the program has a type of
    // that name.
    if let Some(def) = resolution.std_type("CapabilityError") {
        resolution.uses.extend(bare.into_iter().map(|at| (at, def)));
    }
    resolution
}

/// The unions the capabilities' methods fail with, by where their names
/// start, each with its first such capability. A union of the standard
/// library or of another package stays as it is: its own code matches on
/// it, and can't know of the variant.
fn unions(file: &File, modules: &[Module], res: &Resolution) -> BTreeMap<u32, String> {
    let home = |at: u32| {
        (modules.iter().find(|m| m.start <= at && at < m.end))
            .map(|m| (m.name.starts_with("std."), m.package.as_str()))
    };
    let mut found = BTreeMap::new();
    for item in &file.items {
        let ItemKind::Capability(c) = &item.kind else {
            continue;
        };
        for m in &c.methods {
            let ItemKind::Fn(f) = &m.kind else {
                continue;
            };
            let Some(TypeKind::Named { path, .. }) = f.errors.as_ref().map(|e| &e.kind) else {
                continue;
            };
            let union = (path.segments.last())
                .and_then(|s| res.uses.get(&s.span.start))
                .and_then(|d| res.defs[*d].span)
                .filter(|s| home(s.start) == home(c.name.span.start));
            if let Some(span) = union {
                found
                    .entry(span.start)
                    .or_insert_with(|| c.name.name.clone());
            }
        }
    }
    found
}

/// Gives each capability method with no error `CapabilityError`, and
/// says where those names stand.
fn fill_bare(file: &mut File) -> Vec<u32> {
    let mut at = Vec::new();
    for item in &mut file.items {
        let ItemKind::Capability(c) = &mut item.kind else {
            continue;
        };
        for m in &mut c.methods {
            let ItemKind::Fn(f) = &mut m.kind else {
                continue;
            };
            if f.errors.is_none() {
                // The `(` after the method's name.
                at.push(f.name.span.end);
                f.errors = Some(named("CapabilityError", f.name.span.end));
            }
        }
    }
    at
}

/// `Denied(reason: String)` of the union whose declaration starts at
/// `start` (its `type` or `pub`) and whose name ends at `end`.
fn denied(start: u32, end: u32) -> Variant {
    Variant {
        name: ident("Denied", end),
        fields: vec![Field {
            name: ident("reason", end),
            ty: named("String", start),
            json: Vec::new(),
            default: None,
            is_pub: false,
            is_read: false,
            is_secret: false,
            docs: Vec::new(),
        }],
        value: None,
    }
}

fn ident(name: &str, at: u32) -> Ident {
    Ident {
        name: name.to_string(),
        span: Span { start: at, end: at },
    }
}

fn named(name: &str, at: u32) -> TypeExpr {
    let segments = vec![ident(name, at)];
    let span = segments[0].span;
    TypeExpr {
        kind: TypeKind::Named {
            path: Path { segments, span },
            args: Vec::new(),
        },
        span,
    }
}
