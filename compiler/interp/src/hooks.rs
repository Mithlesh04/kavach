// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): each call of a hook keeps its id in the call's
//! frame, where `site_id()` reads it.

use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{FnDecl, Span};
use kavach_checker::{Prim, SITE_STEP};

impl<'a> Interp<'a> {
    /// The id of the call of `f` at `span`, when `f` is a hook: its call's
    /// number, combined with the calling hook's id.
    pub(crate) fn hook_site(&self, f: &FnDecl, span: Span) -> Option<i64> {
        if !f.is_hook {
            return None;
        }
        let own = self
            .c
            .hook_sites
            .get(&(span.start, span.end))
            .copied()
            .unwrap_or(0);
        Some(match self.frames.last().and_then(|frame| frame.site) {
            Some(outer) => outer.wrapping_mul(SITE_STEP).wrapping_add(own),
            None => own,
        })
    }

    /// `site_id()`: the running hook's id.
    pub(crate) fn site_id(&self) -> Value<'a> {
        let site = self.frames.last().and_then(|frame| frame.site);
        Value::Int(site.unwrap_or(0).into(), Prim::Int)
    }
}
