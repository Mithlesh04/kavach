// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Interface bounds at a call (spec 2.9): `show<T: Describe>(x)` needs
//! the type given for `T` to implement `Describe`. A type parameter
//! meets the bound when its own bounds include it; a type not known yet
//! is checked once it is known, after the bodies (split from `calls.rs`).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Span};
use kavach_resolver::DefId;
use std::collections::HashSet;

impl Checker<'_> {
    /// Checks that `t`, given at a call for a type parameter with the
    /// interface `bounds`, implements each. A type not known yet waits
    /// for `iface_bounds_later`.
    pub(crate) fn iface_bounds(&mut self, bounds: &[DefId], t: &Ty, span: Span) {
        if bounds.is_empty() {
            return;
        }
        if let Ty::Var(_) = self.inf.resolve(t) {
            self.iface_checks.push((bounds.to_vec(), t.clone(), span));
            return;
        }
        self.iface_bounds_now(bounds, t, span);
    }

    /// Notes the interface bounds of a generic type's parameter `def`,
    /// written as `g` (spec 2.9), so they are checked where the type is
    /// made or written, and its methods may use them.
    pub(crate) fn note_type_bounds(&mut self, g: &kavach_ast::GenericParam, def: DefId) {
        if g.is_number() {
            return;
        }
        let bounds = (g.bounds.iter())
            .filter_map(|b| match self.lower(b, None) {
                Ty::Adt(d, _) => Some(d),
                _ => None,
            })
            .collect();
        self.bounds.insert(def, bounds);
    }

    /// A generic type's parameter `g`, given `t` where a value is made or
    /// a static function called: its number, operator and interface
    /// bounds (spec 2.9).
    pub(crate) fn check_type_bounds(&mut self, g: DefId, t: &Ty, span: Span) {
        self.check_number_bound(g, t, span);
        let bounds = self.bounds.get(&g).cloned().unwrap_or_default();
        self.iface_bounds(&bounds, t, span);
    }

    /// The bounds noted while their type was not known, now the bodies
    /// have said what it is, and those of each generic type written with
    /// its arguments.
    pub(crate) fn iface_bounds_later(&mut self) {
        self.written_bounds_now();
        for (bounds, t, span) in std::mem::take(&mut self.iface_checks) {
            // A literal with no type of its own is an `Int` or a `Float`.
            let t = match self.inf.resolve(&t) {
                Ty::Var(v) => match self.inf.kind(v).own() {
                    Some(p) => Ty::Prim(p),
                    // Still unknown: a message elsewhere says so.
                    None => continue,
                },
                t => t,
            };
            self.iface_bounds_now(&bounds, &t, span);
        }
        // `==` on a `T` asks, as a bound does, that no function is inside.
        self.check_compared_params();
        // Nor does a `T` that a function fails with hold a `none`.
        self.optional_error_args();
    }

    /// `def`, written with more type arguments than it takes (spec 2.9).
    pub(crate) fn too_many_types(&mut self, def: DefId, given: usize, span: Span) {
        let takes = match self.generic_list(def).len() {
            n if given <= n => return,
            0 => "no type arguments".to_string(),
            1 => "1 type argument, not more".to_string(),
            n => format!("{n} type arguments, not more"),
        };
        let name = self.def_name(def).to_string();
        let message = format!("`{name}` takes {takes} (spec 2.9)");
        self.error_once(span, Code::Arguments, message);
    }

    /// An error in a written type, once: a bound is read with its function's
    /// signature and again with its body.
    pub(crate) fn error_once(&mut self, span: Span, code: Code, message: String) {
        let told = |e: &kavach_resolver::Diagnostic| e.span == span && e.message == message;
        if !self.errors.iter().any(told) {
            self.error(span, code, message);
        }
    }

    /// The bounds of each generic type written with its arguments so far:
    /// interface, number and operator ones (`Sorted<String>` with
    /// `T: Number` is an error). Signatures are collected first, so a
    /// type parameter missing a bound is reported at its signature.
    pub(crate) fn written_bounds_now(&mut self) {
        let mut seen = HashSet::new();
        for (def, args, span, value) in std::mem::take(&mut self.written_bounds) {
            // A lambda's body may be checked twice: one message.
            if !seen.insert((def, span.start, span.end)) {
                continue;
            }
            let generics = self.types.get(&def).map(|t| t.generics.clone());
            let generics = generics.unwrap_or_default();
            // `Task<Int>` where `Task` is the file's own plain record.
            self.too_many_types(def, args.len(), span);
            let given = generics.iter().copied().zip(args.iter().cloned()).collect();
            self.types_given.push((def, given, span, value));
            for (g, t) in generics.iter().zip(args) {
                let bounds = self.bounds.get(g).cloned().unwrap_or_default();
                self.iface_bounds_now(&bounds, &t, span);
                // A parameter a method's `where` bounds has that bound
                // only in the method, which is over by now (2.9).
                let wheres = |p: DefId| (self.wheres.values().flatten()).any(|(q, _)| *q == p);
                if matches!(self.inf.resolve(&t), Ty::Param(p) if wheres(p)) {
                    continue;
                }
                let before = self.errors.len();
                self.number_bound_now(*g, &t, span);
                self.op_bounds_now(*g, &t, span);
                if let Some(v) = value {
                    self.drop_repeats(before, v);
                }
            }
        }
    }

    /// Drops the errors before `before` inside `value` that say again
    /// what one after it says: a value made where a written type is
    /// expected takes the type's arguments, and so its broken bound.
    fn drop_repeats(&mut self, before: usize, value: Span) {
        let new: Vec<String> = (self.errors[before..].iter())
            .map(|e| e.message.clone())
            .collect();
        let mut i = 0;
        self.errors.retain(|e| {
            i += 1;
            let inside = e.span.start >= value.start && e.span.end <= value.end;
            i > before || !inside || !new.contains(&e.message)
        });
    }

    fn iface_bounds_now(&mut self, bounds: &[DefId], t: &Ty, span: Span) {
        let ty = self.inf.resolve(t);
        let has: Option<HashSet<DefId>> = match &ty {
            Ty::Adt(def, _) => self.implements.get(def).cloned(),
            Ty::Prim(p) => self.ext_implements.get(p.name()).cloned(),
            // A type parameter has the bounds it was declared with.
            Ty::Param(p) => match self.bounds.get(p) {
                Some(b) => Some(b.iter().copied().collect()),
                None => return,
            },
            Ty::Var(_) | Ty::Error | Ty::Never => return,
            _ => None,
        };
        let missing: Vec<_> = bounds
            .iter()
            .filter(|b| !has.as_ref().is_some_and(|s| s.contains(b)))
            .copied()
            .collect();
        for b in missing {
            // A type parameter missing a bound: one message, not one at
            // each use.
            if let Ty::Param(p) = &ty
                && !self.params_told.insert((*p, b))
            {
                continue;
            }
            let i = self.def_name(b).to_string();
            let (t, fix) = match &ty {
                Ty::Adt(def, _) => {
                    let t = self.def_name(*def).to_string();
                    let fix = format!(": write `type {t}: {i}` or `extend {t}: {i}`");
                    (t, fix)
                }
                // `log.info("order placed")`: events are records (14.12).
                Ty::Prim(_) if i == "LogEvent" => (
                    self.show(&ty),
                    ": log events are records, so a log line can be searched by its fields. Declare one, as `type OrderPlaced: LogEvent { order_id: Int }`, and log that: `log.info(OrderPlaced(order_id: 7))` (spec 14.12)".to_string(),
                ),
                Ty::Prim(_) => (
                    self.show(&ty),
                    format!(": write `extend {}: {i}`", self.show(&ty)),
                ),
                Ty::Param(_) => {
                    let t = self.show(&ty);
                    let fix = format!(": write `{t}: {i}` where `{t}` is declared (spec 2.9)");
                    (t, fix)
                }
                _ => (self.show(&ty), String::new()),
            };
            let message = format!("`{t}` does not implement `{i}`{fix}");
            // A lambda's body may be checked twice: one message.
            if !self
                .errors
                .iter()
                .any(|e| e.span == span && e.message == message)
            {
                self.error(span, Code::TypeMismatch, message);
            }
        }
    }
}
