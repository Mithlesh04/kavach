// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Built-in methods from the catalog (decision 0168,
//! `kavach_kir::catalog`): a signature written once, in the op lists,
//! made into types for one receiver.

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_kir::catalog::{self, Tpl};

impl Checker<'_> {
    /// Built-in `name` of `recv` from the catalog, with a new type for
    /// each letter of its signature the receiver doesn't settle.
    pub(crate) fn catalog_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let (head, args) = match recv {
            Ty::Prim(p) => (p.name(), Vec::new()),
            Ty::List(t) => ("List", vec![(**t).clone()]),
            Ty::Map(k, v) => ("Map", vec![(**k).clone(), (**v).clone()]),
            Ty::Set(t) => ("Set", vec![(**t).clone()]),
            Ty::Optional(t) => ("Optional", vec![(**t).clone()]),
            Ty::Builtin(n, args) => (*n, args.clone()),
            _ => return None,
        };
        let b = catalog::builtin(head, name)?;
        let fresh: Vec<Ty> = (0..b.fresh).map(|_| self.fresh()).collect();
        let ty = |t: &Tpl| self.tpl(t, &args, &fresh);
        Some(MethodSig {
            params: b.params.iter().map(ty).collect(),
            ret: ty(&b.ret),
            named: b.named.iter().map(|(n, t)| (*n, ty(t))).collect(),
        })
    }

    /// `t` with the receiver's type arguments `args` and the call's new
    /// types `fresh` put in.
    fn tpl(&self, t: &Tpl, args: &[Ty], fresh: &[Ty]) -> Ty {
        let b = |t: &Tpl| Box::new(self.tpl(t, args, fresh));
        let all = |ts: &[Tpl]| ts.iter().map(|t| self.tpl(t, args, fresh)).collect();
        match t {
            Tpl::Named(n, ts) => {
                let mut ts: Vec<Ty> = all(ts);
                if let Some(p) = Prim::from_name(n) {
                    return Ty::Prim(p);
                }
                if *n == "Set" {
                    return Ty::Set(Box::new(ts.pop().unwrap_or(Ty::Error)));
                }
                if crate::ty::builtin_name(n) == *n {
                    return Ty::Builtin(n, ts);
                }
                // A type of a standard library module written in Kavach.
                match self.res.std_type(n) {
                    Some(def) => Ty::Adt(def, ts),
                    None => Ty::Error,
                }
            }
            Tpl::Arg(i) => args.get(*i).cloned().unwrap_or(Ty::Error),
            Tpl::Fresh(i) => fresh[*i].clone(),
            Tpl::List(t) => Ty::List(b(t)),
            Tpl::Map(k, v) => Ty::Map(b(k), b(v)),
            Tpl::Optional(t) => Ty::Optional(b(t)),
            Tpl::Tuple(ts) => Ty::Tuple(all(ts)),
            Tpl::Fn(ps, r) => Ty::Fn(all(ps), b(r), None),
            Tpl::Fails(t, e) => Ty::Result(b(t), b(e)),
            Tpl::Unit => Ty::Unit,
        }
    }
}
