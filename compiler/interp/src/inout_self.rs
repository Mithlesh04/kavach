// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods that change `self` (spec 2.5, decision 0316): the value an
//! `inout self` method is called on comes in as an `inout` argument does
//! (3.9), and its last value goes back to the place it came from.

use crate::calls::Args;
use crate::interp::Interp;
use crate::places::Place;
use crate::value::{Eval, Value};
use kavach_ast::{Expr, Ident};

impl<'a> Interp<'a> {
    /// `cart.add(3)`, where `add` takes `inout self` and `place` is where
    /// `base`, the cart, is. The call holds the value alone while it
    /// runs, so a list in it changes in place (as `lend_inout`); one that
    /// can fail leaves the place as it was, unless nothing reads it then.
    pub(crate) fn call_inout_self(
        &mut self,
        call: &'a Expr,
        base: &'a Expr,
        name: &'a Ident,
        args: Args<'a>,
        place: Place<'a>,
    ) -> Eval<'a> {
        let span = call.span;
        let receiver = self.read_place(&place, base)?;
        let methods = match &receiver {
            Value::Record { def, .. } => self.methods.get(def),
            Value::Variant { union, .. } => self.methods.get(union),
            other => crate::collect::type_name(other).and_then(|t| self.ext_methods.get(t)),
        };
        let Some(f) = methods.and_then(|m| m.get(name.name.as_str())).copied() else {
            return Err(self.panic(format!("no method `{}` here", name.name), span));
        };
        // A `Drop` value stays where it is, so its old value drops after
        // the call (6.1), as an `inout` argument's does (`shells.rs`).
        let at = (base.span.start, base.span.end);
        let lend = f.errors.is_none() || self.c.unread_on_failure.contains(&at);
        if lend && let Some(left) = self.left_behind(base, &receiver) {
            // No invariant sees the empty place (spec 7.3).
            self.emptying = true;
            let emptied = self.store(&place, left, span);
            self.emptying = false;
            emptied?;
        }
        self.method_generics(f, call);
        let value = self.call_fn(f, Some(receiver), args, span)?;
        let at = self.inout_out.iter().position(|(n, _, _)| *n == "self");
        if let Some(at) = at {
            let (_, _, changed) = self.inout_out.remove(at);
            let floor = self.hold_waiting();
            let stored = self.store(&place, changed, span);
            self.replaced(floor, stored, span)?;
        }
        Ok(value)
    }
}
