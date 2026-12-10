// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The signature of `matrix.product_id<T>(a, b, sizes)`, the product of
//! `std.tensor`'s `a @ b` on flat lists of items (spec 14.33, decisions
//! 0111 and 0136), and of `matrix.view_id<T>(b)`, behind
//! `tensor.view_bytes` (decision 0184), and of `matrix.gpu_id<T, U>(a,
//! b, plan)`, `matrix.where_id<T>(mask, a, b, plan)` and
//! `matrix.checked_id<T>(items)`, behind tensors on the GPU (spec 15.10,
//! decisions 0254 and 0255). The item type comes as a type
//! argument. Only the standard library may `use std.matrix` (`stdlib.rs`).

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Span, TypeExpr};

type Signature = (Vec<(String, Ty, bool)>, Ty);

impl Checker<'_> {
    /// The parameters and result of `matrix.<name>`, or `None`.
    pub(crate) fn matrix_signature(
        &mut self,
        name: &str,
        generics: &[TypeExpr],
        span: Span,
    ) -> Option<Signature> {
        if !name.ends_with("_id") {
            return None;
        }
        let Some(t) = generics.first().map(|g| self.lower(g, None)) else {
            self.error(
                span,
                Code::TypeMismatch,
                format!("`matrix.{name}` needs its item type: `matrix.{name}<T>(…)`"),
            );
            return Some((Vec::new(), Ty::Error));
        };
        let items = Ty::List(Box::new(t));
        let ints = Ty::List(Box::new(Ty::Prim(Prim::Int)));
        let p = |n: &str, t: &Ty| (n.to_string(), t.clone(), false);
        let (a, b) = (p("a", &items), p("b", &items));
        // `tensor.view_bytes`' list, read in place, or `none` (decision 0184).
        if name == "view_id" {
            let bytes = p("b", &Ty::Prim(Prim::Bytes));
            return Some((vec![bytes], Ty::Optional(Box::new(items))));
        }
        match name {
            // The sizes: rows, inner, columns, and 1 for `fast`.
            "product_id" => Some((vec![a, b, p("sizes", &ints)], items)),
            // What the GPU works out, items of the second type argument
            // when there is one, or `none` for the CPU to.
            "gpu_id" => {
                let out = match generics.get(1) {
                    Some(u) => Ty::List(Box::new(self.lower(u, None))),
                    None => items,
                };
                Some((vec![a, b, p("plan", &ints)], Ty::Optional(Box::new(out))))
            }
            // `where` on the GPU: the mask, then `a` and `b`.
            "where_id" => {
                let mask = p("mask", &Ty::List(Box::new(Ty::Prim(Prim::Bool))));
                let plan = p("plan", &ints);
                Some((vec![mask, a, b, plan], Ty::Optional(Box::new(items))))
            }
            // The CPU's numbers, compared with the GPU's under `check`.
            "checked_id" => Some((vec![a], items)),
            _ => None,
        }
    }

    /// `use std.matrix` outside the standard library: an error, as
    /// `std.matrix` is gone (spec 2.17). Whether it was one.
    pub(crate) fn matrix_gone(&mut self, module: &str, span: Span) -> bool {
        let file = &self.res.modules[self.res.module_at(span.start)].name;
        if module != "matrix" || file.starts_with("std.") {
            return false;
        }
        self.error(span, Code::NotKavach, "`std.matrix` is gone: use `std.tensor`, where a matrix is a `Tensor<T, dims: 2>` (spec 2.17)");
        true
    }
}
