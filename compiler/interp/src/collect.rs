// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The program's functions, types, methods, agents and capabilities,
//! gathered by their definitions before anything runs (split from
//! `interp.rs`).

use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::*;
use kavach_resolver::DefKind;
use std::collections::HashMap;

impl<'a> Interp<'a> {
    pub(crate) fn collect(&mut self) {
        let fn_items = |methods: &'a [Item]| -> HashMap<&'a str, &'a FnDecl> {
            methods
                .iter()
                .filter_map(|m| match &m.kind {
                    ItemKind::Fn(f) => Some((f.name.name.as_str(), f)),
                    _ => None,
                })
                .collect()
        };
        for item in &self.c.file.items {
            match &item.kind {
                ItemKind::Fn(f) => {
                    if let Some(&def) = self.decl.get(&f.name.span.start) {
                        self.fns.insert(def, f);
                    }
                }
                ItemKind::Type(t) => {
                    let Some(&def) = self.decl.get(&t.name.span.start) else {
                        continue;
                    };
                    match &t.body {
                        TypeBody::Record(r) => {
                            self.records.insert(def, t);
                            let drops = t
                                .implements
                                .iter()
                                .any(|i| self.c.resolution.builtin_named(i) == Some("Drop"));
                            if drops {
                                self.drop_types.insert(def);
                            }
                            self.methods
                                .entry(def)
                                .or_default()
                                .extend(fn_items(&r.methods));
                        }
                        TypeBody::Alias(_) => {}
                        TypeBody::Union(_) => {
                            self.unions.insert(def, t);
                            // A union can implement `Drop` too (spec 6.1).
                            if self.c.drop_types.contains(&def) {
                                self.drop_types.insert(def);
                            }
                        }
                    }
                }
                ItemKind::Extend(e) => {
                    // `extend<T> [T]`, `extend<K, V> [K: V]` (spec 2.5).
                    let collection = match &e.target.kind {
                        TypeKind::List(_) => Some("List"),
                        TypeKind::Map(..) => Some("Dict"),
                        _ => None,
                    };
                    if let Some(kind) = collection {
                        self.ext_methods
                            .entry(kind.to_string())
                            .or_default()
                            .extend(fn_items(&e.methods));
                        continue;
                    }
                    let TypeKind::Named { path, .. } = &e.target.kind else {
                        continue;
                    };
                    let first = &path.segments[0];
                    let Some(&def) = self.c.resolution.uses.get(&first.span.start) else {
                        continue;
                    };
                    if self.c.resolution.defs[def].kind == DefKind::Builtin {
                        self.ext_methods
                            .entry(first.name.clone())
                            .or_default()
                            .extend(fn_items(&e.methods));
                    } else {
                        self.methods
                            .entry(def)
                            .or_default()
                            .extend(fn_items(&e.methods));
                    }
                }
                ItemKind::Agent(a) => {
                    if let Some(&def) = self.decl.get(&a.name.span.start) {
                        self.agents.insert(def, a);
                    }
                }
                ItemKind::Capability(c) => {
                    if let Some(&def) = self.decl.get(&c.name.span.start) {
                        self.capabilities.insert(def, c);
                    }
                }
                _ => {}
            }
        }
    }
}

/// The name `extend` uses for a built-in value's type.
pub(crate) fn type_name(v: &Value<'_>) -> Option<&'static str> {
    Some(match v {
        Value::Str(_) => "String",
        Value::Int(_, p) | Value::Wide(_, p) => p.name(),
        Value::Float(_) => "Float",
        Value::Float32(_) => "Float32",
        Value::Decimal(_) | Value::BigDecimal(_) => "Decimal",
        Value::BigInt(_) => "BigInt",
        Value::Bool(_) => "Bool",
        Value::Char(_) => "Char",
        Value::Bytes(_) => "Bytes",
        // Methods added with `extend<T> [T]` and the like (spec 2.5).
        Value::List(items) if items.ring => "Ring",
        Value::List(_) => "List",
        Value::Map(_) => "Dict",
        Value::Set(_) => "Set",
        _ => return None,
    })
}
