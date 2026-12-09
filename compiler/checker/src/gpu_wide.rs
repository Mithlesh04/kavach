// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! 64-bit atomics in a kernel (spec 15.8): an `inout` list of `Int`s or
//! `UInt64`s, whose items only atomics change, and the few 64-bit values
//! a kernel makes for them: literals, `Int(x)` or `UInt64(x)` of a 32-bit
//! number, `<<`, `>>`, `|` and `&` of those, and what an atomic gives.

use crate::checker::Checker;
use crate::gpu_walk::Walk;
use crate::ty::{Prim, Ty};
use kavach_ast::*;
use kavach_resolver::DefKind;

/// What a kernel may do with an `Int` or a `UInt64` (spec 15.8).
const WIDE: &str = "an `Int` or a `UInt64` in a kernel is an item of an `inout` list that atomics change, a literal, `Int(x)` or `UInt64(x)` of a 32-bit number, `<<`, `>>`, `|` or `&` of those, or what an atomic gives (spec 15.8)";

/// Whether `t` is an `Int` or a `UInt64`.
pub(crate) fn wide(t: &Ty) -> bool {
    matches!(t, Ty::Prim(Prim::Int | Prim::UInt64))
}

/// Whether `t` is 64-bit: an `Int` or a `UInt64`, or what
/// `gpu.compare_exchange` gives on one, `(old, swapped)`.
fn wide_value(t: &Ty) -> bool {
    match t {
        Ty::Tuple(ts) => matches!(&ts[..], [w, Ty::Prim(Prim::Bool)] if wide(w)),
        t => wide(t),
    }
}

impl Walk<'_> {
    /// In a kernel: `e` when it is 64-bit, as `WIDE` says it may be, or
    /// an error when it isn't. `false` for anything else, and anywhere
    /// but in a kernel.
    pub(crate) fn kernel_wide(&mut self, c: &Checker<'_>, e: &Expr) -> bool {
        let ty = |w: &Self, e: &Expr| w.types.get(&(e.span.start, e.span.end)).cloned();
        if self.lists.is_empty() || !ty(self, e).is_some_and(|t| wide_value(&t)) {
            return false;
        }
        match &e.kind {
            ExprKind::Int(_) => {}
            ExprKind::Name(id) => {
                let kind = c.res.uses.get(&id.span.start).map(|d| c.res.defs[*d].kind);
                if !matches!(kind, Some(DefKind::Local { .. })) {
                    self.errors.push((e.span, WIDE.to_string()));
                }
            }
            ExprKind::Binary(
                BinaryOp::Shl | BinaryOp::Shr | BinaryOp::BitAnd | BinaryOp::BitOr,
                l,
                r,
            ) => {
                self.expr(c, l);
                self.expr(c, r);
            }
            ExprKind::TupleField { base, .. } => self.expr(c, base),
            ExprKind::Call { callee, args, .. } if self.kernel_atomic(c, callee, args) => {}
            // `Int(x)` of an `Int32` or a `UInt32`, `UInt64(x)` of a
            // `UInt32`: each fits, so neither can panic.
            ExprKind::Call { callee, args, .. } => {
                let to = match &callee.kind {
                    ExprKind::Name(id) => id.name.as_str(),
                    _ => "",
                };
                let from = match &args[..] {
                    [a] if a.name.is_none() => ty(self, &a.value),
                    _ => None,
                };
                let fits = matches!(
                    (to, &from),
                    ("Int", Some(Ty::Prim(Prim::Int32 | Prim::UInt32)))
                        | ("UInt64", Some(Ty::Prim(Prim::UInt32)))
                );
                match fits {
                    true => self.expr(c, &args[0].value),
                    false => self.errors.push((e.span, WIDE.to_string())),
                }
            }
            // An item read: only atomics read them.
            _ => self.errors.push((e.span, WIDE.to_string())),
        }
        true
    }
}
