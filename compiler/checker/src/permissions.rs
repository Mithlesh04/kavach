// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What an agent's `can`, `limit` and `approve` name (spec 8.3): a
//! capability, or one method of it. A name nothing has is an error: a
//! misspelt `limit` would hold no call back.

use crate::checker::Checker;
use kavach_ast::{AgentMember, Code, Path, Span};
use std::collections::HashSet;

/// The parts of the built-in capabilities that have some; the others are
/// named whole.
const PARTS: [(&str, &[&str]); 3] = [
    ("Ai", &["ask", "count"]),
    ("Fs", &["read", "write"]),
    ("System", &["critical"]),
];

impl Checker<'_> {
    /// Reports each path that names no method, once for one place.
    pub(crate) fn check_permissions(&mut self, members: &[AgentMember]) {
        let mut told: HashSet<(u32, u32)> = HashSet::new();
        for m in members {
            let paths = match m {
                AgentMember::Can(paths) => &paths[..],
                AgentMember::Limit { target, .. } | AgentMember::Approve { target, .. } => {
                    std::slice::from_ref(target)
                }
                _ => continue,
            };
            for p in paths {
                if let Some((span, why)) = self.no_permission(p)
                    && told.insert((span.start, span.end))
                {
                    self.error(span, Code::Capability, why);
                }
            }
        }
    }

    /// Where and why `p` names no permission, when it doesn't.
    pub(crate) fn no_permission(&self, p: &Path) -> Option<(Span, String)> {
        // Not known: the resolver said so.
        self.res.uses.get(&p.segments[0].span.start)?;
        let (cap, at, has) = match self.res.cap_in_path(&p.segments) {
            Some((def, at)) => {
                let methods = self.methods.get(&def);
                let mut names: Vec<&str> = (methods.iter())
                    .flat_map(|m| m.keys().map(String::as_str))
                    .collect();
                names.sort_unstable();
                (self.res.cap_key(def), at, names)
            }
            None => {
                let name = &p.segments[0].name;
                let parts = PARTS.iter().find(|(cap, _)| cap == name);
                (
                    name.clone(),
                    0,
                    parts.map_or(Vec::new(), |(_, p)| p.to_vec()),
                )
            }
        };
        let rest = &p.segments[at + 1..];
        let method = rest.first()?;
        if has.contains(&method.name.as_str()) {
            let extra = rest.get(1)?;
            let why = format!(
                "`{cap}.{}` is a whole permission: nothing follows it (spec 8.3)",
                method.name
            );
            return Some((extra.span, why));
        }
        let names: Vec<String> = has.iter().map(|n| format!("`{cap}.{n}`")).collect();
        let instead = match names.is_empty() {
            true => format!("write `{cap}`"),
            false => format!("write {}, or `{cap}` for all of it", names.join(", ")),
        };
        let why = format!(
            "`{cap}` has no `{}` to permit: {instead} (spec 8.3)",
            method.name
        );
        Some((method.span, why))
    }
}
