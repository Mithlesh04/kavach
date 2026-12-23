// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Methods that change `self` (spec 2.5, decision 0316): the value an
//! `inout self` method is called on is a place, as an `inout` argument is
//! (spec 3.9), and an interface can't list such a method yet.

use crate::checker::{Checker, FnSig};
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    /// `cart.add(3)`, where `add` takes `inout self`: `base` must be a
    /// place that no argument names again. Its span is kept, so the
    /// interpreter and lowering give the changed value back to it.
    pub(crate) fn check_inout_receiver(
        &mut self,
        sig: &FnSig,
        base: &Expr,
        args: &[Arg],
        method: &str,
    ) {
        if !sig.self_inout {
            return;
        }
        self.debug_change(|| {
            let what = crate::frozen::who(&crate::frozen::shown(base));
            format!("changes {what} with `{method}`")
        });
        // `x?.add(3)` runs on `?`, a copy of what is inside (spec 2.7).
        if matches!(&base.whole().kind, ExprKind::Name(id) if id.name == "?") {
            let message = format!(
                "`?.{method}(…)` would change a copy of the value inside, not the value itself, as `{method}` takes `inout self` (spec 2.5): test first, as `if x != none {{ x.{method}(…) }}`"
            );
            return self.error(base.span, Code::WrongPlace, message);
        }
        if self.in_contract {
            let message = format!(
                "a contract can't call `{method}`, which changes the value it is called on: contracts must be pure (spec 7.5)"
            );
            return self.error(base.span, Code::Contract, message);
        }
        let root = match self.place_root(base) {
            Ok(root) => root,
            Err((_, why)) if why.is_empty() => return,
            Err((code, why)) => {
                let why = why.replacen("its argument", "the value it is called on", 1);
                let message = format!("`{method}` takes `inout self`, so {why} (spec 2.5)");
                return self.error(base.span, code, message);
            }
        };
        let span = (base.span.start, base.span.end);
        self.spawns.inout_args.insert(span);
        self.inout_receivers.insert(span);
        self.check_captured_change(base);
        self.check_read_only_target(base, &format!("changed by `{method}`"));
        let how = format!("changed by `{method}`");
        self.check_frozen_target(base, (Code::Arguments, &how), true, false);
        if let Some(other) = args.iter().find(|a| self.names(&a.value, root)) {
            let name = self.root_name(root);
            let message = format!(
                "`{method}` changes `{name}`, the value it is called on, so `{name}` can't be an argument of the call too (spec 2.5, 3.9)"
            );
            self.error(other.value.span, Code::Arguments, message);
        }
    }

    /// An interface method that takes `inout self` (`method` of
    /// `interface`), not allowed yet (spec 2.5).
    pub(crate) fn refuse_inout_self_in_interface(&mut self, f: &FnDecl, interface: &str) {
        if f.self_inout() {
            let message = format!(
                "`{interface}.{}` can't take `inout self` yet: an interface's methods take `self` (spec 2.5)",
                f.name.name
            );
            self.error(f.params[0].name.span, Code::WrongPlace, message);
        }
    }
}
