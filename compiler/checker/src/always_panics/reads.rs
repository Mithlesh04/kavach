// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a part of a contract reads, and whether a call or a record gives
//! it (spec 7.7). A part that reads a list only for its length needs only
//! the length known, so `[a, b]` is enough for `xs.len() >= 3`.

use super::Known;
use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::*;
use std::collections::HashSet;

/// What the compiler knows of a value a contract may read.
#[derive(Clone, Debug)]
pub enum KnownArg {
    /// The value, as an expression of known values.
    Value(Expr),
    /// How many items a list has, not all of them known.
    Len(usize),
    /// The call leaves it to its default.
    Default,
    Unknown,
}

/// A part of a contract, between two `and`s.
#[derive(Clone, Debug)]
pub struct Part {
    /// Its place among the parts of all the `require`s or `invariant`s.
    pub place: usize,
    /// The names it reads: parameters or fields, and `self`.
    pub reads: HashSet<String>,
    /// Those it reads only for how many items they have.
    lengths: HashSet<String>,
}

impl Part {
    /// Whether everything it reads is known enough, by `known`.
    pub(super) fn known<'k>(&self, known: impl Fn(&str) -> Option<&'k KnownArg>) -> bool {
        self.reads.iter().all(|name| match known(name) {
            Some(KnownArg::Value(_) | KnownArg::Default) => true,
            Some(KnownArg::Len(_)) => self.lengths.contains(name),
            Some(KnownArg::Unknown) | None => false,
        })
    }
}

/// The parts of `contracts` joined with `and`, in order.
pub fn parts_of(contracts: &[Expr]) -> Vec<&Expr> {
    let mut out = Vec::new();
    for e in contracts {
        super::contracts::conjuncts(e, &mut out);
    }
    out
}

/// Each part of `contracts`, with what it reads of `names`. For a
/// record's `invariant`s `names` are its fields, and `self.f` reads `f`.
pub(super) fn parts(contracts: &[Expr], names: &[String], fields: bool) -> Vec<Part> {
    (parts_of(contracts).into_iter().enumerate())
        .map(|(place, e)| {
            let mut r = Reads {
                names,
                fields,
                whole: HashSet::new(),
                lengths: HashSet::new(),
            };
            r.expr(&mut e.clone());
            let lengths = &r.lengths - &r.whole;
            Part {
                place,
                reads: &r.whole | &lengths,
                lengths,
            }
        })
        .collect()
}

/// The names an expression reads. A lambda's own parameter of the same
/// name counts too, which only makes the set larger than it need be.
struct Reads<'n> {
    names: &'n [String],
    fields: bool,
    whole: HashSet<String>,
    lengths: HashSet<String>,
}

impl Reads<'_> {
    /// The name `e` is, when it is one that counts.
    fn name(&self, e: &Expr) -> Option<String> {
        let name = match &e.kind {
            ExprKind::Name(id) => &id.name,
            ExprKind::SelfValue => return Some("self".to_string()),
            ExprKind::Field { base, name, .. }
                if self.fields && matches!(base.kind, ExprKind::SelfValue) =>
            {
                &name.name
            }
            _ => return None,
        };
        self.names.contains(name).then(|| name.clone())
    }
}

impl VisitMut for Reads<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Call { callee, args, .. } = &e.kind
            && let ExprKind::Field { base, name, .. } = &callee.kind
            && args.is_empty()
            && matches!(name.name.as_str(), "len" | "is_empty")
            && let Some(list) = self.name(base).filter(|n| n != "self")
        {
            self.lengths.insert(list);
            return;
        }
        match self.name(e) {
            Some(name) => {
                self.whole.insert(name);
            }
            None => walk_expr(self, e),
        }
    }
}

impl Known<'_, '_> {
    /// What is known of `e`, an argument or a field's value.
    pub(super) fn known_part(&self, e: &Expr) -> KnownArg {
        match self.known_arg(e) {
            Some(v) => KnownArg::Value(v),
            None => match self.list_len(e).filter(|_| self.is_list(e)) {
                Some(n) => KnownArg::Len(n),
                None => KnownArg::Unknown,
            },
        }
    }
}
