// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods called on a secret (spec 8.7): in the method, `self` is the
//! secret, so it may go nowhere a secret may not, but back as the
//! result, which is a secret where the method is called. A method that
//! lets it go elsewhere is fine on other values, so the error is at the
//! call on a secret.

use crate::checker::{Checker, FnSig};
use crate::secret_flow::{Reach, made_of};
use crate::ty::Ty;
use kavach_ast::{Expr, Field, Span};
use kavach_resolver::{DefId, DefKind};
use std::collections::HashSet;

/// A call of a method of the program: the method, what it is called on
/// (as `Flow::gets` keeps a value), and its name for messages.
pub(crate) struct SelfCall {
    method: DefId,
    now: bool,
    from: Vec<DefId>,
    /// The name of the secret it is called on.
    receiver: String,
    span: Span,
    name: String,
}

pub(crate) type Gets = [(DefId, bool, Vec<DefId>)];

impl Checker<'_> {
    /// Notes a call of method `sig` on `base`. The standard library's
    /// methods are trusted, as the built-in ones are.
    pub(crate) fn note_self_call(&mut self, sig: &FnSig, base: &Expr, span: Span, name: &str) {
        let Some(method) = sig.def else { return };
        let hits = self.secrets_in(base);
        let (Some(first), Some(at)) = (hits.first(), self.res.defs[method].span) else {
            return;
        };
        let module = &self.res.modules[self.res.module_at(at.start)].name;
        if module.starts_with("std.") {
            return;
        }
        let (now, from) = made_of(&hits);
        self.secret_flow.self_calls.push(SelfCall {
            method,
            now,
            from,
            receiver: first.name.clone(),
            span,
            name: name.to_string(),
        });
    }

    /// A `secret` field's value is dropped while it is a secret: its
    /// type's `drop` (spec 6.1) runs on it, as any method called on it.
    pub(crate) fn note_secret_drop(&mut self, field: &Field, ty: &Ty) {
        let mut held = Vec::new();
        crate::mismatch::adts(&self.inf.resolve(ty), &mut held);
        for def in held {
            let drop = self.methods.get(&def).and_then(|ms| ms.get("drop"));
            let Some(method) = drop
                .and_then(|s| s.def)
                .filter(|_| self.drop_types.contains(&def))
            else {
                continue;
            };
            self.secret_flow.self_calls.push(SelfCall {
                method,
                now: true,
                from: Vec::new(),
                receiver: field.name.name.clone(),
                span: field.name.span,
                name: "drop".to_string(),
            });
        }
    }

    /// The errors of the methods called on a secret that let it go where
    /// no secret may, and the methods called on one.
    pub(crate) fn method_secrets(
        &mut self,
        gets: &Gets,
        reaches: &[Reach],
        calls: &[SelfCall],
    ) -> (Vec<(Span, String)>, HashSet<DefId>) {
        let (mut told, mut on) = (Vec::new(), HashSet::new());
        for c in calls {
            if !c.now && !c.from.iter().any(|d| self.secret_defs.contains(d)) {
                continue;
            }
            on.insert(c.method);
            let mut held = HashSet::new();
            if let Some(why) = self.lets_go(c.method, gets, reaches, calls, &mut held) {
                told.push((
                    c.span,
                    format!(
                        "`{}` is secret, so `{}` can't be called on it, as inside it {why}",
                        c.receiver, c.name
                    ),
                ));
            }
        }
        (told, on)
    }

    /// What holds a secret when the methods and parameters in `held` do:
    /// the variables made from them, and the methods called on those.
    pub(crate) fn secrets_held(
        &self,
        mut held: HashSet<DefId>,
        gets: &Gets,
        calls: &[SelfCall],
    ) -> HashSet<DefId> {
        loop {
            let before = held.len();
            for (def, _, from) in gets {
                if from.iter().any(|d| held.contains(d)) {
                    held.insert(*def);
                }
            }
            for c in calls {
                if c.from.iter().any(|d| held.contains(d)) {
                    held.insert(c.method);
                }
            }
            let methods: Vec<DefId> = held.iter().copied().collect();
            held.extend(methods.into_iter().flat_map(|m| self.written_for(m)));
            if held.len() == before {
                return held;
            }
        }
    }

    /// Why `method` can't have a secret as its `self`: the message of the
    /// first place it lets it go, in it or in a method it calls on it.
    /// `held`: what holds `self`, or a part of it, in those seen so far.
    fn lets_go(
        &self,
        method: DefId,
        gets: &Gets,
        reaches: &[Reach],
        calls: &[SelfCall],
        held: &mut HashSet<DefId>,
    ) -> Option<String> {
        if !held.insert(method) {
            return None;
        }
        loop {
            let before = held.len();
            for (def, _, from) in gets {
                if from.iter().any(|d| held.contains(d)) {
                    held.insert(*def);
                }
            }
            if held.len() == before {
                break;
            }
        }
        let here = reaches
            .iter()
            .find(|r| !r.gives_back && held.contains(&r.def) && !self.secret_defs.contains(&r.def));
        if let Some(r) = here {
            return Some(r.message.clone());
        }
        let mut next: Vec<DefId> = (calls.iter())
            .filter(|c| c.from.iter().any(|d| held.contains(d)))
            .map(|c| c.method)
            .collect();
        next.extend(self.written_for(method));
        (next.into_iter()).find_map(|m| self.lets_go(m, gets, reaches, calls, held))
    }

    /// The methods that implement `method`, when it is an interface's: a
    /// call through the interface runs one of them (spec 2.15).
    fn written_for(&self, method: DefId) -> Vec<DefId> {
        let own = self.methods.iter().find_map(|(iface, ms)| {
            let interface = self.res.defs[*iface].kind == DefKind::Interface;
            let found = ms.iter().find(|(_, s)| s.def == Some(method));
            found.filter(|_| interface).map(|(n, _)| (*iface, n))
        });
        let Some((iface, name)) = own else {
            return Vec::new();
        };
        let types = (self.implements.iter())
            .filter(|(_, ifaces)| ifaces.contains(&iface))
            .filter_map(|(d, _)| self.methods.get(d));
        let built_in = (self.ext_implements.iter())
            .filter(|(_, ifaces)| ifaces.contains(&iface))
            .filter_map(|(t, _)| self.ext_methods.get(t));
        (types.chain(built_in))
            .filter_map(|ms| ms.get(name)?.def)
            .collect()
    }
}
