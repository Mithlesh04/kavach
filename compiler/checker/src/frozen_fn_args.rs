// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A function given to a method of a value frozen all the way down gets
//! the items frozen (spec 2.20). One whose parameter is written as a
//! plain type, `(o: Order) => …` or a named `fn keep(o: Order)`, takes
//! them only when it only reads that parameter, as any function given a
//! frozen value does: checked once every body is known.

use crate::checker::{Checker, FnSig};
use crate::frozen::{shown, unfreeze_of};
use crate::frozen_reads::{Memo, Target, Types, body_reads, only_reads};
use crate::ty::Ty;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

/// A function given frozen items where its parameter is written as a
/// plain type.
#[derive(Clone, Debug)]
pub(crate) struct GivenFn {
    span: Span,
    fun: Fun,
    /// What is frozen, and what goes where.
    said: String,
    fix: String,
}

#[derive(Clone, Debug)]
enum Fun {
    /// A function of the program and the parameter's place.
    Named(DefId, usize),
    /// A lambda: its parameter, the parameter's name and the body.
    Lambda(DefId, String, Expr),
    /// Any other function value, whose body the compiler doesn't know.
    Unknown,
}

impl Checker<'_> {
    /// The arguments `args` of built-in method `method` of `base`, its
    /// parameters `params` as the call checked them: notes each function
    /// given frozen items where its parameter is written as a plain type.
    pub(crate) fn note_fns_given_items(
        &mut self,
        base: &Expr,
        method: &str,
        args: &[Arg],
        params: &[(String, Ty, bool)],
    ) {
        if !self.frozen_receiver(base) {
            return;
        }
        let sealed = matches!(
            self.type_at(base.type_span())
                .map(|t| self.inf.shallow_keep(&t)),
            Some(Ty::Frozen(_, _, Some(_)))
        );
        let (whose, copy) = match shown(base).as_str() {
            "this value" => (
                "this value".to_string(),
                "a copy made with `unfreeze()`".to_string(),
            ),
            name => (format!("`{name}`"), unfreeze_of(name, sealed)),
        };
        let said = format!(
            "the items of {whose} are frozen, so a function given to `{method}` takes one where a plain type is written only when it only reads that parameter"
        );
        let fix = format!("make the parameter a `Frozen<…>`, or call `{method}` on {copy}");
        let mut next = 0;
        for a in args {
            let want = match &a.name {
                Some(n) => params.iter().find(|p| p.0 == n.name),
                None => {
                    next += 1;
                    params.get(next - 1)
                }
            };
            let (Some((_, want, _)), Some(got)) = (want, self.type_at(a.value.type_span())) else {
                continue;
            };
            let (Ty::Fn(wants, ..), Ty::Fn(gots, ..)) =
                (self.inf.shallow_keep(want), self.inf.shallow_keep(&got))
            else {
                continue;
            };
            for (j, (w, g)) in wants.iter().zip(&gots).enumerate() {
                let frozen = matches!(self.inf.shallow_keep(w), Ty::Frozen(..));
                let plain = !matches!(
                    self.inf.shallow_keep(g),
                    Ty::Frozen(..) | Ty::Var(_) | Ty::Error
                );
                if !(frozen && plain) {
                    continue;
                }
                let Some(fun) = self.given_fun(&a.value, j) else {
                    continue;
                };
                self.frozen.given.push(GivenFn {
                    span: a.value.span,
                    fun,
                    said: said.clone(),
                    fix: fix.clone(),
                });
            }
        }
    }

    /// As `note_fns_given_items`, for a method added with `extend<T> [T]`
    /// (spec 2.5) with signature `sig`.
    pub(crate) fn note_ext_fns_given_items(
        &mut self,
        base: &Expr,
        method: &str,
        args: &[Arg],
        sig: &FnSig,
    ) {
        let params: Vec<_> = (sig.params.iter())
            .map(|p| (p.name.clone(), p.ty.clone(), p.has_default))
            .collect();
        self.note_fns_given_items(base, method, args, &params);
    }

    /// The function `f` is, taking a frozen item as its parameter `j`;
    /// `None` for a built-in function, which only reads.
    fn given_fun(&self, f: &Expr, j: usize) -> Option<Fun> {
        Some(match &f.kind {
            ExprKind::Lambda { params, body } => {
                let p = params.get(j)?;
                let def = *self.decl.get(&p.name.span.start)?;
                Fun::Lambda(def, p.name.name.clone(), (**body).clone())
            }
            ExprKind::Name(id) => match self.res.uses.get(&id.span.start) {
                Some(&d) if self.res.defs[d].kind == DefKind::Fn => Fun::Named(d, j),
                Some(&d) if self.res.defs[d].kind == DefKind::Builtin => return None,
                _ => Fun::Unknown,
            },
            _ => Fun::Unknown,
        })
    }

    /// Every function noted by `note_fns_given_items`: an error unless it
    /// only reads the parameter that takes the item.
    pub(crate) fn check_given_fns(
        &mut self,
        fns: &HashMap<DefId, &FnDecl>,
        types: &Types,
        memo: &mut Memo,
    ) {
        for g in std::mem::take(&mut self.frozen.given) {
            let found = match g.fun {
                Fun::Named(def, j) => only_reads(self, fns, types, memo, def, Some(j))
                    .map_err(|(c, why)| (c, format!("`{}` {why}", self.res.defs[def].name))),
                Fun::Lambda(param, name, body) => {
                    let target = Target::Param(param);
                    body_reads(self, fns, types, memo, &body, target, name)
                        .map_err(|(c, why)| (c, format!("this lambda {why}")))
                }
                Fun::Unknown => Err((
                    Code::TypeMismatch,
                    "the compiler can't tell what this function does with it".to_string(),
                )),
            };
            if let Err((code, why)) = found {
                let code = match code {
                    Code::UnknownName => Code::UnknownName,
                    _ => Code::TypeMismatch,
                };
                let message = format!("{}, and {why}: {} (spec 2.20)", g.said, g.fix);
                self.error(g.span, code, message);
            }
        }
    }
}
