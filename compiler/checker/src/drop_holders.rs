// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which values may be or hold a value of a type that implements `Drop`
//! (spec 6.1), worked out once for the whole program. An `inout` argument
//! that can't hold one is lent to the call, so it changes in place there;
//! one that may stays with the caller, where its old value drops.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{LambdaParam, Span};
use kavach_resolver::{DefId, DefKind};
use std::collections::{HashMap, HashSet};

/// What the checker notes on its way, as a function value's type doesn't
/// say what it keeps, nor `Error` which error it holds.
#[derive(Default)]
pub(crate) struct Noted {
    /// Each lambda, its parameters with its body, and the type of `self`
    /// where it is made.
    lambdas: Vec<(Span, Option<Ty>)>,
    /// The type of each value given to `fail`.
    failed: Vec<Ty>,
}

/// The types whose values may be or hold a `Drop` value.
#[derive(Clone, Debug, Default)]
pub struct DropHolders {
    /// Records, unions, interfaces and capabilities, whatever their type
    /// arguments are, and every agent. Empty when nothing implements `Drop`.
    types: HashSet<DefId>,
    /// Whether any lambda keeps one: then every function value may.
    pub functions: bool,
    /// Whether any error is or holds one: then every `Error` may.
    errors: bool,
}

impl DropHolders {
    /// Whether a value of type `t` may be or hold a `Drop` value, where
    /// `param` says it for a type parameter.
    pub fn may_hold(&self, t: &Ty, param: &dyn Fn(DefId) -> bool) -> bool {
        let any = |ts: &[Ty]| ts.iter().any(|t| self.may_hold(t, param));
        match t {
            _ if self.types.is_empty() => false,
            Ty::Prim(_) | Ty::Unit | Ty::Never | Ty::Error | Ty::Num(_) => false,
            Ty::List(x) | Ty::Optional(x) | Ty::Set(x) | Ty::Range(x) => self.may_hold(x, param),
            Ty::Sized(x, ..) | Ty::Frozen(x, ..) | Ty::Variants(x, ..) => self.may_hold(x, param),
            Ty::Map(a, b) | Ty::Result(a, b) => self.may_hold(a, param) || self.may_hold(b, param),
            Ty::Tuple(ts) | Ty::Union(ts) => any(ts),
            Ty::Anon(fields, _) => fields.iter().any(|(_, t)| self.may_hold(t, param)),
            Ty::Adt(def, args) => self.holds(*def) || any(args),
            Ty::Fn(..) => self.functions,
            Ty::Builtin("Error", _) => self.errors,
            // Its type doesn't say what it reads its items from.
            Ty::Builtin("Stream", _) => true,
            Ty::Builtin(_, args) => any(args),
            Ty::Param(def) => param(*def),
            Ty::Var(_) => true,
        }
    }

    /// Whether a value of type `def` may hold one in a field whose type
    /// isn't one of its type arguments.
    pub fn holds(&self, def: DefId) -> bool {
        self.types.contains(&def)
    }
}

impl Checker<'_> {
    /// Notes a lambda about to be checked.
    pub(crate) fn note_lambda(&mut self, params: &[LambdaParam], body: Span) {
        let start = params.first().map_or(body.start, |p| p.name.span.start);
        let own = self.ctx.as_ref().and_then(|c| c.self_ty.clone());
        self.drop_notes.lambdas.push((Span { start, ..body }, own));
        self.lambdas.push(body);
    }

    /// Notes that a value of type `t` is an error.
    pub(crate) fn note_failed(&mut self, t: &Ty) {
        self.drop_notes.failed.push(t.clone());
    }

    /// The types that may hold a `Drop` value, in the program `src`, given
    /// every `fields` type by its record or variant: grown from those that
    /// implement it until nothing more is found.
    pub(crate) fn drop_holders(
        &self,
        src: &str,
        fields: &HashMap<(DefId, String), Ty>,
    ) -> DropHolders {
        let mut found = DropHolders {
            types: self.drop_types.clone(),
            ..DropHolders::default()
        };
        if found.types.is_empty() {
            return found;
        }
        let defs = &self.res.defs;
        found.types.extend(
            (defs.iter().enumerate())
                .filter(|(_, d)| d.kind == DefKind::Agent)
                .map(|(id, _)| id),
        );
        let kept: Option<Vec<Ty>> = self.types_lambdas_keep(src);
        let failed: Vec<Ty> = (self.drop_notes.failed.iter())
            .map(|t| self.defaulted(t))
            .collect();
        loop {
            let before = (found.types.len(), found.functions, found.errors);
            for ((owner, _), t) in fields {
                let def = match defs[*owner].kind {
                    DefKind::Variant { of } => of,
                    _ => *owner,
                };
                // A type parameter's value is in the type's arguments.
                if !found.holds(def) && found.may_hold(t, &|_| false) {
                    found.types.insert(def);
                }
            }
            // An interface's value is one of a type that implements it. A
            // generic one may be made with any type.
            for (def, interfaces) in &self.implements {
                let generic = (self.types.get(def)).is_some_and(|t| !t.generics.is_empty());
                if generic || found.holds(*def) {
                    found.types.extend(interfaces);
                }
            }
            let any = |ts: &[Ty]| ts.iter().any(|t| found.may_hold(t, &|_| true));
            let functions = kept.as_deref().is_none_or(any);
            let errors = any(&failed);
            (found.functions, found.errors) = (functions, errors);
            if before == (found.types.len(), functions, errors) {
                return found;
            }
        }
    }

    /// The type of everything a lambda keeps: the variables it reads that
    /// were made outside it (spec 3.3), and `self` when it names it. `None`
    /// when the type of one isn't known.
    fn types_lambdas_keep(&self, src: &str) -> Option<Vec<Ty>> {
        let mut kept: HashSet<DefId> = HashSet::new();
        let mut types = Vec::new();
        for (l, own) in &self.drop_notes.lambdas {
            let inside = |at: &u32| l.start <= *at && *at < l.end;
            let read = (l.start..l.end).filter_map(|at| self.res.uses.get(&at));
            kept.extend(read.copied().filter(|d| {
                let def = &self.res.defs[*d];
                matches!(def.kind, DefKind::Local { .. } | DefKind::Param)
                    && !def.span.is_some_and(|s| inside(&s.start))
            }));
            let own = own.as_ref().filter(|_| mentions_self(l.text(src)));
            types.extend(own.map(|t| self.defaulted(t)));
        }
        for d in kept {
            types.push(self.defaulted(self.locals.get(&d)?));
        }
        Some(types)
    }
}

/// Whether a lambda or a task whose text is `text` keeps `self`: it has
/// the word in it, not inside a longer name.
pub fn mentions_self(text: &str) -> bool {
    text.match_indices("self").any(|(i, _)| {
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !word(text[..i].chars().next_back()) && !word(text[i + 4..].chars().next())
    })
}
