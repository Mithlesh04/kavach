// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `infinity` (spec 1.7): a `Float`, and a `Float32` where one is
//! expected (`const top: Float32 = infinity`). Whole numbers have none.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Expr};

impl Checker<'_> {
    /// The type of `infinity` at `e`, where `expected` is expected.
    pub(crate) fn infinity(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        match expected.map(|t| self.inf.resolve(t)) {
            Some(Ty::Prim(p)) if p.is_int() || matches!(p, Prim::BigInt) => {
                self.error(
                    e.span,
                    Code::TypeMismatch,
                    "`infinity` is a `Float`, and whole numbers have no infinity: for no limit, use an optional and `none` (spec 1.7)",
                );
                Ty::Error
            }
            // The run reads it as a `Float32` too (`literal_types`).
            Some(Ty::Prim(Prim::Float32)) => {
                self.literals.push((e.span.start, Ty::Prim(Prim::Float32)));
                Ty::Prim(Prim::Float32)
            }
            _ => Ty::Prim(Prim::Float),
        }
    }
}
