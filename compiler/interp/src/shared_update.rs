// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `s.update(f)` and `s.update_with(f)` on a `Shared` (spec 6.2): `f`
//! runs while the value is held, and may not wait. An `update` of the
//! same value inside `f` panics, as its change would be lost.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    /// The `Shared` values whose `update` this thread's task is running,
    /// innermost last. Each task has its own thread, and nothing inside
    /// an `update` waits, so no other task's `update` comes between.
    static UPDATING: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

impl<'a> Interp<'a> {
    /// `cell.update(f)`, or `cell.update_with(f)` when `with`.
    pub(crate) fn shared_update(
        &mut self,
        cell: &Rc<RefCell<Value<'a>>>,
        f: Value<'a>,
        with: bool,
        span: Span,
    ) -> Eval<'a> {
        let at = Rc::as_ptr(cell) as usize;
        if UPDATING.with(|u| u.borrow().contains(&at)) {
            return Err(self.panic("`update` was called inside its own `update`", span));
        }
        let current = cell.borrow().clone();
        // Held while the function runs: it may not wait (6.2).
        UPDATING.with(|u| u.borrow_mut().push(at));
        kavach_runtime_core::tasks::hold(true);
        let next = self.call_value(f, vec![current], span);
        kavach_runtime_core::tasks::hold(false);
        UPDATING.with(|u| u.borrow_mut().pop());
        // `update` gives the new value; `update_with` the second of the
        // pair its function gives.
        let (next, result) = match (with, next?) {
            (false, next) => (next.clone(), next),
            (true, Value::Tuple(pair)) if pair.len() == 2 => (pair[0].clone(), pair[1].clone()),
            (true, other) => (other, Value::Unit),
        };
        *cell.borrow_mut() = next;
        Ok(result)
    }
}
