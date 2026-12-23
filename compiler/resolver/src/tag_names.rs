// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A tag's name (spec 1.16): it names a function, so variables and
//! modules of that name are skipped. In `for p in prices { <p>{p}</p> }`
//! the tag is the function `p` and `{p}` the price. Spec 1.15's one
//! meaning in a scope has this one exception.

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::{Code, Ident};

impl Resolver {
    /// Whether `ident` is a tag's name.
    pub(crate) fn is_tag_name(&self, ident: &Ident) -> bool {
        self.tag_names.binary_search(&ident.span.start).is_ok()
    }

    /// Resolves a tag's name to the nearest function of that name.
    pub(crate) fn use_tag(&mut self, ident: &Ident) {
        if ident.name.is_empty() {
            return;
        }
        let function = |d: &usize| {
            matches!(
                self.res.defs[*d].kind,
                DefKind::Fn | DefKind::Import | DefKind::Builtin
            )
        };
        let found =
            (self.scopes.iter().rev()).find_map(|s| s.get(&ident.name).copied().filter(function));
        match found {
            Some(id) => {
                self.res.uses.insert(ident.span.start, id);
            }
            None if self.lookup(&ident.name).is_some() => {
                let name = &ident.name;
                let message = format!(
                    "no function `{name}` is in scope here: a tag calls a function, never a variable or a module (spec 1.16)"
                );
                self.error(ident.span, Code::UnknownName, message);
            }
            None => self.unknown(ident, "is not defined"),
        }
    }
}
