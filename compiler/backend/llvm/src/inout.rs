// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `RtOp::InoutStash` and `RtOp::InoutTake` (`kavach_kir`'s
//! `inout_stash.rs`): a function with `inout` parameters leaves their
//! values in its thread's `@kv_tls_inout` slots, and the caller takes them
//! back. Here that is a store and a load, with no call into the runtime
//! (Sakshi's S11).

use crate::func::FnEmit;
use crate::module::llvm_type;
use kavach_kir::{Expr, ExprKind, RtOp, Type};

impl FnEmit<'_> {
    /// `e` when it is one of the two ops; `None` for anything else.
    pub(crate) fn inout_slot(&mut self, e: &Expr) -> Option<Option<String>> {
        let ExprKind::Rt(op @ (RtOp::InoutStash | RtOp::InoutTake), args) = &e.kind else {
            return None;
        };
        let ExprKind::Int(slot) = args[0].kind else {
            return None;
        };
        let at = self.val(format!(
            "getelementptr inbounds [8 x i64], ptr @kv_tls_inout, i64 0, i64 {}",
            slot % 8
        ));
        if *op == RtOp::InoutStash {
            let ty = args[1].ty;
            let v = self.expr(&args[1])?;
            // A float goes as its bits (a board's results, `by_value.rs`).
            let wide = match ty {
                Type::F64 => self.val(format!("bitcast double {v} to i64")),
                Type::F32 => {
                    let bits = self.val(format!("bitcast float {v} to i32"));
                    self.val(format!("zext i32 {bits} to i64"))
                }
                _ => self.widen(&v, ty),
            };
            self.ins(format!("store i64 {wide}, ptr {at}"));
            return Some(None);
        }
        let v = self.val(format!("load i64, ptr {at}"));
        Some(Some(match (e.ty, llvm_type(e.ty)) {
            (Type::F64, _) => self.val(format!("bitcast i64 {v} to double")),
            (Type::F32, _) => {
                let bits = self.val(format!("trunc i64 {v} to i32"));
                self.val(format!("bitcast i32 {bits} to float"))
            }
            (_, "i64") => v,
            (_, t) => self.val(format!("trunc i64 {v} to {t}")),
        }))
    }
}
