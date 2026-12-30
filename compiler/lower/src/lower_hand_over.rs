// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Giving a call the only holder of the variables it changes: `inout`
//! arguments and the value an `inout self` method is called on.

use crate::lower::{Lowered, Lowerer};
use crate::lower_concat::is_variable;
use crate::lower_inout::argument;
use kavach_ast as ast;
use kavach_kir::ir::{self, ExprKind as K, Stmt};

impl<'a> Lowerer<'a> {
    /// An `inout` argument that is a variable, or the variable an `inout self` method is called on: it is given
    /// its new value right after the call, so the call takes the value
    /// instead of sharing it, and a record changes in place there rather
    /// than being copied first (Sakshi's S11). Not when another argument
    /// reads the same variable, nor when the call `fails`, can fail, and
    /// something may read the old value then.
    pub(crate) fn hand_over_inout(
        &self,
        call: &mut ir::Expr,
        fails: bool,
        receiver: Option<&'a ast::Expr>,
        inout: &[(usize, &'a str)],
        args: &'a [ast::Arg],
        offset: usize,
    ) {
        let (K::Call(_, values) | K::CallValue(_, values)) = &mut call.kind else {
            return;
        };
        if let Some(place) = receiver
            && self.unread(place, fails)
            && self.only_reader(place, args)
        {
            take(&mut values[0]);
        }
        for (pos, name) in inout {
            let Some(arg) = argument(args, *pos, name) else {
                continue;
            };
            if self.unread(&arg.value, fails)
                && self.only_reader(&arg.value, args)
                && let Some(v) = values.get_mut(pos + offset)
            {
                take(v);
            }
        }
    }

    /// Whether nothing reads the old value of `place`, an `inout` one of a
    /// call that `fails` or can't, once the call has begun.
    pub(crate) fn unread(&self, place: &ast::Expr, fails: bool) -> bool {
        let at = (place.span.start, place.span.end);
        !fails || self.c.unread_on_failure.contains(&at)
    }

    /// `game.log.add(x)`, `add` taking `inout self`, or `add(game.items, x)`:
    /// each of `places`, with where it is among the call's values, is
    /// emptied while the call runs, so the log has one holder and changes
    /// where it is, as `change_in_place` does for a push. The call's values
    /// are worked out into locals first, in their order. Not when a panic
    /// would let a `drop` see the empty place.
    pub(crate) fn empty_places(
        &mut self,
        places: &[(usize, &'a ast::Expr)],
        call: &mut ir::Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let line = call.line;
        let (K::Call(_, values) | K::CallValue(_, values)) = &mut call.kind else {
            return Ok(());
        };
        let mut emptied = Vec::new();
        for (k, place) in places {
            let value = &values[*k];
            if value.ty.is_ref() && self.can_empty(place, value) {
                emptied.push((*place, value.ty));
            }
        }
        if emptied.is_empty() {
            return Ok(());
        }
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
        for (place, ty) in emptied {
            let empty = self.at(K::Int(0), ty, line);
            // No invariant sees the empty place: the value is put back after.
            self.emptying = true;
            let done = self.assign_path(place, empty);
            self.emptying = false;
            out.push(done?);
        }
        Ok(())
    }

    /// Whether `place`, whose value is `value`, is a field or item that
    /// `empty_places` can empty.
    fn can_empty(&self, place: &'a ast::Expr, value: &ir::Expr) -> bool {
        if is_variable(place) || !self.simple_path(place) || self.holds_drop(place.whole()) {
            return false;
        }
        // An item kept flat in its list has no place to empty, and a key
        // held in a local is known only inside the receiver's value.
        let item = match &place.kind {
            ast::ExprKind::Index { base, .. } => self.item_object(base, value),
            _ => true,
        };
        let at = (place.span.start, place.span.end);
        item && self.inout_keys.get(&at).is_none_or(|k| k.is_empty())
    }

    /// Whether variable `root` may hold a `Drop` value, which stays with
    /// the caller while a call runs, so it drops after it (spec 6.1).
    fn holds_drop(&self, root: &ast::Expr) -> bool {
        let ty = self.c.expr_types.get(&root.type_key());
        ty.is_none_or(|t| self.may_hold_drop(t))
    }

    /// Whether `place` is a variable, or `self` in an `inout self` method,
    /// that no other argument of its call reads.
    fn only_reader(&self, place: &ast::Expr, args: &[ast::Arg]) -> bool {
        if self.holds_drop(place) {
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
