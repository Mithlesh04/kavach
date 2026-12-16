// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dicts whose keys the compiler knows (spec 1.8, 2.2): a literal's, when
//! every key is known, and those of a variable set to one. A key that
//! isn't there gives `none`, so `d["tea"].unwrap()` always panics.

use super::{Holds, Known};
use crate::ty::Ty;
use kavach_ast::*;

/// The most keys kept.
const MOST: usize = 10_000;

impl Known<'_, '_> {
    /// The keys of dict `e`, each as it is written.
    pub(super) fn dict_keys(&self, e: &Expr) -> Option<Vec<String>> {
        match &e.kind {
            ExprKind::Map(entries) if entries.len() <= MOST => {
                entries.iter().map(|(k, _)| self.key(k)).collect()
            }
            ExprKind::Name(id) => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                match self.consts.get(d).or_else(|| self.lets.get(d))? {
                    Holds::Keys(keys) => Some(keys.clone()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// A known key, as it is written.
    fn key(&self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::Char(c) => Some(format!("{c:?}")),
            ExprKind::Bool(b) => Some(b.to_string()),
            _ => match self.value(e) {
                Some(n) => Some(n.to_string()),
                None => self.text(e).map(|t| format!("{t:?}")),
            },
        }
    }

    /// `d[k]` with a known `k` that isn't a key of dict `d`.
    pub(super) fn missing_key(&self, d: &Expr, k: &Expr) -> bool {
        let dict = self.types.get(&(d.span.start, d.span.end));
        matches!(dict, Some(Ty::Map(..)))
            && self
                .key(k)
                .is_some_and(|k| self.dict_keys(d).is_some_and(|keys| !keys.contains(&k)))
    }

    /// `d[k] = v` on a dict held in a `let`: `k` is one of its keys now,
    /// or its keys are known no more.
    pub(super) fn key_set(&mut self, target: &Expr) {
        let ExprKind::Index { base, index } = &target.kind else {
            return;
        };
        let ExprKind::Name(id) = &base.kind else {
            return;
        };
        let Some(d) = self.checker.res.uses.get(&id.span.start).copied() else {
            return;
        };
        let key = self.key(index);
        let Some(Holds::Keys(keys)) = self.lets.get_mut(&d) else {
            return;
        };
        match key {
            Some(k) if !keys.contains(&k) => keys.push(k),
            Some(_) => {}
            None => {
                self.lets.remove(&d);
            }
        }
    }
}
