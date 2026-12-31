// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which values have an order (spec 1.8), one rule for `<`, `sort`,
//! `min`, `max` and the key of `sort_by`, `min_by` and `max_by`; and the waits refused inside `Shared.update`
//! (spec 6.2).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Span};

fn number(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_int() || p.is_decimal() || matches!(p, Prim::Float | Prim::Float32 | Prim::BigInt))
}

/// Values with an order (spec 1.8), for `<`, `sort`, `min`, `max` and
/// the key of `sort_by`: numbers, text, characters, `Bool` (`false`
/// first), text views and `Bytes`, and tuples, lists and rings of them,
/// item by item.
fn orderable(t: &Ty) -> bool {
    number(t)
        || matches!(
            t,
            Ty::Prim(Prim::String | Prim::Char | Prim::Bool | Prim::Bytes)
        )
        || matches!(t, Ty::Builtin("StrView", _))
        || matches!(t, Ty::Tuple(items) if items.iter().all(orderable))
        || matches!(t, Ty::List(item) if orderable(item))
        || matches!(t, Ty::Builtin("Ring", items) if items.iter().all(orderable))
}

impl Checker<'_> {
    /// `what` waits: an error inside the function given to `update`,
    /// which runs with the `Shared` value locked (spec 6.2, decision 0052).
    pub(crate) fn no_wait_in_update(&mut self, span: Span, what: &str) {
        if self.updating > 0 {
            self.error(
                span,
                Code::WrongPlace, format!("{what} waits, and the function given to `update` can't wait: the `Shared` value stays locked until it returns. Get what the update needs first, then update (spec 6.2)"),
            );
        }
    }

    /// Whether values of `t` have an order; `None` while `t` isn't known.
    pub(crate) fn ordered(&self, t: &Ty) -> Option<bool> {
        let t = self.inf.resolve(t);
        // A `T: Number` has the order of numbers (spec 2.9).
        if self.number_param(&t, false) {
            return Some(true);
        }
        // A distinct type has the order of what it holds (spec 2.21).
        if let Some(held) = self.distinct_held(&t) {
            return Some(orderable(&held));
        }
        // A program's own type with `Comparable`, and a `T: Comparable`,
        // have the order of their `compare` (spec 1.8, 2.16).
        match &t {
            Ty::Adt(def, _) if self.operators.contains_key(&(*def, "compare")) => {
                return Some(true);
            }
            Ty::Param(p)
                if self
                    .param_ops
                    .get(p)
                    .is_some_and(|m| m.contains(&"compare")) =>
            {
                return Some(true);
            }
            _ => {}
        }
        // A list of frozen values has the order of a list of their `T`s
        // (spec 2.20).
        if let Ty::List(item) = &t
            && let Ty::Frozen(..) = **item
        {
            return self.ordered(item);
        }
        let unknown = |t: &Ty| matches!(t, Ty::Var(_) | Ty::Error);
        let open = match &t {
            // An item known to have no order decides already.
            Ty::Tuple(items) => {
                items.iter().any(unknown) && items.iter().filter(|i| !unknown(i)).all(orderable)
            }
            Ty::List(item) => unknown(item),
            other => unknown(other),
        };
        (!open).then(|| orderable(&t))
    }

    /// Why a list of items without an order has no `sort`, `min` or
    /// `max` (spec 1.8): for "has no method".
    pub(crate) fn order_hint(&self, recv: &Ty, name: &str) -> Option<String> {
        let Ty::List(item) = self.inf.resolve(recv) else {
            return None;
        };
        if !matches!(name, "sort" | "min" | "max") || self.ordered(&item) != Some(false) {
            return None;
        }
        let shown = self.show(&item);
        if let Some(key) = self.date_key(&item) {
            return Some(format!(
                "a `{shown}` has no order of its own: write `{name}_by(x => x.{key})` (spec 14.4)"
            ));
        }
        Some(format!(
            "its items need an order, and `{shown}` has none: give it one with `Comparable` (spec 2.16), or use `{name}_by` with a key that has one (spec 1.8)"
        ))
    }

    /// What gives a date or time a value with an order (spec 14.4).
    fn date_key(&self, t: &Ty) -> Option<&'static str> {
        let std = |name| self.is_std(t, "std.time", name);
        match () {
            _ if std("DateTime") => Some("utc_ms()"),
            _ if std("Date") || std("Time") => Some("iso()"),
            _ => None,
        }
    }

    /// Reports a value without an order where one is needed.
    pub(crate) fn require_order(&mut self, t: &Ty, span: Span, what: &str) {
        if self.ordered(t) == Some(false)
            && !self.number_param(t, false)
            && !self.table_key_param(t)
        {
            let shown = self.show(t);
            // A set or a map: its items, sorted, have one (spec 1.8).
            let hint = match self.inf.resolve(t) {
                _ if self.date_key(t).is_some() => {
                    let key = self.date_key(t).unwrap_or_default();
                    &format!(": use `.{key}` on it (spec 14.4)")
                }
                Ty::Set(_) => ": compare `s.to_list().sort()` instead",
                Ty::Map(..) => ": compare `m.keys().sort()`, or its entries, instead",
                _ => "",
            };
            // `<` on dicts, or a `sort` by one: no order (13.6).
            self.error(
                span,
                Code::Operators, format!("{what} needs values with an order (numbers, text, characters, `Bool`, `Bytes`, text views, tuples, lists and rings of them, or a type with `Comparable`), and `{shown}` has none{hint}"),
            );
        }
    }
}
