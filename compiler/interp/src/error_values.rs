// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The error a `catch` or a `match` names (spec 5.3, 5.7). Its variable
//! holds the error with any `context` around it. Read as a value of its
//! own type (a number, text, a list, a record), it is the error itself;
//! printed, put in text or failed again, it has its context, as a union
//! or an `Error` has wherever it goes. Native code does the same
//! (`compiler/lower/src/lower_error_values.rs`).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Expr, ExprKind, Span};
use kavach_checker::Ty;
use std::rc::Rc;

/// The error a `context` wraps (spec 5.7). A program can wrap an error
/// many times over, so letting go of the chain calls no function per
/// level once the stack runs short, as other values' walks do
/// (`runtime/core/src/walks.rs`, `fields::drop_flat`).
#[derive(Clone, Debug)]
pub(crate) struct Wrapped<'a>(pub(crate) Box<Value<'a>>);

impl<'a> Wrapped<'a> {
    pub(crate) fn new(error: Value<'a>) -> Self {
        Wrapped(Box::new(error))
    }
}

impl<'a> std::ops::Deref for Wrapped<'a> {
    type Target = Value<'a>;
    fn deref(&self) -> &Value<'a> {
        &self.0
    }
}

impl<'a> std::ops::DerefMut for Wrapped<'a> {
    fn deref_mut(&mut self) -> &mut Value<'a> {
        &mut self.0
    }
}

impl Drop for Wrapped<'_> {
    fn drop(&mut self) {
        if kavach_runtime_core::walks::past_limit() {
            crate::fields::drop_flat(std::mem::replace(&mut *self.0, Value::Unit));
        }
    }
}

/// `v` without the `context` around it.
pub(crate) fn bare<'v, 'a>(mut v: &'v Value<'a>) -> &'v Value<'a> {
    while let Value::Context(_, inner) = v {
        v = inner;
    }
    v
}

/// `error` with the context `from` has, and none of its own.
fn with_context_of<'a>(from: &Value<'a>, error: &Value<'a>) -> Value<'a> {
    match from {
        Value::Context(text, inner) => {
            Value::Context(text.clone(), Wrapped::new(with_context_of(inner, error)))
        }
        _ => bare(error).clone(),
    }
}

/// The error `v` holds, past any `context` and the inline union it is a
/// member of, and the text of each `context`, the outermost first: how a
/// child process gives its error back (spec 9.8).
pub(crate) fn taken_apart<'v, 'a>(mut v: &'v Value<'a>) -> (&'v Value<'a>, Vec<&'v str>) {
    let mut texts = Vec::new();
    loop {
        v = match v {
            Value::Context(text, inner) => {
                texts.push(&**text);
                inner
            }
            Value::Member(_, inner) => inner,
            _ => return (v, texts),
        };
    }
}

impl<'a> Interp<'a> {
    /// What the name at `at` gives for its variable's value `v`.
    #[inline]
    pub(crate) fn named_value(&self, v: Value<'a>, at: Span) -> Value<'a> {
        if !matches!(v, Value::Context(..)) {
            return v;
        }
        let Some(ty) = self.type_at(&(at.start, at.end)) else {
            return v;
        };
        let itself = match self.concrete(ty) {
            Ty::Adt(def, _) => self.records.contains_key(&def),
            Ty::Builtin(..) | Ty::Union(_) | Ty::Variants(..) => false,
            _ => true,
        };
        match itself {
            true => bare(&v).clone(),
            false => v,
        }
    }

    /// `e`'s value to be printed or put in text: an error it names has its
    /// context.
    pub(crate) fn eval_shown(&mut self, e: &'a Expr) -> Eval<'a> {
        match self.as_it_came(e) {
            Some(error) => Ok(error),
            None => self.eval(e),
        }
    }

    /// What `fail x` fails with: an error `x` names keeps its context.
    pub(crate) fn eval_failed(&mut self, x: &'a Expr) -> Eval<'a> {
        let came = self.as_it_came(x);
        let error = self.eval(x)?;
        Ok(match (came, &error) {
            (None, _) => error,
            // Made the member it is here: its context goes around that.
            (Some(from), Value::Member(tag, inner)) => {
                let member = Value::Member(*tag, Rc::new(bare(inner).clone()));
                with_context_of(&from, &member)
            }
            (Some(from), _) => with_context_of(&from, &error),
        })
    }

    /// The error `e` names, if it names one with a context.
    fn as_it_came(&self, e: &Expr) -> Option<Value<'a>> {
        let ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = self.c.resolution.uses.get(&id.span.start)?;
        let v = self.frames.last()?.vars.get(def)?;
        matches!(v, Value::Context(..)).then(|| v.clone())
    }

    /// Error `err` of `try`'s call at `call`, made the member it is where
    /// the function fails with an inline union (spec 5.2), its context
    /// around that.
    pub(crate) fn error_joins(&self, err: Value<'a>, call: Span) -> Value<'a> {
        match self.c.unions.errors.get(&(call.start, call.end)) {
            Some((_, Some(tag))) => {
                let member = Value::Member(*tag, Rc::new(bare(&err).clone()));
                with_context_of(&err, &member)
            }
            _ => err,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Wrapped;
    use crate::value::Value;
    use kavach_runtime_core::walks::LIMIT;

    /// A million `context`s around one error, let go of on a thread of
    /// 4 MB: a call for each level would overflow its stack.
    #[test]
    fn a_long_chain_of_context_drops_without_a_call_for_each_level() {
        let drop_chain = || {
            let here = 0u8;
            LIMIT.set(std::ptr::addr_of!(here) as usize - (3 << 20));
            let text: std::rc::Rc<str> = "step".into();
            let mut error = Value::Unit;
            for _ in 0..1_000_000 {
                error = Value::Context(text.clone(), Wrapped::new(error));
            }
            drop(error);
        };
        let thread = std::thread::Builder::new().stack_size(4 << 20);
        thread.spawn(drop_chain).unwrap().join().unwrap();
    }
}
