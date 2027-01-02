// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `try`, `catch` and `with`, compiled: their parts are, and the rest is as the tree walk does it (`tries.rs`).

use super::{Code, plain, walked};
use crate::interp::Interp;
use kavach_ast::*;

impl<'a> Interp<'a> {
    /// The code for `try x`, `x catch …` or `x with { … }`, which `e` is;
    /// `None` for any other.
    pub(super) fn part_code(&self, e: &'a Expr) -> Option<Code<'a>> {
        let span = e.span;
        Some(match &e.kind {
            ExprKind::Try { expr, context } => {
                let code = self.expr_code(expr);
                plain(e, move |i| {
                    i.tried(span, expr, context.as_deref(), |i| code(i))
                })
            }
            ExprKind::Catch {
                expr,
                binding,
                handler,
            } => {
                let def = self.caught_name(binding.as_ref());
                let (code, handler) = (self.expr_code(expr), self.expr_code(handler));
                plain(e, move |i| {
                    i.caught_by(span, expr, def, (|i| code(i), |i| handler(i)))
                })
            }
            // `v with changes`, one field with no name, is the tree walk's.
            ExprKind::With { fields, .. } if fields.iter().any(|(n, _)| n.name.is_empty()) => {
                walked(e)
            }
            ExprKind::With { base, fields } => {
                let base = self.expr_code(base);
                let codes: Vec<(&str, Code<'a>)> = (fields.iter())
                    .map(|(name, x)| (name.name.as_str(), self.expr_code(x)))
                    .collect();
                plain(e, move |i| {
                    let base = base(i)?;
                    let values = codes.iter().map(|(name, x)| (*name, x));
                    i.changed_record(base, span, values, |i, x| x(i))
                })
            }
            _ => return None,
        })
    }
}
