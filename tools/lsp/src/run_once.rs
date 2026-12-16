// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whether a call rewritten with a `fix` (spec 12.6) still runs each of
//! its arguments once, in the order the call did: `twice(next())` can't
//! become `next() + next()`.

use kavach_ast::*;

/// A use of a parameter in a `fix`, in the order they are written: which
/// one, and whether it may run another number of times than once.
pub(crate) struct Use {
    pub(crate) param: usize,
    pub(crate) many: bool,
}

/// Whether what is inside `e` may run more than once, or not at all: a
/// lambda, or a choice.
pub(crate) fn chooses(e: &Expr) -> bool {
    use BinaryOp::{And, Default, Or};
    matches!(
        e.kind,
        ExprKind::Lambda { .. }
            | ExprKind::DotLambda(_)
            | ExprKind::If { .. }
            | ExprKind::IfLet { .. }
            | ExprKind::Match { .. }
            | ExprKind::Catch { .. }
            | ExprKind::Binary(And | Or | Default, ..)
    )
}

/// Whether the parameters' `values`, given by `args` or left to their
/// defaults, run as before where `uses` puts them.
pub(crate) fn once(args: &[Arg], values: &[&Expr], uses: &[Use]) -> bool {
    let times = |i: usize| uses.iter().filter(|u| u.param == i).count();
    let many = |i: usize| times(i) != 1 || uses.iter().any(|u| u.param == i && u.many);
    let alike = values.iter().enumerate().all(|(i, v)| match times(i) {
        // Taken out: it may not even be able to panic.
        0 => plain(v),
        _ => !many(i) || quiet(v),
    });
    // Those that may do something run in the order of the call.
    let place = |v: &Expr| {
        let given = args.iter().position(|a| a.value.span == v.span);
        given.unwrap_or(args.len())
    };
    let loud = |u: &&Use| !quiet(values[u.param]);
    let order: Vec<_> = uses
        .iter()
        .filter(loud)
        .map(|u| place(values[u.param]))
        .collect();
    alike && order.is_sorted()
}

/// A name, a literal, or a field of one: nothing happens when it is left
/// out.
fn plain(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_)
        | ExprKind::BigInt(_)
        | ExprKind::Float(_)
        | ExprKind::Char(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::Infinity
        | ExprKind::Name(_)
        | ExprKind::SelfValue
        | ExprKind::It
        | ExprKind::Lambda { .. }
        | ExprKind::DotLambda(_) => true,
        ExprKind::Str(parts) => parts.iter().all(|p| match p {
            StrPart::Text(_) => true,
            StrPart::Expr(x) => plain(x),
        }),
        ExprKind::Unary(_, x) => plain(x),
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => plain(base),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => xs.iter().all(plain),
        _ => false,
    }
}

/// Only arithmetic on such values, or an item of one: the same each time.
fn quiet(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Binary(_, a, b) => quiet(a) && quiet(b),
        ExprKind::Compare(first, links) => quiet(first) && links.iter().all(|(_, x)| quiet(x)),
        ExprKind::Index { base, index } => quiet(base) && quiet(index),
        ExprKind::Unary(_, x) | ExprKind::Field { base: x, .. } => quiet(x),
        ExprKind::TupleField { base, .. } => quiet(base),
        ExprKind::List(xs) | ExprKind::Tuple(xs) => xs.iter().all(quiet),
        _ => plain(e),
    }
}
