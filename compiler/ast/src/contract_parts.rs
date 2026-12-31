// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The parts of a contract whose values a failure can show (spec 7.4):
//! its names, their fields and their lengths, `amount`, `self.balance`
//! and `items.len()`. Working one out again changes nothing and can't
//! fail, unlike a call or an index.

use crate::{Expr, ExprKind, Ident};

/// The variable `e` starts from (`None` for `self`), when `e` is a name,
/// `self`, or a field of one.
pub fn contract_root(e: &Expr) -> Option<Option<&Ident>> {
    match &e.kind {
        ExprKind::Name(id) => Some(Some(id)),
        ExprKind::SelfValue => Some(None),
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => contract_root(base),
        ExprKind::Call { callee, args, .. } if args.is_empty() => match &callee.kind {
            ExprKind::Field { base, name, .. } if name.name == "len" => contract_root(base),
            _ => None,
        },
        _ => None,
    }
}

/// Adds the parts of the contract `e` to `out`, in the order written.
/// What a lambda, a block or a `match` in it names is left out.
pub fn contract_parts<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    if contract_root(e).is_some() {
        return out.push(e);
    }
    match &e.kind {
        ExprKind::Unary(_, x) | ExprKind::Is(x, _) => contract_parts(x, out),
        ExprKind::Binary(_, a, b) => {
            contract_parts(a, out);
            contract_parts(b, out);
        }
        ExprKind::Compare(a, rest) => {
            contract_parts(a, out);
            rest.iter().for_each(|(_, x)| contract_parts(x, out));
        }
        ExprKind::Call { callee, args, .. } => {
            // `text.contains(x)`: what the method is called on. A plain
            // function's name has no value.
            if let ExprKind::Field { base, .. } = &callee.kind {
                contract_parts(base, out);
            }
            args.iter().for_each(|a| contract_parts(&a.value, out));
        }
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => {
            contract_parts(base, out)
        }
        ExprKind::Index { base, index } => {
            contract_parts(base, out);
            contract_parts(index, out);
        }
        _ => {}
    }
}
