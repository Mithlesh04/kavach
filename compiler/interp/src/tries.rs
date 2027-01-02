// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `try`, `catch` and `with`, given how their parts are worked out: by the
//! tree walk (`eval.rs`) or by compiled code (`compiled/tries.rs`).

use crate::error_values::Wrapped;
use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Ident, Span};
use kavach_resolver::DefId;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `try expr`, at `at`, with its `context`; `run` works `expr` out.
    pub(crate) fn tried(
        &mut self,
        at: Span,
        expr: &'a Expr,
        context: Option<&'a Expr>,
        run: impl FnOnce(&mut Self) -> Eval<'a>,
    ) -> Eval<'a> {
        match self.in_read_place(at, |me| me.checked(expr, run)) {
            Err(Flow::Fail(err)) => {
                let err = self.error_joins(err, expr.span);
                let err = match context {
                    Some(c) => {
                        let text = self.eval(c)?.display();
                        Value::Context(Rc::from(text), Wrapped::new(err))
                    }
                    None => err,
                };
                self.note_try(&err, at);
                self.leaving = true;
                Err(Flow::Fail(err))
            }
            other => other,
        }
    }

    /// The variable a `catch`'s error is given.
    pub(crate) fn caught_name(&self, binding: Option<&Ident>) -> Option<DefId> {
        binding.and_then(|b| self.decl.get(&b.span.start).copied())
    }

    /// `expr catch def => …`, at `at`; `run` works `expr` out, and `handle`
    /// the handler.
    pub(crate) fn caught_by(
        &mut self,
        at: Span,
        expr: &'a Expr,
        def: Option<DefId>,
        (run, handle): (
            impl FnOnce(&mut Self) -> Eval<'a>,
            impl FnOnce(&mut Self) -> Eval<'a>,
        ),
    ) -> Eval<'a> {
        self.leaving = false;
        match self.in_read_place(at, |me| me.checked(expr, run)) {
            // One raised by `fail` or `try` in an argument leaves the
            // function instead (spec 5.3).
            Err(Flow::Fail(err)) if !self.leaving => {
                self.caught(&err);
                if let Some(def) = def {
                    self.frame().vars.insert(def, err);
                }
                // The name ends with its handler (spec 6.1), and
                // what the statement made before waits for its end.
                let floor = self.hold_waiting();
                let handled = handle(self);
                if let Some(def) = def {
                    self.frame().vars.remove(&def);
                }
                let handled = self.drops_at_end(handled, at);
                self.drop_floor = floor;
                handled
            }
            other => other,
        }
    }

    /// `v with { … }`, at `at`: `v` with each field of `values` set to what
    /// `work_out` gives.
    pub(crate) fn changed_record<'f, X>(
        &mut self,
        mut v: Value<'a>,
        at: Span,
        values: impl Iterator<Item = (&'f str, X)>,
        work_out: impl Fn(&mut Self, X) -> Eval<'a>,
    ) -> Eval<'a> {
        if let Value::Record { fields: fs, .. } = &mut v {
            let fs = Rc::make_mut(fs);
            for (name, x) in values {
                let value = work_out(self, x)?;
                if let Some(f) = fs.iter_mut().find(|f| *f.name == *name) {
                    f.value = value;
                }
            }
            // A new value, with an identity of its own (spec 6.1).
            crate::drops::renew(&mut fs.life, &fs.list, true);
        }
        self.check_invariants(&v, at)?;
        Ok(v)
    }
}
