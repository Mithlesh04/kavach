// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): each call of a hook keeps its id in the call's
//! frame, where `site_id()` reads it. A call with a key (`key: k`, its
//! last argument) has the id joined with the key.

use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{FnDecl, Span};
use kavach_checker::{Prim, SITE_STEP};

impl<'a> Interp<'a> {
    /// The id of the call of `f` at `span`, when `f` is a hook: its call's
    /// number, combined with the calling hook's id, then joined with the
    /// key, which it takes out of `args`.
    pub(crate) fn hook_site(
        &self,
        f: &FnDecl,
        span: Span,
        args: &mut Vec<(Option<&str>, Value<'a>)>,
    ) -> Option<i64> {
        if !f.is_hook {
            return None;
        }
        let own = self
            .c
            .hook_sites
            .get(&(span.start, span.end))
            .copied()
            .unwrap_or(0);
        let id = match self.frames.last().and_then(|frame| frame.site) {
            Some(outer) => outer.wrapping_mul(SITE_STEP).wrapping_add(own),
            None => own,
        };
        // The checker allows a hook no parameter named `key`.
        if !matches!(args.last(), Some((Some("key"), _))) {
            return Some(id);
        }
        let mut bytes = id.to_le_bytes().to_vec();
        match args.pop() {
            Some((_, Value::Str(s))) => bytes.extend_from_slice(s.as_bytes()),
            Some((_, Value::Int(n, _))) => bytes.extend_from_slice(&(n as i64).to_le_bytes()),
            _ => {}
        }
        Some(kavach_runtime_core::files::xxhash64(&bytes) as i64)
    }

    /// `site_id()`: the running hook's id.
    pub(crate) fn site_id(&self) -> Value<'a> {
        let site = self.frames.last().and_then(|frame| frame.site);
        Value::Int(site.unwrap_or(0).into(), Prim::Int)
    }
}
