// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A hook's key (spec 3.11): `use_label(name, key: k)`, the call's last
//! argument, an `Int` or a `String`. It is only for a hook's call, so a
//! hook can't have a parameter named `key`. `hooks.rs` lets a call with a
//! key be where a call without one can't.

use crate::checker::Checker;
use crate::decl_info::FnSig;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, File, Span};
use kavach_resolver::DefId;
use std::collections::HashMap;

impl Checker<'_> {
    /// The arguments of a call of function or method `def`, whose
    /// signature is `sig`, at `call` without its key: the last argument,
    /// when it is named `key` and `def` has no parameter of that name.
    /// Checks the key's type, and notes it for [`Checker::check_keys`].
    pub(crate) fn hook_key<'x>(
        &mut self,
        def: DefId,
        sig: Option<&FnSig>,
        args: &'x [Arg],
        call: Span,
    ) -> &'x [Arg] {
        let Some((last, rest)) = args.split_last() else {
            return args;
        };
        let Some(name) = last.name.as_ref().filter(|n| n.name == "key") else {
            return args;
        };
        if sig.is_some_and(|s| s.params.iter().any(|p| p.name == "key")) {
            return args;
        }
        let t = self.value(&last.value, None);
        let fits = match self.inf.resolve(&t) {
            Ty::Prim(Prim::Int | Prim::String) | Ty::Error | Ty::Never => true,
            // An integer literal.
            v @ Ty::Var(_) => self.inf.unify(&v, &Ty::Prim(Prim::Int)),
            _ => false,
        };
        if !fits {
            let shown = self.show(&t);
            self.error(
                last.value.span,
                Code::TypeMismatch,
                format!("a hook's key is an `Int` or a `String`, not `{shown}` (spec 3.11)"),
            );
        }
        self.hook_keys.push((def, name.span, call));
        rest
    }

    /// Refuses a key on a call of a function that isn't a hook, and a
    /// parameter named `key` on a hook, a function's or a method's (spec
    /// 3.11).
    pub(crate) fn check_keys<T>(&mut self, file: &File, hooks: &HashMap<DefId, T>) {
        for (def, at, call) in self.hook_keys.clone() {
            if !hooks.contains_key(&def) {
                // One mistake, one message: not its key's type too (13.6).
                (self.errors).retain(|e| {
                    !(e.message.starts_with("a hook's key is an `Int`")
                        && call.start <= e.span.start
                        && e.span.end <= call.end)
                });
                let name = self.res.defs[def].name.clone();
                self.error(at, Code::Arguments, format!("`{name}` isn't a hook, so its call takes no key: `key:` is only for a hook's call (spec 3.11)"));
            }
        }
        for f in crate::hook_callers::functions(file) {
            if !(self.decl.get(&f.name.span.start)).is_some_and(|d| hooks.contains_key(d)) {
                continue;
            }
            for p in f.params.iter().filter(|p| p.name.name == "key") {
                self.error(p.name.span, Code::WrongPlace, format!("`{}` is a hook, so it can't have a parameter named `key`: `key:` gives a hook's call its key (spec 3.11)", f.name.name));
            }
        }
    }
}
