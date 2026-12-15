// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Records made from known values that break an `invariant` (spec 7.3,
//! 7.7): `Account(balance: -5)`, `a with { balance: -5 }` and `a.balance =
//! -5`. Whatever the invariant calls, the interpreter works it out once
//! the program is checked (`kavach_interp::check_literals`), as it does a
//! standard function's `require`: the checker picks the invariants whose
//! fields are all known. A record made under `try` or `catch` fails with
//! an `InvariantError` instead, so it isn't one.

use super::{Known, KnownCall};
use crate::ty::Ty;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// What the interpreter checks once the program is checked.
#[derive(Clone, Debug)]
pub enum KnownCheck {
    Call(KnownCall),
    Make(KnownMake),
}

/// A record made or changed with known fields.
#[derive(Clone, Debug)]
pub struct KnownMake {
    /// The whole expression or statement, where the error goes.
    pub span: Span,
    pub record: DefId,
    /// The known fields, by name.
    pub fields: Vec<(String, Expr)>,
    /// The invariants that read only those, by their place in the type,
    /// with the fields each reads.
    pub invariants: Vec<(usize, HashSet<String>)>,
}

/// A record with an `invariant`.
pub(super) struct Record {
    /// Its fields in order, with their defaults.
    fields: Vec<(String, Option<Expr>)>,
    /// The fields each invariant reads; `None` for one that reads `self`.
    reads: Vec<Option<HashSet<String>>>,
}

/// The records with an `invariant`, by definition.
pub(super) fn records(k: &Known<'_, '_>, file: &File) -> HashMap<DefId, Record> {
    let mut out = HashMap::new();
    for item in &file.items {
        let ItemKind::Type(t) = &item.kind else {
            continue;
        };
        let (TypeBody::Record(r), Some(d)) = (&t.body, k.checker.decl.get(&t.name.span.start))
        else {
            continue;
        };
        if r.invariants.is_empty() {
            continue;
        }
        let fields: Vec<_> = (r.fields.iter())
            .map(|f| (f.name.name.clone(), f.default.clone()))
            .collect();
        let reads = |inv: &Expr| {
            let mut names = HashSet::new();
            super::std_contracts::names(inv, &mut names);
            let whole = names.contains("self");
            names.retain(|n| fields.iter().any(|(f, _)| f == n));
            (!whole).then_some(names)
        };
        let reads = r.invariants.iter().map(reads).collect();
        out.insert(*d, Record { fields, reads });
    }
    out
}

impl Known<'_, '_> {
    /// `T(a: 1, b: 2)`: `T`'s invariants with the values given, and the
    /// defaults of the fields left out.
    pub(super) fn record_made(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let ExprKind::Name(t) = &callee.kind else {
            return;
        };
        let Some(&d) = self.checker.res.uses.get(&t.span.start) else {
            return;
        };
        let Some(r) = self.records.get(&d) else {
            return;
        };
        let mut given = HashMap::new();
        for (i, a) in args.iter().enumerate() {
            let name = match &a.name {
                Some(n) => Some(n.name.clone()),
                None => r.fields.get(i).map(|f| f.0.clone()),
            };
            given.extend(name.map(|n| (n, &a.value)));
        }
        let mut known = Vec::new();
        for (name, default) in &r.fields {
            let value = given.get(name).copied().or(default.as_ref());
            if let Some(v) = value.and_then(|v| self.known_arg(v)) {
                known.push((name.clone(), v));
            }
        }
        self.check_record(e.span, d, known);
    }

    /// `x with { f: v }` and `x.f = v`: the invariants that read only the
    /// fields set.
    pub(super) fn record_changed(&mut self, span: Span, x: &Expr, set: &[(Ident, Expr)]) {
        let Some(Ty::Adt(d, _)) = self.types.get(&(x.span.start, x.span.end)) else {
            return;
        };
        let d = *d;
        let known = (set.iter())
            .filter_map(|(name, v)| Some((name.name.clone(), self.known_arg(v)?)))
            .collect();
        self.check_record(span, d, known);
    }

    fn check_record(&mut self, span: Span, record: DefId, fields: Vec<(String, Expr)>) {
        let Some(r) = self.records.get(&record) else {
            return;
        };
        // Under `try` or `catch` it fails instead.
        if matches!(
            self.types.get(&(span.start, span.end)),
            Some(Ty::Result(..))
        ) {
            return;
        }
        let known = |n: &String| fields.iter().any(|(f, _)| f == n);
        let invariants: Vec<_> = (r.reads.iter().enumerate())
            .filter_map(|(i, reads)| Some((i, reads.as_ref()?.clone())))
            .filter(|(_, names)| !names.is_empty() && names.iter().all(known))
            .collect();
        if invariants.is_empty() {
            return;
        }
        self.known_calls.push(KnownCheck::Make(KnownMake {
            span,
            record,
            fields,
            invariants,
        }));
    }
}
