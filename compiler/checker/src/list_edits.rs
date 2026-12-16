// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `xs.remove(at)` and `xs.remove_many(places)` are given (spec
//! 2.2): positions, never values. A range of positions is the list of its
//! numbers, and a call that means another language's `remove` or `splice`
//! says what to write. Built-in methods given too few arguments say what
//! they take here too.

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_ast::*;

/// What the argument of a list's `remove` and `remove_many` is called in
/// messages, which tells `args_with` it is one.
pub(crate) const POSITION: &str = "position";

/// What a built-in method takes, when a call gives it too few arguments
/// and a plain "missing argument" wouldn't say (spec 2.2, 14.2).
pub(crate) fn takes(
    recv: &Ty,
    base: &Expr,
    method: &Ident,
    args: &[Arg],
    wanted: usize,
) -> Option<String> {
    let list = matches!(recv, Ty::List(_));
    if list && args.len() > 1 && matches!(method.name.as_str(), "remove" | "remove_many") {
        return Some(several(base, &method.name, args));
    }
    if list && matches!(method.name.as_str(), "sort" | "sort_by") {
        return crate::what_to_write::sort_call(base, &method.name, args);
    }
    if args.len() >= wanted {
        return None;
    }
    Some(match method.name.as_str() {
        "sum" if list => "`sum` takes a function that gives each item's number: `prices.sum(p => p)`, or `orders.sum(o => o.total)`".to_string(),
        "count" if list => "`count` takes a test and counts the items it holds for: `xs.count(x => x > 0)`. The number of items is `xs.len()`".to_string(),
        "fold" => "`fold` takes what it starts from and a function: `prices.fold(0, (sum, p) => sum + p)`".to_string(),
        _ => return None,
    })
}

/// `xs.remove(1, 3)`: the two things it may mean. JavaScript's
/// `splice(1, 3)` is 3 items from 1.
fn several(base: &Expr, method: &str, args: &[Arg]) -> String {
    let xs = crate::slicing::shown(base);
    let one = match method {
        "remove" => "one position",
        _ => "one list or range of positions",
    };
    let whole = |a: &Arg| match a.value.kind {
        ExprKind::Int(n) => Some(n),
        _ => None,
    };
    let numbers: Option<Vec<u64>> = args.iter().map(whole).collect();
    let numbers = numbers.unwrap_or_else(|| vec![1, 3]);
    let listed: Vec<String> = numbers.iter().map(u64::to_string).collect();
    let spoken = listed.join(" and ");
    let listed = listed.join(", ");
    let (from, count) = (numbers[0], numbers[1]);
    let span = match from.checked_add(count).filter(|_| numbers.len() == 2) {
        Some(end) => {
            format!(", and `{xs}.remove_many({from}..{end})` the {count} items from {from}")
        }
        None => String::new(),
    };
    format!(
        "`{method}` takes {one}: `{xs}.remove_many([{listed}])` takes out the items at {spoken}{span} (spec 2.2)"
    )
}

impl Checker<'_> {
    /// Whether `e` is `xs.pop()`, `xs.remove(at)` or
    /// `xs.remove_many(places)` on a list: called for the change, so what
    /// was taken out may be left unused (spec 3.7, 14.2).
    pub(crate) fn taken_out(&self, e: &Expr) -> bool {
        let ExprKind::Call { callee, .. } = &e.kind else {
            return false;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        (self.type_at(base.type_span()))
            .is_some_and(|t| crate::catalog::takes_out(&self.inf.resolve(&t), &name.name))
    }

    fn whole_number(&self, t: &Ty) -> bool {
        match t {
            Ty::Var(v) => self.inf.kind(*v) == VarKind::IntLiteral,
            t => matches!(t, Ty::Prim(Prim::Int)),
        }
    }

    /// `xs.remove_many(0..2)`: a range given where a list of positions is
    /// expected is read as the list of its numbers, as a range a list
    /// method is called on is (`range_lists`). Whether it was one.
    pub(crate) fn range_as_places(&mut self, e: &Expr, actual: &Ty, want: &Ty) -> bool {
        let (Ty::Range(item), Ty::List(int)) = (self.inf.resolve(actual), self.inf.resolve(want))
        else {
            return false;
        };
        if !self.inf.unify(&item, &int) {
            return false;
        }
        self.expr_types.push((e.span, Ty::List(int)));
        if !matches!(
            e.kind,
            ExprKind::Binary(BinaryOp::Range | BinaryOp::RangeInclusive, ..)
        ) {
            self.range_lists.insert((e.span.start, e.span.end));
        }
        true
    }

    /// `xs.remove("tea")`, `xs.remove([1, 3])`, `xs.remove_many(1)`: what
    /// to write instead. Whether it was one of them.
    pub(crate) fn not_a_position(&mut self, e: &Expr, actual: &Ty, want: &Ty) -> bool {
        let one = !matches!(want, Ty::List(_));
        let message = match (one, self.inf.resolve(actual)) {
            (true, Ty::List(_) | Ty::Range(_)) => {
                "`remove` takes one position: write `remove_many` to take out the items at several (spec 2.2)"
            }
            // A number literal's type isn't settled yet.
            (false, t) if self.whole_number(&t) => {
                "`remove_many` takes a list of positions, `[1, 3]`, or a range, `1..4`: write `remove` for one position (spec 2.2)"
            }
            (true, Ty::Prim(p)) if p.is_numeric() => return false,
            (false, _) | (_, Ty::Error | Ty::Var(_) | Ty::Never) => return false,
            _ => {
                "`remove` takes a position, not the item to take out: find its position first with `index_of(x)`, or keep the other items with `filter(y => y != x)` (spec 2.2)"
            }
        };
        self.error(e.span, Code::TypeMismatch, message);
        true
    }
}
