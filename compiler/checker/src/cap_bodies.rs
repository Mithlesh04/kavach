// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the bodies of a capability's methods use (spec 8.2). A call of
//! `Email.send` needs `Email.send`, whatever its body uses, and the body
//! uses what its `uses` lists, as an implementation's method does. So
//! while capabilities are checked (`capabilities.rs`), such a method is
//! two functions: itself, which its callers are charged for, and its
//! body, with an id past every definition's.

use crate::capabilities::{FnInfo, NeedAt};
use crate::checker::Checker;
use kavach_ast::{File, ItemKind};
use kavach_resolver::DefId;
use std::collections::HashMap;

impl Checker<'_> {
    /// Gives each body an entry of its own in `infos` and `needs`: the
    /// method and the body of each.
    pub(crate) fn split_bodies<'f>(
        &self,
        file: &'f File,
        infos: &mut HashMap<DefId, FnInfo<'f>>,
        needs: &mut HashMap<DefId, Vec<NeedAt>>,
    ) -> Vec<(DefId, DefId)> {
        let mut bodies = Vec::new();
        for item in &file.items {
            let ItemKind::Capability(c) = &item.kind else {
                continue;
            };
            for m in &c.methods {
                let ItemKind::Fn(f) = &m.kind else { continue };
                let (Some(_), Some(&def)) = (&f.body, self.decl.get(&f.name.span.start)) else {
                    continue;
                };
                let body = self.res.defs.len() + def;
                let listed = (f.uses.iter())
                    .map(|p| {
                        let names: Vec<&str> = p.segments.iter().map(|s| s.name.as_str()).collect();
                        names.join(".")
                    })
                    .collect();
                let info = FnInfo {
                    decl: f,
                    is_pub: true,
                    declared: Some(listed),
                    agent: None,
                    iface: None,
                    defaults: self.defaults_at(f.name.span.start),
                };
                infos.insert(body, info);
                if let Some(used) = needs.remove(&def) {
                    needs.insert(body, used);
                }
                bodies.push((def, body));
            }
        }
        bodies
    }

    /// What each method of `bodies` is shown to use is what its body uses
    /// (`kavach audit`, `kavach query uses`).
    pub(crate) fn join_bodies(&mut self, bodies: &[(DefId, DefId)]) {
        for (def, body) in bodies {
            self.reads_clock.remove(body);
            if let Some(uses) = self.fn_uses.remove(body) {
                self.fn_uses.insert(*def, uses);
            }
        }
    }
}
