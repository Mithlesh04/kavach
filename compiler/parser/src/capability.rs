// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `capability Email { … }` (spec 8.2): every method has a body, so the
//! capability is its own implementation, or none has.

use crate::parser::Parser;
use kavach_ast::{CapabilityDecl, Code, FnDecl, ItemKind};

impl Parser<'_> {
    pub(crate) fn capability_decl(&mut self) -> CapabilityDecl {
        self.bump();
        let name = self.ident("a capability name");
        let methods = self.methods(false);
        let decl = CapabilityDecl { name, methods };
        if decl.has_bodies() {
            self.check_bodies(&decl);
        }
        decl
    }

    /// What a capability's methods with bodies can't have.
    fn check_bodies(&mut self, decl: &CapabilityDecl) {
        let fns: Vec<&FnDecl> = (decl.methods.iter())
            .filter_map(|m| match &m.kind {
                ItemKind::Fn(f) => Some(f),
                _ => None,
            })
            .collect();
        let cap = &decl.name.name;
        let with = fns.iter().find(|f| f.body.is_some());
        let without = fns.iter().find(|f| f.body.is_none());
        if let (Some(with), Some(without)) = (with, without) {
            let (a, b) = (&with.name.name, &without.name.name);
            self.error(
                without.name.span,
                Code::Capability,
                format!("`{cap}.{a}` has a body and `{cap}.{b}` has none: write a body for every method of `{cap}`, or for none (spec 8.2)"),
            );
        }
        for f in fns.into_iter().filter(|f| f.body.is_some()) {
            let what = format!("`{cap}.{}`", f.name.name);
            if let Some(p) = f.params.iter().find(|p| p.name.name == "self") {
                self.error(
                    p.name.span,
                    Code::Capability,
                    format!("{what} has a body in its capability, so it takes no `self`: for a value with fields, write a type that implements `{cap}` (spec 8.2)"),
                );
            }
            // `kavach test` never runs the body, and another implementation
            // has its own contract.
            let contract = f.requires.iter().chain(&f.ensures).map(|c| c.span).next();
            if let Some(at) = contract.or(f.examples.first().map(|e| e.expr.span)) {
                self.error(
                    at,
                    Code::Contract,
                    format!("{what} is a capability's method, so it has no contract: `kavach test` never runs its body. Write the contract on a function that the body calls (spec 8.2)"),
                );
            }
        }
    }
}
