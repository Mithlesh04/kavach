// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `inout` parameters (spec 3.9, decision 0038): each argument for one is
//! a place the caller could assign to, and its variable appears nowhere
//! else in the call, so the function never sees two names for one value.

use crate::checker::{Checker, FnSig};
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashSet;

/// The places calls may change, each by its span.
#[derive(Clone, Debug, Default)]
pub struct InoutPlaces {
    /// The values `inout self` methods are called on: places the changed
    /// value goes back to (spec 2.5).
    pub receivers: HashSet<(u32, u32)>,
    /// Every `inout` argument, and the receivers.
    pub args: HashSet<(u32, u32)>,
    /// Those of calls written `try f(xs)`: when the call fails, `try`
    /// leaves the function, so nothing reads their old values, and none
    /// are kept (spec 3.9).
    pub unread_on_failure: HashSet<(u32, u32)>,
}

impl Checker<'_> {
    /// Takes what the check found of them, once it is done.
    pub(crate) fn inout_places(&mut self) -> InoutPlaces {
        InoutPlaces {
            receivers: std::mem::take(&mut self.inout_receivers),
            args: std::mem::take(&mut self.spawns.inout_args),
            unread_on_failure: std::mem::take(&mut self.spawns.unread_on_failure),
        }
    }

    /// Checks the `inout` arguments of a call with signature `sig`.
    pub(crate) fn check_inout_args(&mut self, sig: &FnSig, args: &[Arg]) {
        if !sig.params.iter().any(|p| p.inout) {
            return;
        }
        // The parameter each argument goes to: by position, then by name.
        let index = |i: usize, a: &Arg| match &a.name {
            Some(n) => sig.params.iter().position(|p| p.name == n.name),
            None => Some(i),
        };
        let mut roots: Vec<(usize, Option<DefId>)> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let Some(p) = index(i, a).and_then(|k| sig.params.get(k)) else {
                continue;
            };
            if !p.inout {
                continue;
            }
            let span = (a.value.span.start, a.value.span.end);
            self.spawns.inout_args.insert(span);
            match self.place_root(&a.value) {
                Ok(def) => {
                    self.check_captured_change(&a.value);
                    self.check_read_only_target(&a.value, "passed to an `inout` parameter");
                    self.check_frozen_target(
                        &a.value,
                        (Code::Arguments, "passed to an `inout` parameter"),
                        true,
                        false,
                    );
                    roots.push((i, def));
                    if p.secret {
                        self.flow_back(&a.value, &p.name);
                    }
                }
                Err((_, why)) if why.is_empty() => {}
                Err((code, why)) => self.error(
                    a.value.span,
                    code,
                    format!("`{}` is `inout`, so {why} (spec 3.9)", p.name),
                ),
            }
        }
        for (i, _) in &roots {
            for (_, other) in args.iter().enumerate().filter(|(j, _)| j != i) {
                self.check_arena_inout(&args[*i].value, &other.value);
            }
        }
        for (i, root) in &roots {
            for (j, other) in args.iter().enumerate() {
                // Two `inout` arguments naming one variable: one message,
                // at the later one.
                let pair_seen = j < *i && roots.iter().any(|(r, _)| *r == j);
                if j != *i && !pair_seen && self.names(&other.value, *root) {
                    let name = self.root_name(*root);
                    // `swap(xs[i], xs[j])`: two items of one list.
                    let items = [&args[*i].value, &other.value]
                        .iter()
                        .all(|a| matches!(a.kind, ExprKind::Index { .. }));
                    let hint = if items {
                        format!(": to swap two items, write `{name}.swap(i, j)` (spec 2.2)")
                    } else {
                        String::new()
                    };
                    self.error(
                        other.value.span,
                        Code::Arguments, format!("`{name}` is given as `inout` in this call, so it can't be another argument too (spec 3.9){hint}"),
                    );
                }
            }
        }
    }

    /// `try call`, passing its error on with `context`: the places the
    /// call may change are read by nothing once it has failed, as `try`
    /// leaves the function, whose variables end there, and whose own
    /// `inout` parameters don't go back (spec 3.9). Not one that
    /// `context`, worked out after the failure, reads.
    pub(crate) fn note_unread(&mut self, call: &Expr, context: Option<&Expr>) {
        self.unread_places(call, context, false);
    }

    /// The `inout` places of `call` whose variable `later` doesn't read;
    /// with `returns`, only a variable that ends with the function: its
    /// own `inout` parameters go back to its caller then.
    fn unread_places(&mut self, call: &Expr, later: Option<&Expr>, returns: bool) {
        let ExprKind::Call { callee, args, .. } = &call.kind else {
            return;
        };
        let receiver = match &callee.kind {
            ExprKind::Field { base, .. } => Some(&**base),
            _ => None,
        };
        for place in args.iter().map(|a| &a.value).chain(receiver) {
            let span = (place.span.start, place.span.end);
            if self.spawns.inout_args.contains(&span)
                && let Ok(root) = self.place_root(place)
                && !later.is_some_and(|c| self.names(c, root))
                && !(returns && root.is_none_or(|d| self.spawns.inout_params.contains(&d)))
            {
                self.spawns.unread_on_failure.insert(span);
            }
        }
    }

    /// `call catch e => { …; return … }`: as `note_unread`, when the
    /// handler always leaves the function (not the loop around it, whose
    /// next round could read the place) and doesn't read the place itself.
    pub(crate) fn note_unread_by(&mut self, call: &Expr, handler: &Expr) {
        let given = self.type_at(handler.type_span());
        if !given.is_some_and(|t| matches!(self.inf.shallow(&t), Ty::Never)) {
            return;
        }
        let (mut stays, mut returns) = (false, false);
        visit_exprs(handler, &mut |x| {
            stays |= matches!(x.kind, ExprKind::Break(_) | ExprKind::Continue(_));
            returns |= matches!(x.kind, ExprKind::Return(_));
        });
        if !stays {
            self.unread_places(call, Some(handler), returns);
        }
    }

    /// The variable at the root of place `e` (`count`, `user.age`,
    /// `scores[0]`), `None` for `self` in an `inout self` method (2.5), or
    /// why `e` isn't a place an `inout` parameter can take.
    pub(crate) fn place_root(&self, e: &Expr) -> Result<Option<DefId>, (Code, String)> {
        match &e.kind {
            ExprKind::Name(id) => {
                // A name not defined has its own message already: nothing
                // more is said (`String::new()`).
                let Some(&def) = self.res.uses.get(&id.span.start) else {
                    return Err((Code::UnknownName, String::new()));
                };
                match self.res.defs[def].kind {
                    DefKind::Local { mutable: true } => Ok(Some(def)),
                    DefKind::Local { mutable: false } => Err((Code::CannotChange, format!(
                        "`{}` must be able to change: declare it with `let`, not `const`",
                        id.name
                    ))),
                    _ => Err((Code::Arguments, format!(
                        "its argument must be a `let` variable, and `{}` is not one",
                        id.name
                    ))),
                }
            }
            // A dict's entry may be missing, so reading it gives an
            // optional: there is no place to write back to (spec 3.9).
            ExprKind::Index { base, .. } if self.is_dict(base) => Err((
                Code::Arguments,
                "a dict's entry can't be its argument, as it may be missing: change the dict itself, as `ages[k] = (ages[k] ?? 0) + 1`".into(),
            )),
            // A slice is a new value (spec 2.19).
            ExprKind::Index { index, .. } if matches!(index.kind, ExprKind::Part { .. }) => Err((
                Code::Arguments,
                "its argument must be a `let` variable, or a field or item of one, and a slice is a new list".into(),
            )),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.place_root(base),
            ExprKind::SelfValue if self.self_is_var() => Ok(None),
            ExprKind::SelfValue => Err((
                Code::CannotChange,
                "it would change `self`, which can't change: give it a copy, as `let out = self`, and return the copy, or mark the method `inout self`".into(),
            )),
            _ => Err((
                Code::Arguments,
                "its argument must be a `let` variable, or a field or item of one".into(),
            )),
        }
    }

    /// The name of a place's root: its variable's, or `self`.
    pub(crate) fn root_name(&self, root: Option<DefId>) -> String {
        root.map_or("self".into(), |d| self.res.defs[d].name.clone())
    }

    /// Whether `self` is a variable here: in an `inout self` method's
    /// body, outside its contracts (spec 2.5).
    pub(crate) fn self_is_var(&self) -> bool {
        !self.in_contract && self.ctx.as_ref().is_some_and(|c| c.self_inout)
    }

    /// Whether `e`'s checked type is a dict.
    fn is_dict(&self, e: &Expr) -> bool {
        let recorded = (self.expr_types.iter().rev()).find(|(sp, _)| *sp == e.span);
        recorded.is_some_and(|(_, t)| matches!(self.inf.resolve(t), crate::ty::Ty::Map(..)))
    }

    /// Whether `e` reads variable `def` anywhere, or `self` for `None`.
    pub(crate) fn names(&self, e: &Expr, def: Option<DefId>) -> bool {
        let mut found = false;
        let mut look = |x: &Expr| match (&x.kind, def) {
            (ExprKind::Name(id), Some(_)) if self.res.uses.get(&id.span.start) == def.as_ref() => {
                found = true;
            }
            (ExprKind::SelfValue, None) => found = true,
            _ => {}
        };
        visit_exprs(e, &mut look);
        found
    }
}

/// Calls `f` on `e` and every expression inside it (on a copy: the
/// visitor the AST has changes what it visits).
fn visit_exprs(e: &Expr, f: &mut impl FnMut(&Expr)) {
    use kavach_ast::visit::{VisitMut, walk_expr};
    struct V<'f, F: FnMut(&Expr)>(&'f mut F);
    impl<F: FnMut(&Expr)> VisitMut for V<'_, F> {
        fn expr(&mut self, e: &mut Expr) {
            (self.0)(e);
            walk_expr(self, e);
        }
    }
    V(f).expr(&mut e.clone());
}
