// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Contracts while the program runs (spec 7): `require`, `ensure` and
//! record `invariant`s. Split from `interp.rs`.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Span, TypeBody};
use kavach_checker::Ty;

impl<'a> Interp<'a> {
    /// A `require`, `ensure` or `invariant`: false is a panic that shows the
    /// contract (spec 7.4).
    pub(crate) fn contract(&mut self, kind: &str, e: &'a Expr) -> Eval<'a> {
        match self.eval(e)? {
            Value::Bool(true) => Ok(Value::Unit),
            _ => Err(self.panic(
                format!("contract failed: {kind} {}", self.text(e.span)),
                e.span,
            )),
        }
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
        let Value::Record { def, fields, .. } = value else {
            return Ok(());
        };
        let Some(TypeBody::Record(r)) = self.records.get(def).map(|t| &t.body) else {
            return Ok(());
        };
        if r.invariants.is_empty() {
            return Ok(());
        }
        self.invariant_fields.push(fields.clone());
        // A generic type's parameters, its number parameters too, from the
        // checked type of the value made at `span` (spec 2.9, 7.3).
        let mut params = self.params_of(value);
        if let Some(Ty::Adt(d, args)) = self.c.expr_types.get(&(span.start, span.end))
            && d == def
            && !args.is_empty()
        {
            params.extend(self.type_params(*d, args));
        }
        let outer = self.be_self(Some(value.clone()));
        let result = self.knowing(params, |i| i.broken_by(r, *def, span));
        self.be_self(outer);
        self.invariant_fields.pop();
        result
    }

    /// Makes `value` the `self` of the code running, and gives the one it
    /// was: in an invariant, `self` is the record checked (spec 7.3), also
    /// where a method of another value made it.
    fn be_self(&mut self, value: Option<Value<'a>>) -> Option<Value<'a>> {
        let frame = self.frames.last_mut()?;
        std::mem::replace(&mut frame.self_value, value)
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
                Ok(_) => Err(self.panic(
                    format!("contract failed: invariant {}", self.text(inv.span)),
                    span,
                )),
                Err(flow) => Err(flow),
            })
    }

    /// The texts of the invariants record `value` breaks, for decoding
    /// (spec 2.12): there a broken one is a problem, not a panic.
    pub(crate) fn broken_invariants(&mut self, value: &Value<'a>) -> Result<Vec<String>, Flow<'a>> {
        let Value::Record { def, fields, .. } = value else {
            return Ok(Vec::new());
        };
        let Some(TypeBody::Record(r)) = self.records.get(def).map(|t| &t.body) else {
            return Ok(Vec::new());
        };
        let mut broken = Vec::new();
        self.invariant_fields.push(fields.clone());
        let outer = self.be_self(Some(value.clone()));
        let params = self.params_of(value);
        let result = (r.invariants.iter()).try_for_each(|inv| {
            if !matches!(
                self.knowing(params.clone(), |i| i.eval(inv))?,
                Value::Bool(true)
            ) {
                broken.push(self.text(inv.span).to_string());
            }
            Ok(())
        });
        self.be_self(outer);
        self.invariant_fields.pop();
        result.map(|()| broken)
    }
}

impl<'a> Interp<'a> {
    /// `expr` under `try` or `catch`: a record it makes (spec 7.3) fails
    /// on a broken invariant instead of panicking, when the checker typed
    /// it as a call that can fail.
    pub(crate) fn eval_checked(&mut self, expr: &'a kavach_ast::Expr) -> Eval<'a> {
        let failing = matches!(
            self.c.expr_types.get(&expr.type_key()),
            Some(kavach_checker::Ty::Result(..))
        );
        let ctor = matches!(&expr.kind, kavach_ast::ExprKind::Call { callee, .. }
            if matches!(&callee.kind, kavach_ast::ExprKind::Name(_)));
        if !(failing && ctor) {
            return self.eval(expr);
        }
        let outer = self.checked_ctor.replace(expr.span);
        let made = self.eval(expr);
        self.checked_ctor = outer;
        made
    }
}
