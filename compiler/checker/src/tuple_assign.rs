// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tuple assignment, `(a, b) = (b, a)` (spec 1.14): each place is checked
//! as `=` checks it alone, and the right side gives one fitting value for
//! each. An item of a program's own type is set through `index_set`
//! (spec 2.16), checked once its value's type is known.

use crate::checker::Checker;
use crate::ty::Ty;
use crate::user_index::{Given, at};
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    /// `(p, q) = value`, or one place of it given its own value.
    pub(crate) fn assign_tuple(&mut self, target: &Expr, value: &Expr) {
        let ExprKind::Tuple(places) = &target.kind else {
            let slot = self.tuple_place(target, value);
            if self.own_item(target) {
                self.own_index_set(target, AssignOp::Set, Given::Expr(value));
                return;
            }
            self.check_expect(value, &slot);
            self.check_arena_store(target, value);
            return;
        };
        // `(a, b) = (b, a)`: each value goes with its place.
        if let ExprKind::Tuple(values) = &value.kind {
            if values.len() == places.len() {
                for (p, v) in places.iter().zip(values) {
                    self.assign_tuple(p, v);
                }
                return;
            }
            self.tuple_places(target, value);
            for v in values {
                self.value(v, None);
            }
            return self.count_mismatch(places.len(), values.len(), value.span);
        }
        // `(low, high) = bounds(xs)`: any value whose type is a tuple.
        let want = self.tuple_places(target, value);
        let got = self.value(value, Some(&want));
        match self.inf.resolve(&got) {
            Ty::Tuple(items) if items.len() != places.len() => {
                self.count_mismatch(places.len(), items.len(), value.span)
            }
            Ty::Tuple(_) | Ty::Var(_) => {
                let fits = self.fits(&got, &want, crate::fits::Flow::Value(value));
                if !fits {
                    self.mismatch(value, &want, &got);
                }
            }
            Ty::Error | Ty::Never => {}
            _ => {
                let shown = crate::op_impls::a_shown(&self.show(&got));
                let n = places.len();
                self.error(value.span, Code::Check, format!("the right side is {shown}, not a tuple: give one value for each of the {n} places (spec 1.14)"));
            }
        }
        for p in target.places() {
            self.check_arena_store(p, value);
        }
        self.set_own_items(target, &want, value.span);
    }

    /// `(a, a) = (1, 2)`: one variable named for two places would keep
    /// only the last value (spec 1.14).
    pub(crate) fn places_twice(&mut self, target: &Expr) {
        let mut seen: Vec<&str> = Vec::new();
        for p in target.places() {
            let ExprKind::Name(id) = &p.kind else {
                continue;
            };
            if seen.contains(&id.name.as_str()) {
                self.error(id.span, Code::Duplicate, format!("`{}` is set twice here, so only the last value would stay: give each value its own variable (spec 1.14)", id.name));
            }
            seen.push(&id.name);
        }
    }

    /// Whether `target` is an item of a program's own type (spec 2.16).
    fn own_item(&self, target: &Expr) -> bool {
        matches!(&target.kind, ExprKind::Index { base, index }
            if self.user_index.contains_key(&at(base, index)))
    }

    /// Checks each item of a program's own type among `target`'s places
    /// as set through `index_set` with its part of the value, of type
    /// `ty`.
    fn set_own_items(&mut self, target: &Expr, ty: &Ty, span: Span) {
        let ty = self.inf.resolve(ty);
        match (&target.kind, &ty) {
            (ExprKind::Tuple(places), Ty::Tuple(parts)) => {
                for (p, t) in places.iter().zip(parts) {
                    self.set_own_items(p, t, span);
                }
            }
            _ if self.own_item(target) => {
                self.own_index_set(target, AssignOp::Set, Given::Part(&ty, span));
            }
            _ => {}
        }
    }

    fn count_mismatch(&mut self, places: usize, values: usize, span: Span) {
        self.error(span, Code::Arguments, format!("the left side has {places} places and the right side {values} values: give one value for each place (spec 1.14)"));
    }

    /// The type `target` takes: its place's, or a tuple of its places'.
    fn tuple_places(&mut self, target: &Expr, value: &Expr) -> Ty {
        match &target.kind {
            ExprKind::Tuple(parts) => {
                Ty::Tuple(parts.iter().map(|p| self.tuple_places(p, value)).collect())
            }
            _ => self.tuple_place(target, value),
        }
    }

    /// One place a tuple assignment sets, checked as `place = value` is
    /// (`items.rs`): the type it takes.
    fn tuple_place(&mut self, target: &Expr, value: &Expr) -> Ty {
        let t = self.value(target, None);
        self.check_frozen_assign(target, AssignOp::Set);
        // `x[k] = v` on a program's own type: the type its `index_set`
        // takes is known once the value's is (spec 2.16).
        if self.own_item(target) {
            return self.fresh();
        }
        self.check_unsafe_index_target(target);
        self.check_slice_target(target, AssignOp::Set);
        self.check_round_assign(target, AssignOp::Set, value);
        self.check_invariant_in_loop(target);
        self.check_read_only_target(target, "assigned");
        self.check_bytes_unchanged(target);
        self.check_captured_change(target);
        self.map_slot(target).unwrap_or(t)
    }
}
