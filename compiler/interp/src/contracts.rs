// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Contracts while the program runs (spec 7): `require`, `ensure` and
//! record `invariant`s. Split from `interp.rs`.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Span, TypeBody};
use kavach_checker::Ty;
use kavach_runtime_core::contract_value;

impl<'a> Interp<'a> {
    /// A `require`, `ensure` or `invariant`: false is a panic that shows the
    /// contract (spec 7.4).
    pub(crate) fn contract(&mut self, kind: &str, e: &'a Expr) -> Eval<'a> {
        match self.eval(e)? {
            Value::Bool(true) => Ok(Value::Unit),
            _ => Err(self.contract_failed(kind, e, e.span)),
        }
    }

    /// The panic at `at` of the contract `e`, which doesn't hold. Its
    /// values are kept beside it, for the lines the panic prints: the
    /// message itself, which a program can read, is the same in every
    /// build.
    #[cold]
    fn contract_failed(&mut self, kind: &str, e: &'a Expr, at: Span) -> Flow<'a> {
        let message = format!("contract failed: {kind} {}", self.text(e.span));
        if self.shows_values {
            let c = self.c;
            let mut shown = Vec::new();
            for part in c.made.values_of(e, |s| s.text(&c.src)) {
                let Ok(v) = self.eval(part) else { continue };
                let v = match v.unsealed() {
                    Value::Str(s) => contract_value(s, Some('"')),
                    Value::Char(c) => contract_value(&c.to_string(), Some('\'')),
                    _ => contract_value(&self.shown_in_line(&v, true), None),
                };
                shown.push(format!("{} = {v}", self.text(part.span)));
            }
            let values = (!shown.is_empty()).then(|| format!(" ({})", shown.join(", ")));
            self.panic_trail.values = values.map(|v| (message.clone(), v));
        }
        self.panic(message, at)
    }

    /// Checks a record's invariants (spec 7.3).
    pub(crate) fn check_invariants(
        &mut self,
        value: &Value<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        if self.emptying {
            return Ok(());
        }
        let Value::Record { def, .. } = value else {
            return Ok(());
        };
        let Some(TypeBody::Record(r)) = self.records.get(def).map(|t| &t.body) else {
            return Ok(());
        };
        if r.invariants.is_empty() {
            return Ok(());
        }
        let outer_self = self.enter_invariant(value);
        // A generic type's parameters, its number parameters too, from the
        // checked type of the value made at `span` (spec 2.9, 7.3).
        let mut params = self.params_of(value);
        if let Some(Ty::Adt(d, args)) = self.type_at(&(span.start, span.end))
            && d == def
            && !args.is_empty()
        {
            params.extend(self.type_params(*d, args));
        }
        let result = self.knowing(params, |i| i.broken_by(r, *def, span));
        self.leave_invariant(outer_self);
        result
    }

    /// The first invariant of `r`, the record `def`, that the fields being
    /// checked break, as an error or a panic at `span`.
    fn broken_by(
        &mut self,
        r: &'a kavach_ast::RecordBody,
        def: kavach_resolver::DefId,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        r.invariants
            .iter()
            .try_for_each(|inv| match self.eval(inv) {
                Ok(Value::Bool(true)) => Ok(()),
                // Made under `try` or `catch`: an error (spec 7.3).
                Ok(_) if self.checked_ctor == Some(span) => {
                    let name = &self.c.resolution.defs[def].name;
                    let text = self.text(inv.span);
                    let why = format!("invariant of `{name}` failed: {text}");
                    Err(Flow::Fail(Value::BuiltinError(why.into())))
                }
                Ok(_) => Err(self.contract_failed("invariant", inv, span)),
                Err(flow) => Err(flow),
            })
    }

    /// Before an `invariant` of `record` is worked out: its names and
    /// `self` mean that record, not the code's around it. Gives that
    /// code's `self`, for `leave_invariant`.
    pub(crate) fn enter_invariant(&mut self, record: &Value<'a>) -> Option<Value<'a>> {
        self.invariant_of.push(record.clone());
        let frame = self.frames.last_mut()?;
        frame.self_value.replace(record.clone())
    }

    pub(crate) fn leave_invariant(&mut self, outer: Option<Value<'a>>) {
        self.invariant_of.pop();
        if let Some(frame) = self.frames.last_mut() {
            frame.self_value = outer;
        }
    }

    /// The texts of the invariants record `value` breaks, for decoding
    /// (spec 2.12): there a broken one is a problem, not a panic.
    pub(crate) fn broken_invariants(&mut self, value: &Value<'a>) -> Result<Vec<String>, Flow<'a>> {
        let Value::Record { def, .. } = value else {
            return Ok(Vec::new());
        };
        let Some(TypeBody::Record(r)) = self.records.get(def).map(|t| &t.body) else {
            return Ok(Vec::new());
        };
        // Nothing to check: no copy of the value, which may be deep.
        if r.invariants.is_empty() {
            return Ok(Vec::new());
        }
        let mut broken = Vec::new();
        let params = self.params_of(value);
        let outer = self.enter_invariant(value);
        let result = (r.invariants.iter()).try_for_each(|inv| {
            if !matches!(
                self.knowing(params.clone(), |i| i.eval(inv))?,
                Value::Bool(true)
            ) {
                broken.push(self.text(inv.span).to_string());
            }
            Ok(())
        });
        self.leave_invariant(outer);
        result.map(|()| broken)
    }
}

impl<'a> Interp<'a> {
    /// `expr` under `try` or `catch`: a record it makes (spec 7.3) fails
    /// on a broken invariant instead of panicking, when the checker typed
    /// it as a call that can fail.
    /// `run` works it out.
    pub(crate) fn checked(
        &mut self,
        expr: &'a kavach_ast::Expr,
        run: impl FnOnce(&mut Self) -> Eval<'a>,
    ) -> Eval<'a> {
        let failing = matches!(
            self.type_at(&expr.type_key()),
            Some(kavach_checker::Ty::Result(..))
        );
        let ctor = matches!(&expr.kind, kavach_ast::ExprKind::Call { callee, .. }
            if matches!(&callee.kind, kavach_ast::ExprKind::Name(_)));
        if !(failing && ctor) {
            return run(self);
        }
        let outer = self.checked_ctor.replace(expr.span);
        let made = run(self);
        self.checked_ctor = outer;
        made
    }
}
