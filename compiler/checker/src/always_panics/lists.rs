// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists whose length the compiler knows (spec 1.8, 2.2): an index or a
//! position outside one always panics, and so does an item added to a
//! full one. A position below 0 does whatever the list's length.

use super::{Holds, Known};
use crate::ty::{Prim, SizeKind, Ty};
use kavach_ast::*;
use num_bigint::{BigInt, Sign};

impl Known<'_, '_> {
    /// How many items list `e` has: a literal's, or a variable's set to
    /// one and changed only in ways that are counted (`list_changed`).
    pub(super) fn list_len(&self, e: &Expr) -> Option<usize> {
        match &e.kind {
            // An `if` or a `for` in the literal gives any number of items.
            ExprKind::List(items) => {
                let plain =
                    |x: &Expr| !matches!(x.kind, ExprKind::If { .. } | ExprKind::ItemsFor { .. });
                items.iter().all(plain).then_some(items.len())
            }
            ExprKind::Name(id) => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                match self.consts.get(d).or_else(|| self.lets.get(d))? {
                    Holds::List(n) => Some(*n),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The limit in list `e`'s type, `(kind, n)`, when it has one.
    fn limit(&self, e: &Expr) -> Option<(SizeKind, Option<usize>)> {
        match self
            .checker
            .inf
            .shallow_keep(&self.checker.type_at(e.type_span())?)
        {
            Ty::Sized(_, kind, n) => match self.checker.inf.shallow_keep(&n) {
                Ty::Num(n) => Some((kind, usize::try_from(n).ok())),
                _ => Some((kind, None)),
            },
            _ => None,
        }
    }

    /// `xs[i]` with an `i` outside a list whose length is known.
    pub(super) fn index(&mut self, e: &Expr, base: &Expr, index: &Expr) {
        // `xs[-1]` is an error of its own, naming `xs[#1]` (spec 2.19).
        if let ExprKind::Unary(UnaryOp::Neg, x) = &index.kind
            && matches!(x.kind, ExprKind::Int(_))
        {
            return;
        }
        if let ExprKind::FromEnd(k) = &index.kind {
            return self.index_from_end(e, base, k);
        }
        self.text_index(e, base, index);
        // `["a"]` given to a `Json` is one, which reads past its end.
        if !self.is_list(base) {
            return;
        }
        // A list whose length is in its type gets that type's message
        // (`size_checks.rs`, spec 2.2).
        if matches!(self.limit(base), Some((SizeKind::Len, _))) {
            return;
        }
        let (Some(len), Some(i)) = (self.list_len(base), self.value(index)) else {
            return;
        };
        if !inside(&i, len) {
            self.out_of_range(e, &i, Some(len), "1.8");
        }
    }

    /// `xs[#k]`, the place `len - k`: `#0` is one past the last item of
    /// any list, text or `Bytes` (spec 2.19).
    fn index_from_end(&mut self, e: &Expr, base: &Expr, k: &Expr) {
        // `xs[#-1]` has a message of its own (`slicing.rs`).
        if crate::slicing::written_negative(k).is_some() {
            return;
        }
        let Some(k) = self.value(k) else { return };
        let len = self.list_len(base).filter(|_| self.is_list(base));
        if let Some(len) = len {
            let i = BigInt::from(len) - k;
            if !inside(&i, len) {
                self.out_of_range(e, &i, Some(len), "1.8");
            }
            return;
        }
        let counted = matches!(
            self.types.get(&(base.span.start, base.span.end)),
            Some(Ty::List(_) | Ty::Prim(Prim::String | Prim::Bytes))
        );
        if counted && k <= BigInt::ZERO {
            let why = format!(
                "this always panics: index `#{k}` is out of range: `#1` is the last one (spec 2.19)"
            );
            self.errors.push((e.span, why));
        }
    }

    fn out_of_range(&mut self, e: &Expr, i: &BigInt, len: Option<usize>, spec: &str) {
        let why = match len {
            Some(1) => "the list has 1 item".to_string(),
            Some(n) => format!("the list has {n} items"),
            None => "positions count from 0".to_string(),
        };
        self.errors.push((
            e.span,
            format!("this always panics: index {i} is out of range: {why} (spec {spec})"),
        ));
    }

    /// `xs.insert(at, x)`, `xs.remove(at)`, `xs.remove_many(places)` and
    /// `xs.swap(i, j)` with a known position that is out of range, and
    /// `push` and `insert` on a list known to be full (spec 2.2).
    pub(super) fn list_method(&mut self, e: &Expr, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        if !self.is_list(base) {
            return;
        }
        let len = self.list_len(base);
        let end = |more: usize| len.map(|n| n + more);
        let (places, end) = match (name.name.as_str(), args) {
            ("insert", [at, _]) => (vec![&at.value], end(1)),
            ("remove", [at]) => (vec![&at.value], len),
            ("swap", [i, j]) => (vec![&i.value, &j.value], len),
            ("remove_many", [at]) => return self.remove_many(e, &at.value, len),
            ("push", [_]) => (Vec::new(), len),
            _ => return,
        };
        for at in places {
            let Some(i) = self.value(at) else { continue };
            if i.sign() == Sign::Minus || end.is_some_and(|end| !inside(&i, end)) {
                return self.out_of_range(e, &i, len, "2.2");
            }
        }
        if let ("push" | "insert", Some((SizeKind::Max, Some(max))), Some(len)) =
            (name.name.as_str(), self.limit(base), len)
            && len >= max
        {
            let why = format!("this always panics: the list is full (max {max}) (spec 2.2)");
            self.errors.push((e.span, why));
        }
    }

    /// `xs.remove_many(places)`: a known position that is out of range,
    /// or given twice.
    fn remove_many(&mut self, e: &Expr, places: &Expr, len: Option<usize>) {
        let known: Vec<BigInt> = match &places.kind {
            ExprKind::List(items) => items.iter().filter_map(|x| self.value(x)).collect(),
            ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), from, to) => {
                let (Some(from), Some(to)) = (self.value(from), self.value(to)) else {
                    return;
                };
                let last = if *op == BinaryOp::Range { to - 1 } else { to };
                // A range starts inside and leaves the list at its end.
                match (from > last, len) {
                    (true, _) => return,
                    (false, Some(n)) if inside(&from, n) && !inside(&last, n) => {
                        vec![BigInt::from(n)]
                    }
                    _ => vec![from],
                }
            }
            _ => return,
        };
        for (k, i) in known.iter().enumerate() {
            if i.sign() == Sign::Minus || len.is_some_and(|n| !inside(i, n)) {
                return self.out_of_range(e, i, len, "2.2");
            }
            if known[..k].contains(i) {
                let why = format!(
                    "this always panics: `remove_many` was given position {i} twice (spec 2.2)"
                );
                return self.errors.push((e.span, why));
            }
        }
    }

    pub(super) fn is_list(&self, e: &Expr) -> bool {
        matches!(
            self.types.get(&(e.span.start, e.span.end)),
            Some(Ty::List(_))
        )
    }

    /// After `xs.push(x)` and the other methods that change a list held
    /// in a `let`: its new length, or that it is known no more, as a
    /// dict's keys are after a method that changes it.
    pub(super) fn list_changed(&mut self, callee: &Expr, args: &[Arg]) {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return;
        };
        let ExprKind::Name(id) = &base.kind else {
            return;
        };
        let Some(d) = self.checker.res.uses.get(&id.span.start).copied() else {
            return;
        };
        let len = match self.lets.get(&d) {
            Some(Holds::List(len)) => len,
            Some(Holds::Keys(_)) if kavach_kir::catalog::changes("Map", &name.name) => {
                self.lets.remove(&d);
                return;
            }
            _ => return,
        };
        let len = match name.name.as_str() {
            "push" | "insert" => Some(len + 1),
            "pop" | "remove" => Some(len.saturating_sub(1)),
            "remove_many" => {
                let taken = args.first().and_then(|a| self.list_len(&a.value));
                taken.map(|n| len.saturating_sub(n))
            }
            n if kavach_kir::catalog::changes("List", n) && n != "swap" => None,
            _ => return,
        };
        match len {
            Some(len) => self.lets.insert(d, Holds::List(len)),
            None => self.lets.remove(&d),
        };
    }
}

/// Whether `i` is a position of a list of `len` items.
pub(super) fn inside(i: &BigInt, len: usize) -> bool {
    i.sign() != Sign::Minus && *i < BigInt::from(len)
}
