// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A written number takes a type from the statement it is in, and no
//! later line decides it (spec 1.7, decision 0268), so a line added to a
//! program never changes what an earlier one gives. What is still open
//! when its statement ends is an `Int` or a `Float`: the items of an
//! empty list after the first `push`, a `none` after it is set. A name
//! bound inside a statement, as a loop's, is settled before the lines
//! that use it.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Expr, Stmt};

impl Checker<'_> {
    /// One statement, and the numbers written in it settled at its end.
    pub(crate) fn stmt(&mut self, s: &Stmt) {
        let before = self.inf.literal_count();
        self.statement(s);
        for t in self.inf.literals_since(before) {
            self.own_number(&t);
        }
    }

    /// `t`, with each number literal's type in it its own: `Int` or
    /// `Float`, and `Int32` or `Float32` in a `gpu fn` (15.1).
    pub(crate) fn own_number(&mut self, t: &Ty) -> Ty {
        let gpu = self.current_fn.is_some_and(|d| self.gpu_fns.contains(&d));
        self.settle_literals(t, gpu);
        self.inf.resolve_keep(t)
    }

    /// The value names are bound from: `for x in [100, 50]`, `if let`.
    pub(crate) fn named_value(&mut self, e: &Expr) -> Ty {
        let t = self.value(e, None);
        self.own_number(&t)
    }
}
