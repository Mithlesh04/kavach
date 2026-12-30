// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Giving a call the only holder of the variables it changes: `inout`
//! arguments and the value an `inout self` method is called on.

use crate::lower::{Lowered, Lowerer};
use crate::lower_concat::is_variable;
use kavach_ast as ast;
use kavach_kir::ir::{self, ExprKind as K, Stmt};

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

    /// `game.log.add(x)`, `add` taking `inout self`: the place is emptied
    /// while the call runs, so the log has one holder and changes where it
    /// is, as `change_in_place` does for a push. The call's values are
    /// worked out into locals first, in their order. Not when a panic
    /// would let a `drop` see the empty place.
    pub(crate) fn empty_receiver(
        &mut self,
        place: &'a ast::Expr,
        args: &[ast::Arg],
        call: &mut ir::Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let root = place.whole();
        if is_variable(place) || !self.simple_path(place) || !self.only_reader(root, args) {
            return Ok(());
        }
        let (K::Call(_, values) | K::CallValue(_, values)) = &mut call.kind else {
            return Ok(());
        };
        // An item kept flat in its list has no place to empty, and a key
        // held in a local is known only inside the receiver's value.
        let item = match &place.kind {
            ast::ExprKind::Index { base, .. } => self.item_object(base, &values[0]),
            _ => true,
        };
        let at = (place.span.start, place.span.end);
        let held = self.inout_keys.get(&at).is_some_and(|k| !k.is_empty());
        if !values[0].ty.is_ref() || !item || held {
            return Ok(());
        }
        let line = call.line;
        for v in values.iter_mut() {
            let ty = v.ty;
            let held = self.new_local(ty);
            let kind = if ty.is_ref() {
                K::Move(held)
            } else {
                K::Local(held)
            };
            let value = std::mem::replace(v, ir::Expr { kind, ty, line });
            out.push(Stmt::Let(held, value));
        }
        let empty = self.at(K::Int(0), values[0].ty, line);
        // No invariant sees the empty place: the value is put back after.
        self.emptying = true;
        let emptied = self.assign_path(place, empty);
        self.emptying = false;
        out.push(emptied?);
        Ok(())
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

/// Reads the variable `v` reads for the last time, if it is one that
/// holds an object.
pub(crate) fn take(v: &mut ir::Expr) -> bool {
    if let K::Local(l) = v.kind
        && v.ty.is_ref()
    {
        v.kind = K::Move(l);
        return true;
    }
    false
}
