// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The generic arguments written in a call, as in `first<Int>(xs)` and
//! `grid<width: 3>()` (spec 2.9): types in order, numbers by name.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashMap;

impl Checker<'_> {
    /// ": its numbers are `width` and `height`", for messages, with the
    /// code of the message it ends.
    pub(crate) fn numbers_named(&self, generics: &[DefId]) -> (Code, String) {
        let names: Vec<String> = (generics.iter())
            .filter(|g| self.is_num_param(**g))
            .map(|g| format!("`{}`", self.def_name(*g)))
            .collect();
        match names.len() {
            0 => (Code::Arguments, ": it takes no numbers".to_string()),
            _ => (
                Code::TypeMismatch,
                format!(": its numbers are {}", names.join(", ")),
            ),
        }
    }

    /// The explicit generic arguments of a call of a function with
    /// `generics`: types in order, numbers by name.
    pub(crate) fn explicit_generics(
        &mut self,
        generics: &[DefId],
        explicit: &[TypeExpr],
        name: &str,
    ) -> HashMap<DefId, Ty> {
        let mut out = HashMap::new();
        let types: Vec<DefId> = (generics.iter().copied())
            .filter(|g| !self.is_num_param(*g))
            .collect();
        let mut next = 0;
        for w in explicit {
            match &w.kind {
                TypeKind::Num {
                    name: Some(n),
                    value,
                } => match generics.iter().find(|g| self.def_name(**g) == n.name) {
                    Some(&g) if self.is_num_param(g) => {
                        let v = self.num_arg(value, name, &n.name);
                        out.insert(g, v);
                    }
                    _ => {
                        let (code, named) = self.numbers_named(generics);
                        self.error(
                            n.span,
                            code,
                            format!("`{name}` has no number `{}`{named} (spec 2.9)", n.name),
                        );
                    }
                },
                TypeKind::Num { name: None, value } => {
                    let first = (generics.iter())
                        .find(|g| self.is_num_param(**g) && !out.contains_key(*g))
                        .map(|g| self.def_name(*g).to_string());
                    let v = self
                        .const_num(value)
                        .map_or("…".to_string(), |v| v.to_string());
                    let (code, message) = match first {
                        Some(p) => (
                            Code::Arguments,
                            format!("a number in a type has a name: write `{p}: {v}` (spec 2.9)"),
                        ),
                        None => (
                            Code::Arguments,
                            format!("`{name}` takes no numbers (spec 2.9)"),
                        ),
                    };
                    self.error(w.span, code, message);
                }
                _ => {
                    if let Some(&g) = types.get(next) {
                        let t = self.lower(w, None);
                        out.insert(g, t);
                    }
                    next += 1;
                }
            }
        }
        out
    }
}
