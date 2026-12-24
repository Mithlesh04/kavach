// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Capabilities known by their declaration (spec 8.1, 11.8): two modules
//! may each declare a `Payments`, so the checker, the interpreter and
//! native code name a capability by its key. The key is its name, or,
//! when another module declares one of the same name, its module's name
//! and its own, `pay.Payments`, as code and messages write it.

use crate::{DefId, DefKind, Resolution};
use kavach_ast::Ident;
use std::collections::HashMap;

impl Resolution {
    /// The key of capability `def`: `Payments`, or `pay.Payments` when
    /// another module declares a `Payments` too.
    pub fn cap_key(&self, def: DefId) -> String {
        let shared = self.cap_keys.get_or_init(|| self.shared_cap_keys());
        (shared.get(&def).cloned()).unwrap_or_else(|| self.defs[def].name.clone())
    }

    /// The keys of the capabilities whose name another module's has too:
    /// the last part of the module's name, or all of it when that is
    /// shared as well (`a.pay` and `b.pay`).
    fn shared_cap_keys(&self) -> HashMap<DefId, String> {
        let mut by_name: HashMap<&str, Vec<DefId>> = HashMap::new();
        for (id, d) in self.defs.iter().enumerate() {
            if d.kind == DefKind::Capability && d.span.is_some() {
                by_name.entry(&d.name).or_default().push(id);
            }
        }
        let module = |id: DefId| {
            let at = self.defs[id].span.map_or(0, |s| s.start);
            self.modules
                .get(self.module_at(at))
                .map_or("", |m| m.name.as_str())
        };
        let last = |m: &str| m.rsplit('.').next().unwrap_or(m).to_string();
        let mut out = HashMap::new();
        for (name, ids) in by_name.into_iter().filter(|(_, ids)| ids.len() > 1) {
            for &id in &ids {
                let short = last(module(id));
                let clash = (ids.iter()).any(|&o| o != id && last(module(o)) == short);
                let m = if clash { module(id).to_string() } else { short };
                out.insert(id, format!("{m}.{name}"));
            }
        }
        out
    }

    /// The capability a `uses` or `can` path names, and its place in the
    /// path: `Payments.refund` has `Payments` at 0, `pay.Payments` at 1.
    pub fn cap_in_path(&self, segments: &[Ident]) -> Option<(DefId, usize)> {
        let cap_at = |i: usize| {
            let d = *self.uses.get(&segments.get(i)?.span.start)?;
            (self.defs[d].kind == DefKind::Capability).then_some((d, i))
        };
        cap_at(0).or_else(|| {
            let first = *self.uses.get(&segments.first()?.span.start)?;
            self.module_defs.get(&first).and_then(|_| cap_at(1))
        })
    }

    /// A `uses` or `can` path by the key of the capability it names, with
    /// what follows it: `pay.Payments.refund`; a built-in capability as
    /// written, `Fs.read`.
    pub fn cap_path_key(&self, segments: &[Ident]) -> String {
        let (mut parts, rest) = match self.cap_in_path(segments) {
            Some((d, i)) => (vec![self.cap_key(d)], &segments[i + 1..]),
            None => (Vec::new(), segments),
        };
        parts.extend(rest.iter().map(|s| s.name.clone()));
        parts.join(".")
    }

    /// The key of the capability a test's `with` gives (spec 11.8):
    /// `Payments` for `with Payments.refund = …`, `pay.Payments` for
    /// `with pay.Payments = …` when `shop` has a `Payments` too; a
    /// built-in one by its name, `Fs`.
    pub fn with_key(&self, with: &Ident) -> String {
        let cap = crate::with_parts(with).capability;
        match self.uses.get(&cap.span.start) {
            Some(&d) if self.defs[d].kind == DefKind::Capability => self.cap_key(d),
            _ => cap.name,
        }
    }
}

/// The capability part of key `cap`, without its method: `pay.Payments`
/// of `pay.Payments.refund`, `Fs` of `Fs.read`.
pub fn cap_whole(cap: &str) -> &str {
    let mut end = 0;
    for part in cap.split('.') {
        end += part.len();
        if part.starts_with(|c: char| c.is_ascii_uppercase()) {
            break;
        }
        end += 1;
    }
    &cap[..end.min(cap.len())]
}

/// Key `cap` without its module: `Payments.refund` of
/// `pay.Payments.refund`.
pub fn cap_plain(cap: &str) -> &str {
    let module = cap_whole(cap)
        .rsplit_once('.')
        .map_or(0, |(m, _)| m.len() + 1);
    &cap[module..]
}

#[cfg(test)]
mod tests {
    use super::{cap_plain, cap_whole};

    #[test]
    fn parts_of_keys() {
        for (key, whole, plain) in [
            ("Payments", "Payments", "Payments"),
            ("Payments.refund", "Payments", "Payments.refund"),
            ("pay.Payments", "pay.Payments", "Payments"),
            ("pay.Payments.refund", "pay.Payments", "Payments.refund"),
            ("a.pay.Payments.refund", "a.pay.Payments", "Payments.refund"),
            ("System.critical.read", "System", "System.critical.read"),
            ("pay", "pay", "pay"),
        ] {
            assert_eq!(cap_whole(key), whole, "{key}");
            assert_eq!(cap_plain(key), plain, "{key}");
        }
    }
}
