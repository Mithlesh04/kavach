// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls on textures in a `gpu fn`'s body: a fragment fn's `sample`,
//! `sample_dir` and `sample_compare`, each texture read one way (spec
//! 15.3); its list of textures, read only as `xs[i].sample(u, v)` and
//! `xs.len()`; and a kernel's `store`, its only use of its textures
//! (spec 15.7).

use crate::checker::Checker;
use crate::gpu_walk::Walk;
use kavach_ast::*;

impl Walk<'_> {
    /// Checks a call on a texture or on a fragment fn's list of them;
    /// `false` for any other call.
    pub(crate) fn texture_call(
        &mut self,
        c: &Checker<'_>,
        e: &Expr,
        callee: &Expr,
        args: &[Arg],
    ) -> bool {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        let texture = c.builtin_ty("Texture");
        let method = name.name.as_str();
        // `xs.len()` and `xs[i].sample(u, v)` of the list (spec 15.3).
        if method == "len" && args.is_empty() && self.is_texture_list(c, base) {
            return true;
        }
        if let ExprKind::Index { base: list, index } = &base.kind
            && self.is_texture_list(c, list)
        {
            if method != "sample" || args.len() != 2 || args.iter().any(|a| a.name.is_some()) {
                let why = "a fragment fn reads its list of textures only as `xs[i].sample(u, v)`, each texture's first layer, and `xs.len()` (spec 15.3)";
                self.errors.push((e.span, why.into()));
            }
            self.expr(c, index);
            args.iter().for_each(|a| self.expr(c, &a.value));
            return true;
        }
        if self.types.get(&(base.span.start, base.span.end)) != Some(&texture) {
            return false;
        }
        let ExprKind::Name(id) = &base.kind else {
            return false;
        };
        let kernel = (c.res.uses.get(&id.span.start)).is_some_and(|d| self.textures.contains(d));
        match method {
            // A kernel's texture, stored into (spec 15.7); `store`
            // anywhere else is the checker's error (`methods.rs`).
            "store" => {}
            "sample" | "sample_dir" | "sample_compare" if kernel => {
                let why = format!(
                    "`{}` is a kernel's texture, which it only stores into: a `gpu fragment fn` reads textures (spec 15.7)",
                    id.name
                );
                self.errors.push((e.span, why));
                return true;
            }
            // A fragment fn's texture, read, as a picture or as depths;
            // one texture is read one way (spec 15.3). `sample_dir` reads
            // a picture, as `sample` does.
            "sample" | "sample_dir" | "sample_compare" => {
                let kind = match method {
                    "sample_compare" => "sample_compare",
                    _ => "sample",
                };
                let how = self.read_as.entry(id.name.clone()).or_insert(kind.into());
                if how != kind {
                    let why = format!(
                        "`{}` is read with both `sample` and `sample_compare`: a texture is a picture or a canvas's depths, not both (spec 15.3)",
                        id.name
                    );
                    self.errors.push((e.span, why));
                }
            }
            _ => return false,
        }
        args.iter().for_each(|a| self.expr(c, &a.value));
        true
    }

    /// Whether `e` names the fragment fn's list of textures.
    fn is_texture_list(&self, c: &Checker<'_>, e: &Expr) -> bool {
        let ExprKind::Name(id) = &e.kind else {
            return false;
        };
        self.texture_list.is_some() && c.res.uses.get(&id.span.start) == self.texture_list.as_ref()
    }
}
