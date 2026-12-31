// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text with a limit, `String<max: n>` (spec 2.1): text given to one is
//! checked where it is given, and panics when it has more than `n`
//! bytes; `is_full()` says whether it has `n`. The checker notes each
//! place (`kavach_checker::TextUse`).

use crate::interp::Interp;
use crate::receivers::Receiver;
use crate::value::{Eval, Value};
use kavach_ast::{Expr, ExprKind, Span};
use kavach_checker::{Prim, TextUse, made_at};

impl<'a> Interp<'a> {
    /// The `n` of the `String<max: n>` the checker noted at `span` for
    /// `what`, if any.
    fn text_limit_at(&self, span: Span, what: TextUse) -> Option<i64> {
        match self.c.numbers.texts.get(&(span.start, span.end)) {
            Some((u, n)) if *u == what => self.number_of(n),
            _ => None,
        }
    }

    /// `e`, whose span the checker noted, worked out and checked when it
    /// is given to a `String<max: n>`; a range's value given as an `Int`
    /// is one from here on, and has an `Int`'s limits. Kept out of `eval`, so a call's
    /// stack stays small (spec 3.8).
    #[inline(never)]
    pub(crate) fn eval_noted(&mut self, e: &'a Expr) -> Eval<'a> {
        // What is noted at a dot lambda's span is its body's.
        if matches!(e.kind, ExprKind::DotLambda(_)) {
            return self.eval_plain(e);
        }
        let v = match self.c.unions.has_wraps() {
            true => self.eval_member(e),
            false => self.eval_plain(e),
        }?;
        match (self.text_limit_at(e.span, TextUse::Fit), v) {
            // Text made an inline union's member (spec 2.6).
            (Some(n), Value::Member(tag, held)) => {
                self.fit_text((*held).clone(), n, e.span)?;
                Ok(Value::Member(tag, held))
            }
            (Some(n), v) => self.fit_text(v, n, e.span),
            (None, Value::Int(n, _)) => Ok(Value::Int(n, Prim::Int)),
            (None, v) => Ok(v),
        }
    }

    /// The new value of `target += part`, checked when `target` is a
    /// `String<max: n>`.
    pub(crate) fn appended_text(&self, v: Value<'a>, target: Span, span: Span) -> Eval<'a> {
        match self.text_limit_at(target, TextUse::Append) {
            Some(n) => self.fit_text(v, n, span),
            None => Ok(v),
        }
    }

    /// The text the call `String<max: n>(x)` at `span` made, checked.
    pub(crate) fn made_text(&self, v: Value<'a>, span: Span) -> Eval<'a> {
        match self.c.numbers.texts.get(&made_at(span)) {
            Some((TextUse::Made, n)) => match self.number_of(n) {
                Some(n) => self.fit_text(v, n, span),
                None => Ok(v),
            },
            _ => Ok(v),
        }
    }

    /// `s.is_full()` on a `String<max: n>`, the call at `span`.
    pub(crate) fn text_is_full(&self, first: &Receiver<'a>, span: Span) -> Option<Eval<'a>> {
        let n = self.text_limit_at(span, TextUse::IsFull)?;
        match first {
            Receiver::Value(Value::Str(s)) => Some(Ok(Value::Bool(s.len() as i64 >= n))),
            _ => None,
        }
    }

    fn fit_text(&self, v: Value<'a>, n: i64, span: Span) -> Eval<'a> {
        match &v {
            Value::Str(s) if s.len() as i64 > n => {
                Err(self.panic(kavach_runtime_core::text_too_long(s.len(), n), span))
            }
            _ => Ok(v),
        }
    }
}
