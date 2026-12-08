// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if` and `for` items in a list literal (spec 2.2). The list is checked
//! as a plain literal's is: each item against the list's item type. An
//! item `if` is a plain `if` whose missing `else` gives no item (a
//! `Never`), so only the `for` needs its own check here.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Expr, ExprKind};

impl Checker<'_> {
    /// `for x in xs { item }` inside `[ ]`: the pattern is bound as a
    /// `for` loop's is, and each round's item is the body's last
    /// expression. `break` and `continue` can't leave it (`check_jump`).
    pub(crate) fn items_for(&mut self, e: &Expr, expected: Option<&Ty>) -> Ty {
        let ExprKind::ItemsFor {
            pattern,
            iter,
            body,
        } = &e.kind
        else {
            return Ty::Error;
        };
        let t = self.value(iter, None);
        let item = self.item_type(&t, iter);
        let deep = self.deep_frozen(&t);
        self.with_frozen_parts(deep, |c| c.bind_sure(pattern, &item));
        self.flow_pattern(pattern, iter);
        let outer = std::mem::take(&mut self.loops);
        let was = std::mem::replace(&mut self.in_items, true);
        let mut got = Ty::Unit;
        self.in_row(pattern, iter, |c| got = c.block_value(body, expected));
        self.in_items = was;
        self.loops = outer;
        // A wrong item was reported at the body's last line already.
        expected.cloned().unwrap_or(got)
    }
}
