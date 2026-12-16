// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Capabilities whose methods have bodies (spec 8.2): an agent started
//! without an implementation of one runs the bodies, through the same
//! guard as any implementation (`agents.rs`). Under `kavach test` a body
//! never runs.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{AgentDecl, AgentMember, FnDecl, ItemKind};
use std::collections::HashMap;

impl<'a> Interp<'a> {
    /// The capabilities agent `decl` can use that are their own
    /// implementation, each as an empty record of the capability itself,
    /// which no code can make.
    pub(crate) fn own_impls(&self, decl: &AgentDecl) -> HashMap<String, Value<'a>> {
        let mut out = HashMap::new();
        for m in &decl.members {
            let AgentMember::Can(paths) = m else { continue };
            for p in paths {
                let first = &p.segments[0];
                let Some(&def) = self.c.resolution.uses.get(&first.span.start) else {
                    continue;
                };
                if (self.capabilities.get(&def)).is_some_and(|c| c.has_bodies()) {
                    let own = Value::Record {
                        def,
                        name: first.name.as_str().into(),
                        fields: Vec::new(),
                        args: Default::default(),
                        life: None,
                    };
                    out.insert(first.name.clone(), own);
                }
            }
        }
        out
    }

    /// Whether `implementation` is the capability's own (`own_impls`).
    pub(crate) fn is_own_impl(&self, implementation: &Value<'a>) -> bool {
        matches!(implementation, Value::Record { def, .. } if self.capabilities.contains_key(def))
    }

    /// The answer of `call` (`Email.send`) in place of its body, under
    /// `kavach test` (`no_changes`, set for its whole run, in tasks and
    /// `drop`s too): a fake one in a generated case (11.5), and in a
    /// `test` block or an example a refusal that says what to do (11.8).
    pub(crate) fn own_body_in_test(&mut self, decl: &'a FnDecl, call: &str) -> Eval<'a> {
        if self.testing {
            return self.fake(decl);
        }
        let cap = call.split('.').next().unwrap_or(call);
        Err(self.denied(decl, &kavach_runtime_core::agents::no_own_body_in_test(cap)))
    }

    /// Each body of the program's own capabilities, for the report of
    /// `kavach test` (spec 11.2): nothing there runs or checks it.
    pub(crate) fn own_bodies(&self) -> Vec<String> {
        let mut out = Vec::new();
        for item in self.c.own_items() {
            let ItemKind::Capability(c) = &item.kind else {
                continue;
            };
            for m in &c.methods {
                if let ItemKind::Fn(f) = &m.kind
                    && f.body.is_some()
                {
                    let name = format!("{}.{}", c.name.name, f.name.name);
                    out.push(format!(
                        "{name}: a capability's own body, which never runs in a test (8.2)"
                    ));
                }
            }
        }
        out
    }
}
