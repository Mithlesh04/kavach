// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Frozen values (spec 2.20) become plain code, once the checker has
//! typed them (`compiler/checker/src/frozen.rs`). A value frozen without
//! a key is the plain value: `x.freeze()` and `f.unfreeze()` become `x`
//! and `f`. A sealed value is the hidden record `Sealed<T, K>`, its
//! `value` and its `key` (decision 0169): where it is read as its value
//! it becomes `f.value`. `x.freeze(key: k)`, which makes the record, and
//! `f.unfreeze(key: k)`, which checks the key, are left for the
//! interpreter and native code (`Compiled::sealed_calls`).

use kavach_ast::visit::{VisitMut, walk_expr};
use kavach_ast::*;
use kavach_checker::{Checked, FrozenCall, Ty};
use std::collections::HashMap;

struct Lower<'c> {
    checked: &'c Checked,
    /// Types for the nodes made here, by span.
    made: HashMap<(u32, u32), Ty>,
    /// `x.freeze(key: k)` calls read as their value, which moved to a span
    /// of their own: from, to.
    moved: Vec<((u32, u32), (u32, u32))>,
}

fn key(span: Span) -> (u32, u32) {
    (span.start, span.end)
}

fn hole(span: Span) -> Expr {
    Expr {
        kind: ExprKind::Error,
        span,
    }
}

impl VisitMut for Lower<'_> {
    fn expr(&mut self, e: &mut Expr) {
        walk_expr(self, e);
        let at = key(e.span);
        // A call with a key is left for the interpreter and native code.
        let plain = matches!(
            self.checked.frozen_calls.get(&at),
            Some(FrozenCall::Freeze(false) | FrozenCall::Unfreeze(false))
        );
        if plain
            && let ExprKind::Call { callee, .. } = &mut e.kind
            && let ExprKind::Field { base, .. } = &mut callee.kind
        {
            let base = std::mem::replace(&mut **base, hole(e.span));
            e.kind = ExprKind::Block(Block {
                span: e.span,
                stmts: vec![Stmt {
                    span: base.span,
                    kind: StmtKind::Expr(base),
                }],
            });
        }
        // A sealed value read as its value: `f.value`.
        if self.checked.frozen_reads.contains(&at)
            && let Some(Ty::Builtin("Sealed", ts)) = self.checked.expr_types.get(&at)
            && let Some(value) = ts.first()
        {
            let inner = Span::new(e.span.end as usize, e.span.end as usize);
            self.made
                .insert(key(inner), Ty::Builtin("Sealed", ts.clone()));
            self.made.insert(at, value.clone());
            if self.checked.frozen_calls.contains_key(&at) {
                self.moved.push((at, key(inner)));
            }
            let mut base = std::mem::replace(e, hole(e.span));
            let span = base.span;
            base.span = inner;
            *e = Expr {
                kind: ExprKind::Field {
                    base: Box::new(base),
                    name: Ident {
                        name: "value".to_string(),
                        span: inner,
                    },
                    optional: false,
                },
                span,
            };
        }
    }
}

/// Turns frozen values into the plain code they stand for, and gives the
/// nodes it makes their types.
pub(crate) fn lower(file: &mut File, checked: &mut Checked) {
    if checked.frozen_calls.is_empty() && checked.frozen_reads.is_empty() {
        return;
    }
    let mut lower = Lower {
        checked,
        made: HashMap::new(),
        moved: Vec::new(),
    };
    kavach_ast::visit::walk_file(&mut lower, file);
    let (made, moved) = (lower.made, lower.moved);
    checked.expr_types.extend(made);
    for (from, to) in moved {
        if let Some(call) = checked.frozen_calls.remove(&from) {
            checked.frozen_calls.insert(to, call);
        }
    }
}
