// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Giving a call the only holder of the variables it changes: `inout`
//! arguments and the value an `inout self` method is called on.

use crate::lower::Lowerer;
use kavach_ast as ast;
use kavach_kir::ir::{self, ExprKind as K};

impl<'a> Lowerer<'a> {
    /// An `inout` argument that is a variable, of a call that can't fail,
    /// or the variable an `inout self` method is called on: it is given
    /// its new value right after the call, so the call takes the value
    /// instead of sharing it, and a record changes in place there rather
    /// than being copied first (Sakshi's S11). Not when another argument
    /// reads the same variable.
    pub(crate) fn hand_over_inout(
        &self,
        call: &mut ir::Expr,
        receiver: Option<&'a ast::Expr>,
        inout: &[(usize, &'a str)],
        args: &'a [ast::Arg],
        offset: usize,
    ) {
        let (K::Call(_, values) | K::CallValue(_, values)) = &mut call.kind else {
            return;
        };
        if let Some(place) = receiver
            && self.only_reader(place, args)
        {
            take(&mut values[0]);
        }
        let positional: Vec<&ast::Arg> = args.iter().filter(|a| a.name.is_none()).collect();
        for (pos, name) in inout {
            let named = args
                .iter()
                .find(|a| a.name.as_ref().is_some_and(|n| n.name == *name));
            let Some(arg) = named.or_else(|| positional.get(*pos).copied()) else {
                continue;
            };
            if self.only_reader(&arg.value, args)
                && let Some(v) = values.get_mut(pos + offset)
            {
                take(v);
            }
        }
    }

    /// Whether `place` is a variable, or `self` in an `inout self` method,
    /// that no other argument of its call reads.
    fn only_reader(&self, place: &ast::Expr, args: &[ast::Arg]) -> bool {
        // A `Drop` value stays with the caller while the call runs, so its
        // old value drops after it (spec 6.1).
        let ty = self.c.expr_types.get(&place.type_key());
        if ty.is_none_or(|t| self.may_hold_drop(t)) {
            return false;
        }
        let others = || args.iter().filter(|a| !std::ptr::eq(&a.value, place));
        match &place.kind {
            ast::ExprKind::Name(id) => {
                let uses = &self.c.resolution.uses;
                let Some(def) = uses.get(&id.span.start) else {
                    return false;
                };
                !others().any(|a| {
                    let mut text = a.value.span.start..a.value.span.end;
                    text.any(|at| uses.get(&at) == Some(def))
                })
            }
            // Any `self` in an argument's text, even one in a string.
            ast::ExprKind::SelfValue => !others().any(|a| self.text(a.value.span).contains("self")),
            _ => false,
        }
    }
}

/// Reads the variable `v` reads for the last time.
fn take(v: &mut ir::Expr) {
    if let K::Local(l) = v.kind
        && v.ty.is_ref()
    {
        v.kind = K::Move(l);
    }
}
